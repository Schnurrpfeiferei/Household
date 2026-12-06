//! People and wishes of the wishlists. Who may see or change one is decided in
//! the store, in the same step as the change.

use crate::protocol::wishlist::{
    CreatePerson, CreateWish, PeopleResponse, Person, Wish, WishFields, WishProblem,
    WishesResponse, tidy_person,
};

use super::{HouseholdService, Result, ServiceError};

fn problem(problem: WishProblem) -> ServiceError {
    match problem {
        WishProblem::Name => ServiceError::InvalidWishTitle,
        WishProblem::TooLong => ServiceError::WishFieldTooLong,
        WishProblem::Link => ServiceError::InvalidWishLink,
    }
}

impl HouseholdService {
    /// Creates a person, or returns the one this key made before.
    pub async fn create_person(&self, token: &str, mut new: CreatePerson) -> Result<Person> {
        let user = self.authenticate(token).await?;
        tidy_person(&mut new.name).map_err(problem)?;
        Ok(self.store.create_person(user.id, &new).await?)
    }

    pub async fn rename_person(
        &self,
        token: &str,
        person: u64,
        mut name: String,
    ) -> Result<Person> {
        let user = self.authenticate(token).await?;
        tidy_person(&mut name).map_err(problem)?;
        Ok(self.store.rename_person(user.id, person, &name).await?)
    }

    /// Deletes a person and every wish for them.
    pub async fn delete_person(&self, token: &str, person: u64) -> Result<Person> {
        let user = self.authenticate(token).await?;
        Ok(self.store.delete_person(user.id, person).await?)
    }

    pub async fn people(&self, token: &str, since: u64) -> Result<PeopleResponse> {
        let user = self.authenticate(token).await?;
        Ok(self.store.people_since(user.id, since).await?)
    }

    /// Creates a wish, or returns the one this key made before.
    pub async fn create_wish(&self, token: &str, mut new: CreateWish) -> Result<Wish> {
        let user = self.authenticate(token).await?;
        new.fields.tidy().map_err(problem)?;
        Ok(self.store.create_wish(user.id, &new).await?)
    }

    pub async fn update_wish(
        &self,
        token: &str,
        wish: u64,
        mut fields: WishFields,
    ) -> Result<Wish> {
        let user = self.authenticate(token).await?;
        fields.tidy().map_err(problem)?;
        Ok(self.store.update_wish(user.id, wish, &fields).await?)
    }

    pub async fn delete_wish(&self, token: &str, wish: u64) -> Result<Wish> {
        let user = self.authenticate(token).await?;
        Ok(self.store.delete_wish(user.id, wish).await?)
    }

    pub async fn wishes(&self, token: &str, since: u64) -> Result<WishesResponse> {
        let user = self.authenticate(token).await?;
        Ok(self.store.wishes_since(user.id, since).await?)
    }
}
