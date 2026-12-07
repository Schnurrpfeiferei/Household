//! Storage of receipts.

use super::documents::visible_document;
use super::money::check_category;
use super::wishlist::{household_of, next_version, space_of};
use super::*;
use crate::protocol::money::{
    CreateReceipt, CreateReceiptRead, Receipt, ReceiptFields, ReceiptItem, ReceiptRead,
    ReceiptsResponse,
};

/// A receipt whose photo a job is to read.
#[derive(Debug, Clone)]
pub struct ReceiptToRead {
    pub owner: UserId,
    pub space: TaskSpace,
    pub photo: Option<u64>,
}

const COLUMNS: &str = "t.id, t.household_id, t.shop, t.day, t.total_cents, t.items::text AS items, t.photo_id, t.converted, t.read_state, t.deleted, t.version";

fn receipt(row: &PgRow) -> core::result::Result<Receipt, laravel::db::sqlx::Error> {
    let photo: Option<i64> = row.try_get("photo_id")?;
    let items: String = row.try_get("items")?;
    let items: Vec<ReceiptItem> = serde_json::from_str(&items)
        .map_err(|error| laravel::db::sqlx::Error::Decode(Box::new(error)))?;
    Ok(Receipt {
        id: from_db(row.try_get("id")?),
        space: space_of(row.try_get("household_id")?),
        fields: ReceiptFields {
            shop: row.try_get("shop")?,
            day: row.try_get("day")?,
            total: row.try_get("total_cents")?,
            items,
            photo: photo.map(from_db),
            converted: row.try_get("converted")?,
            read: match row.try_get::<Option<String>, _>("read_state")?.as_deref() {
                Some("reading") => Some(ReceiptRead::Reading),
                Some("check") => Some(ReceiptRead::Check),
                Some("failed") => Some(ReceiptRead::Failed),
                _ => None,
            },
        },
        deleted: row.try_get("deleted")?,
        version: from_db(row.try_get("version")?),
    })
}

fn items_json(fields: &ReceiptFields) -> Result<String> {
    serde_json::to_string(&fields.items).map_err(|error| StoreError::Backend(error.to_string()))
}

async fn visible_receipt(connection: &mut Tx<'_>, user: UserId, id: u64) -> Result<Receipt> {
    let row = connection
        .query(AssertSqlSafe(format!(
            "SELECT {COLUMNS} FROM receipts t WHERE t.id = $2 AND {VISIBLE_TO}"
        )))
        .bind(to_db(user.0))
        .bind(to_db(id))
        .fetch_optional()
        .await?
        .ok_or(StoreError::NoSuchMoney)?;
    Ok(receipt(&row)?)
}

/// Every category of the items and the photo must be of the receipt's space.
async fn check_parts(
    connection: &mut Tx<'_>,
    user: UserId,
    space: TaskSpace,
    fields: &ReceiptFields,
) -> Result<()> {
    let mut seen = std::collections::HashSet::new();
    for item in &fields.items {
        if let Some(category) = item.category
            && seen.insert(category)
        {
            check_category(connection, user, space, Some(category))
                .await
                .map_err(|error| match error {
                    StoreError::InvalidExpense => StoreError::InvalidReceipt,
                    other => other,
                })?;
        }
    }
    if let Some(photo) = fields.photo {
        match visible_document(connection, user, photo).await {
            Ok((found, _)) if found.space == space => {}
            Ok(_) | Err(StoreError::NoSuchDocument) => return Err(StoreError::InvalidReceipt),
            Err(other) => return Err(other),
        }
    }
    Ok(())
}

impl Repository {
    /// Creates the receipt for `user`; the same key again returns the first.
    pub async fn create_receipt(&self, user: UserId, new: &CreateReceipt) -> Result<Receipt> {
        let mut tx = conn()?.begin().await?;
        let me = to_db(user.0);
        let version = next_version(&mut tx, "receipt_head").await?;
        let existing = tx
            .query(AssertSqlSafe(format!(
                "SELECT {COLUMNS} FROM receipt_keys k
                 JOIN receipts t ON t.id = k.receipt_id WHERE k.user_id = $1 AND k.key = $2"
            )))
            .bind(me)
            .bind(new.key)
            .fetch_optional()
            .await?;
        if let Some(row) = existing {
            return Ok(receipt(&row)?);
        }
        let household = household_of(&mut tx, user, new.space).await?;
        check_parts(&mut tx, user, new.space, &new.fields).await?;
        let f = &new.fields;
        let row = tx
            .query(AssertSqlSafe(format!(
                "INSERT INTO receipts AS t (owner_id, household_id, shop, day, total_cents, items, photo_id, converted, version)
                 VALUES ($1, $2, $3, $4, $5, $6::jsonb, $7, $8, $9) RETURNING {COLUMNS}"
            )))
            .bind(me)
            .bind(household)
            .bind(&f.shop)
            .bind(&f.day)
            .bind(f.total)
            .bind(items_json(f)?)
            .bind(f.photo.map(to_db))
            .bind(f.converted)
            .bind(version)
            .fetch_one()
            .await?;
        let created = receipt(&row)?;
        tx.query("INSERT INTO receipt_keys (user_id, key, receipt_id) VALUES ($1, $2, $3)")
            .bind(me)
            .bind(new.key)
            .bind(to_db(created.id))
            .execute()
            .await?;
        tx.commit().await?;
        Ok(created)
    }

    /// Creates the receipt of a photo that is to be read, with nothing in it and
    /// `Reading` as its state. The same key again returns the first one, and
    /// `false`: the job exists already.
    pub async fn create_receipt_read(
        &self,
        user: UserId,
        new: &CreateReceiptRead,
    ) -> Result<(Receipt, bool)> {
        let mut tx = conn()?.begin().await?;
        let me = to_db(user.0);
        let version = next_version(&mut tx, "receipt_head").await?;
        let existing = tx
            .query(AssertSqlSafe(format!(
                "SELECT {COLUMNS} FROM receipt_keys k
                 JOIN receipts t ON t.id = k.receipt_id WHERE k.user_id = $1 AND k.key = $2"
            )))
            .bind(me)
            .bind(new.key)
            .fetch_optional()
            .await?;
        if let Some(row) = existing {
            return Ok((receipt(&row)?, false));
        }
        let household = household_of(&mut tx, user, new.space).await?;
        let blank = ReceiptFields {
            photo: Some(new.photo),
            ..ReceiptFields::default()
        };
        check_parts(&mut tx, user, new.space, &blank).await?;
        let row = tx
            .query(AssertSqlSafe(format!(
                "INSERT INTO receipts AS t (owner_id, household_id, shop, day, total_cents, items, photo_id, converted, read_state, version)
                 VALUES ($1, $2, '', '', 0, '[]'::jsonb, $3, false, 'reading', $4) RETURNING {COLUMNS}"
            )))
            .bind(me)
            .bind(household)
            .bind(to_db(new.photo))
            .bind(version)
            .fetch_one()
            .await?;
        let created = receipt(&row)?;
        tx.query("INSERT INTO receipt_keys (user_id, key, receipt_id) VALUES ($1, $2, $3)")
            .bind(me)
            .bind(new.key)
            .bind(to_db(created.id))
            .execute()
            .await?;
        tx.commit().await?;
        Ok((created, true))
    }

    /// The receipt a job is to read, if it still waits for it.
    pub async fn receipt_to_read(&self, id: u64) -> Result<Option<ReceiptToRead>> {
        let row = conn()?
            .query(
                "SELECT owner_id, household_id, photo_id FROM receipts
                 WHERE id = $1 AND read_state = 'reading' AND NOT deleted",
            )
            .bind(to_db(id))
            .fetch_optional()
            .await?;
        Ok(match row {
            Some(row) => Some(ReceiptToRead {
                owner: UserId(from_db(row.try_get("owner_id")?)),
                space: space_of(row.try_get("household_id")?),
                photo: row.try_get::<Option<i64>, _>("photo_id")?.map(from_db),
            }),
            None => None,
        })
    }

    /// The categories a read may choose from: those of the receipt's space.
    pub async fn categories_of_receipt(&self, id: u64) -> Result<Vec<(u64, String)>> {
        let rows = conn()?
            .query(
                "SELECT c.id, c.name FROM expense_categories c JOIN receipts r ON r.id = $1
                 WHERE NOT c.deleted
                   AND ((r.household_id IS NOT NULL AND c.household_id = r.household_id)
                     OR (r.household_id IS NULL AND c.household_id IS NULL AND c.owner_id = r.owner_id))
                 ORDER BY lower(c.name), c.id",
            )
            .bind(to_db(id))
            .fetch_all()
            .await?;
        rows.iter()
            .map(|row| Ok((from_db(row.try_get("id")?), row.try_get("name")?)))
            .collect()
    }

    /// Stores what the AI read and marks the receipt `Check`, or marks it
    /// `Failed` when there is nothing. Does nothing if a person has changed the
    /// receipt in the meantime: their version wins.
    pub async fn finish_receipt_read(&self, id: u64, read: Option<&ReceiptFields>) -> Result<()> {
        let mut tx = conn()?.begin().await?;
        let version = next_version(&mut tx, "receipt_head").await?;
        let state = if read.is_some() { "check" } else { "failed" };
        let blank = ReceiptFields::default();
        let f = read.unwrap_or(&blank);
        tx.query(
            "UPDATE receipts SET shop = CASE WHEN $3::boolean THEN $4::text ELSE shop END,
                    day = CASE WHEN $3::boolean THEN $5::text ELSE day END,
                    total_cents = CASE WHEN $3::boolean THEN $6::bigint ELSE total_cents END,
                    items = CASE WHEN $3::boolean THEN $7::jsonb ELSE items END,
                    read_state = $2::text, version = $8
             WHERE id = $1 AND read_state = 'reading' AND NOT deleted",
        )
        .bind(to_db(id))
        .bind(state)
        .bind(read.is_some())
        .bind(&f.shop)
        .bind(&f.day)
        .bind(f.total)
        .bind(items_json(f)?)
        .bind(version)
        .execute()
        .await?;
        tx.commit().await?;
        Ok(())
    }

    /// Marks as failed the receipts that wait for a job that is gone: it gave up
    /// after the server stopped again and again, or was never queued.
    pub async fn fail_unread_receipts(&self) -> Result<()> {
        let rows = conn()?
            .query(
                "SELECT r.id FROM receipts r WHERE r.read_state = 'reading'
                   AND NOT EXISTS (SELECT 1 FROM import_jobs j
                                   WHERE j.kind = 'receipt_photo' AND j.status IN ('queued', 'running')
                                     AND (j.input->>'receipt')::bigint = r.id)",
            )
            .fetch_all()
            .await?;
        for row in rows {
            self.finish_receipt_read(from_db(row.try_get("id")?), None)
                .await?;
        }
        Ok(())
    }

    /// Replaces the receipt. A receipt already converted does not change.
    pub async fn update_receipt(
        &self,
        user: UserId,
        id: u64,
        fields: &ReceiptFields,
    ) -> Result<Receipt> {
        let mut tx = conn()?.begin().await?;
        let version = next_version(&mut tx, "receipt_head").await?;
        let mut found = visible_receipt(&mut tx, user, id).await?;
        if found.deleted {
            return Err(StoreError::NoSuchMoney);
        }
        // Whatever the client says, saving a receipt is checking it.
        let mut fields = fields.clone();
        fields.read = None;
        let fields = &fields;
        if found.fields.converted && found.fields != *fields {
            return Err(StoreError::InvalidReceipt);
        }
        // Nothing becomes an expense before a person has seen what was read.
        if found.fields.read.is_some() && fields.converted {
            return Err(StoreError::InvalidReceipt);
        }
        check_parts(&mut tx, user, found.space, fields).await?;
        if found.fields != *fields {
            tx.query(
                "UPDATE receipts SET shop = $2, day = $3, total_cents = $4, items = $5::jsonb,
                 photo_id = $6, converted = $7, read_state = NULL, version = $8 WHERE id = $1",
            )
            .bind(to_db(id))
            .bind(&fields.shop)
            .bind(&fields.day)
            .bind(fields.total)
            .bind(items_json(fields)?)
            .bind(fields.photo.map(to_db))
            .bind(fields.converted)
            .bind(version)
            .execute()
            .await?;
            found.fields = fields.clone();
            found.version = from_db(version);
            tx.commit().await?;
        }
        Ok(found)
    }

    pub async fn delete_receipt(&self, user: UserId, id: u64) -> Result<Receipt> {
        let mut tx = conn()?.begin().await?;
        let version = next_version(&mut tx, "receipt_head").await?;
        let mut found = visible_receipt(&mut tx, user, id).await?;
        if !found.deleted {
            tx.query(
                "UPDATE receipts SET shop = '', day = '', total_cents = 0, items = '[]'::jsonb,
                 photo_id = NULL, converted = false, read_state = NULL, deleted = true, version = $2 WHERE id = $1",
            )
            .bind(to_db(id))
            .bind(version)
            .execute()
            .await?;
            found.fields = ReceiptFields::default();
            found.deleted = true;
            found.version = from_db(version);
            tx.commit().await?;
        }
        Ok(found)
    }

    pub async fn receipts_since(&self, user: UserId, since: u64) -> Result<ReceiptsResponse> {
        let mut tx = conn()?.begin().await?;
        let head: i64 = tx
            .query("SELECT head FROM receipt_head WHERE id = 1")
            .fetch_one()
            .await?
            .try_get("head")?;
        let rows = tx
            .query(AssertSqlSafe(format!(
                "SELECT {COLUMNS} FROM receipts t
                 WHERE t.version > $2 AND t.version <= $3 AND {VISIBLE_TO} ORDER BY t.version"
            )))
            .bind(to_db(user.0))
            .bind(to_db(since))
            .bind(head)
            .fetch_all()
            .await?;
        let receipts = rows
            .iter()
            .map(receipt)
            .collect::<core::result::Result<_, _>>()?;
        Ok(ReceiptsResponse {
            receipts,
            head: from_db(head),
        })
    }
}
