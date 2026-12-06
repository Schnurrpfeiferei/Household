//! Storage of the wishlists: people and the wishes for them.

use super::*;
use crate::protocol::wishlist::{
    CreatePerson, CreateWish, PeopleResponse, Person, Wish, WishFields, WishesResponse,
};

const PERSON_COLUMNS: &str = "t.id, t.household_id, t.name, t.deleted, t.version";
const WISH_COLUMNS: &str =
    "t.id, t.household_id, t.person_id, t.title, t.note, t.link, t.got, t.deleted, t.version";

pub(super) fn space_of(household: Option<i64>) -> TaskSpace {
    household.map_or(TaskSpace::Personal, |id| TaskSpace::Household(from_db(id)))
}

fn person(row: &PgRow) -> core::result::Result<Person, laravel::db::sqlx::Error> {
    Ok(Person {
        id: from_db(row.try_get("id")?),
        space: space_of(row.try_get("household_id")?),
        name: row.try_get("name")?,
        deleted: row.try_get("deleted")?,
        version: from_db(row.try_get("version")?),
    })
}

fn wish(row: &PgRow) -> core::result::Result<Wish, laravel::db::sqlx::Error> {
    let person: Option<i64> = row.try_get("person_id")?;
    Ok(Wish {
        id: from_db(row.try_get("id")?),
        space: space_of(row.try_get("household_id")?),
        fields: WishFields {
            title: row.try_get("title")?,
            note: row.try_get("note")?,
            link: row.try_get("link")?,
            got: row.try_get("got")?,
            person: person.map(from_db),
        },
        deleted: row.try_get("deleted")?,
        version: from_db(row.try_get("version")?),
    })
}

pub(super) async fn next_version(connection: &mut Tx<'_>, head: &'static str) -> Result<i64> {
    let row = connection
        .query(AssertSqlSafe(format!(
            "UPDATE {head} SET head = head + 1 WHERE id = 1 RETURNING head"
        )))
        .fetch_one()
        .await?;
    Ok(row.try_get("head")?)
}

/// The household column a new thing of `space` gets; a household needs `user`
/// as a member.
pub(super) async fn household_of(
    connection: &mut Tx<'_>,
    user: UserId,
    space: TaskSpace,
) -> Result<Option<i64>> {
    match space {
        TaskSpace::Personal => Ok(None),
        TaskSpace::Household(id) => {
            membership(connection, user, to_db(id)).await?;
            Ok(Some(to_db(id)))
        }
    }
}

async fn visible_person(connection: &mut Tx<'_>, user: UserId, id: u64) -> Result<Person> {
    let row = connection
        .query(AssertSqlSafe(format!(
            "SELECT {PERSON_COLUMNS} FROM people t WHERE t.id = $2 AND {VISIBLE_TO}"
        )))
        .bind(to_db(user.0))
        .bind(to_db(id))
        .fetch_optional()
        .await?
        .ok_or(StoreError::NoSuchWishlist)?;
    Ok(person(&row)?)
}

async fn visible_wish(connection: &mut Tx<'_>, user: UserId, id: u64) -> Result<Wish> {
    let row = connection
        .query(AssertSqlSafe(format!(
            "SELECT {WISH_COLUMNS} FROM wishes t WHERE t.id = $2 AND {VISIBLE_TO}"
        )))
        .bind(to_db(user.0))
        .bind(to_db(id))
        .fetch_optional()
        .await?
        .ok_or(StoreError::NoSuchWishlist)?;
    Ok(wish(&row)?)
}

/// A wish may only be for a person who is there and of its own space.
async fn check_person(
    connection: &mut Tx<'_>,
    user: UserId,
    space: TaskSpace,
    person_id: Option<u64>,
) -> Result<()> {
    let Some(id) = person_id else { return Ok(()) };
    match visible_person(connection, user, id).await {
        Ok(found) if !found.deleted && found.space == space => Ok(()),
        Ok(_) | Err(StoreError::NoSuchWishlist) => Err(StoreError::InvalidPerson),
        Err(other) => Err(other),
    }
}

impl Repository {
    /// Creates the person for `user`; the same key again returns the first.
    pub async fn create_person(&self, user: UserId, new: &CreatePerson) -> Result<Person> {
        let mut tx = conn()?.begin().await?;
        let me = to_db(user.0);
        let version = next_version(&mut tx, "person_head").await?;
        let existing = tx
            .query(AssertSqlSafe(format!(
                "SELECT {PERSON_COLUMNS} FROM person_keys k
                 JOIN people t ON t.id = k.person_id WHERE k.user_id = $1 AND k.key = $2"
            )))
            .bind(me)
            .bind(new.key)
            .fetch_optional()
            .await?;
        if let Some(row) = existing {
            return Ok(person(&row)?);
        }
        let household = household_of(&mut tx, user, new.space).await?;
        let row = tx
            .query(AssertSqlSafe(format!(
                "INSERT INTO people AS t (owner_id, household_id, name, version)
                 VALUES ($1, $2, $3, $4) RETURNING {PERSON_COLUMNS}"
            )))
            .bind(me)
            .bind(household)
            .bind(&new.name)
            .bind(version)
            .fetch_one()
            .await?;
        let created = person(&row)?;
        tx.query("INSERT INTO person_keys (user_id, key, person_id) VALUES ($1, $2, $3)")
            .bind(me)
            .bind(new.key)
            .bind(to_db(created.id))
            .execute()
            .await?;
        tx.commit().await?;
        Ok(created)
    }

    /// Renames a person. [`StoreError::NoSuchWishlist`] for one the caller
    /// cannot see or that was deleted.
    pub async fn rename_person(&self, user: UserId, id: u64, name: &str) -> Result<Person> {
        let mut tx = conn()?.begin().await?;
        let version = next_version(&mut tx, "person_head").await?;
        let mut found = visible_person(&mut tx, user, id).await?;
        if found.deleted {
            return Err(StoreError::NoSuchWishlist);
        }
        if found.name != name {
            tx.query("UPDATE people SET name = $2, version = $3 WHERE id = $1")
                .bind(to_db(id))
                .bind(name)
                .bind(version)
                .execute()
                .await?;
            found.name = name.to_owned();
            found.version = from_db(version);
            tx.commit().await?;
        }
        Ok(found)
    }

    /// Deletes a person and every wish for them, leaving empty records.
    pub async fn delete_person(&self, user: UserId, id: u64) -> Result<Person> {
        let mut tx = conn()?.begin().await?;
        let version = next_version(&mut tx, "person_head").await?;
        let mut found = visible_person(&mut tx, user, id).await?;
        if found.deleted {
            return Ok(found);
        }
        let wishes = tx
            .query("SELECT id FROM wishes WHERE person_id = $1 AND NOT deleted ORDER BY id")
            .bind(to_db(id))
            .fetch_all()
            .await?;
        for row in &wishes {
            let wish_id: i64 = row.try_get("id")?;
            let wish_version = next_version(&mut tx, "wish_head").await?;
            tx.query(
                "UPDATE wishes SET title = '', note = NULL, link = NULL, got = false,
                 person_id = NULL, deleted = true, version = $2 WHERE id = $1",
            )
            .bind(wish_id)
            .bind(wish_version)
            .execute()
            .await?;
        }
        tx.query("UPDATE people SET name = '', deleted = true, version = $2 WHERE id = $1")
            .bind(to_db(id))
            .bind(version)
            .execute()
            .await?;
        found.name = String::new();
        found.deleted = true;
        found.version = from_db(version);
        tx.commit().await?;
        Ok(found)
    }

    pub async fn people_since(&self, user: UserId, since: u64) -> Result<PeopleResponse> {
        let mut tx = conn()?.begin().await?;
        let head: i64 = tx
            .query("SELECT head FROM person_head WHERE id = 1")
            .fetch_one()
            .await?
            .try_get("head")?;
        let rows = tx
            .query(AssertSqlSafe(format!(
                "SELECT {PERSON_COLUMNS} FROM people t
                 WHERE t.version > $2 AND t.version <= $3 AND {VISIBLE_TO} ORDER BY t.version"
            )))
            .bind(to_db(user.0))
            .bind(to_db(since))
            .bind(head)
            .fetch_all()
            .await?;
        let people = rows
            .iter()
            .map(person)
            .collect::<core::result::Result<_, _>>()?;
        Ok(PeopleResponse {
            people,
            head: from_db(head),
        })
    }

    /// Creates the wish for `user`; the same key again returns the first.
    /// [`StoreError::InvalidPerson`] for a person of another space.
    pub async fn create_wish(&self, user: UserId, new: &CreateWish) -> Result<Wish> {
        let mut tx = conn()?.begin().await?;
        let me = to_db(user.0);
        let version = next_version(&mut tx, "wish_head").await?;
        let existing = tx
            .query(AssertSqlSafe(format!(
                "SELECT {WISH_COLUMNS} FROM wish_keys k
                 JOIN wishes t ON t.id = k.wish_id WHERE k.user_id = $1 AND k.key = $2"
            )))
            .bind(me)
            .bind(new.key)
            .fetch_optional()
            .await?;
        if let Some(row) = existing {
            return Ok(wish(&row)?);
        }
        let household = household_of(&mut tx, user, new.space).await?;
        check_person(&mut tx, user, new.space, new.fields.person).await?;
        let f = &new.fields;
        let row = tx
            .query(AssertSqlSafe(format!(
                "INSERT INTO wishes AS t (owner_id, household_id, person_id, title, note, link, got, version)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8) RETURNING {WISH_COLUMNS}"
            )))
            .bind(me)
            .bind(household)
            .bind(f.person.map(to_db))
            .bind(&f.title)
            .bind(&f.note)
            .bind(&f.link)
            .bind(f.got)
            .bind(version)
            .fetch_one()
            .await?;
        let created = wish(&row)?;
        tx.query("INSERT INTO wish_keys (user_id, key, wish_id) VALUES ($1, $2, $3)")
            .bind(me)
            .bind(new.key)
            .bind(to_db(created.id))
            .execute()
            .await?;
        tx.commit().await?;
        Ok(created)
    }

    /// Replaces the fields of a wish, which moves it when the person differs.
    pub async fn update_wish(&self, user: UserId, id: u64, fields: &WishFields) -> Result<Wish> {
        let mut tx = conn()?.begin().await?;
        let version = next_version(&mut tx, "wish_head").await?;
        let mut found = visible_wish(&mut tx, user, id).await?;
        if found.deleted {
            return Err(StoreError::NoSuchWishlist);
        }
        check_person(&mut tx, user, found.space, fields.person).await?;
        if found.fields != *fields {
            tx.query(
                "UPDATE wishes SET title = $2, note = $3, link = $4, got = $5, person_id = $6,
                 version = $7 WHERE id = $1",
            )
            .bind(to_db(id))
            .bind(&fields.title)
            .bind(&fields.note)
            .bind(&fields.link)
            .bind(fields.got)
            .bind(fields.person.map(to_db))
            .bind(version)
            .execute()
            .await?;
            found.fields = fields.clone();
            found.version = from_db(version);
            tx.commit().await?;
        }
        Ok(found)
    }

    pub async fn delete_wish(&self, user: UserId, id: u64) -> Result<Wish> {
        let mut tx = conn()?.begin().await?;
        let version = next_version(&mut tx, "wish_head").await?;
        let mut found = visible_wish(&mut tx, user, id).await?;
        if !found.deleted {
            tx.query(
                "UPDATE wishes SET title = '', note = NULL, link = NULL, got = false,
                 person_id = NULL, deleted = true, version = $2 WHERE id = $1",
            )
            .bind(to_db(id))
            .bind(version)
            .execute()
            .await?;
            found.fields = WishFields::default();
            found.deleted = true;
            found.version = from_db(version);
            tx.commit().await?;
        }
        Ok(found)
    }

    pub async fn wishes_since(&self, user: UserId, since: u64) -> Result<WishesResponse> {
        let mut tx = conn()?.begin().await?;
        let head: i64 = tx
            .query("SELECT head FROM wish_head WHERE id = 1")
            .fetch_one()
            .await?
            .try_get("head")?;
        let rows = tx
            .query(AssertSqlSafe(format!(
                "SELECT {WISH_COLUMNS} FROM wishes t
                 WHERE t.version > $2 AND t.version <= $3 AND {VISIBLE_TO} ORDER BY t.version"
            )))
            .bind(to_db(user.0))
            .bind(to_db(since))
            .bind(head)
            .fetch_all()
            .await?;
        let wishes = rows
            .iter()
            .map(wish)
            .collect::<core::result::Result<_, _>>()?;
        Ok(WishesResponse {
            wishes,
            head: from_db(head),
        })
    }
}
