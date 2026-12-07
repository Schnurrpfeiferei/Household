//! Meal plans and the recipes in their slots. Who may see or change one is
//! decided in the store, in the same step as the change.

use crate::protocol::meal::{
    AddPlanToList, CreateMeal, CreateMealPlan, Meal, MealFields, MealPlan, MealPlansResponse,
    MealProblem, MealsResponse, check_range, tidy_plan_name,
};
use crate::protocol::quest::QuestKind;
use crate::protocol::shopping::AddRecipeResponse;

use super::{HouseholdService, Result, ServiceError};

fn problem(problem: MealProblem) -> ServiceError {
    match problem {
        MealProblem::Name => ServiceError::InvalidPlanName,
        MealProblem::Day | MealProblem::Slot | MealProblem::Servings => {
            ServiceError::InvalidMealFields
        }
        MealProblem::Range => ServiceError::InvalidMealRange,
    }
}

impl HouseholdService {
    /// Creates a plan, or returns the one this key made before.
    pub async fn create_meal_plan(&self, token: &str, mut new: CreateMealPlan) -> Result<MealPlan> {
        let user = self.authenticate(token).await?;
        tidy_plan_name(&mut new.name).map_err(problem)?;
        Ok(self.store.create_meal_plan(user.id, &new).await?)
    }

    pub async fn rename_meal_plan(
        &self,
        token: &str,
        plan: u64,
        mut name: String,
    ) -> Result<MealPlan> {
        let user = self.authenticate(token).await?;
        tidy_plan_name(&mut name).map_err(problem)?;
        Ok(self.store.rename_meal_plan(user.id, plan, &name).await?)
    }

    /// Deletes a plan and every meal in it.
    pub async fn delete_meal_plan(&self, token: &str, plan: u64) -> Result<MealPlan> {
        let user = self.authenticate(token).await?;
        Ok(self.store.delete_meal_plan(user.id, plan).await?)
    }

    pub async fn meal_plans(&self, token: &str, since: u64) -> Result<MealPlansResponse> {
        let user = self.authenticate(token).await?;
        Ok(self.store.meal_plans_since(user.id, since).await?)
    }

    /// Creates a meal, or returns the one this key made before.
    pub async fn create_meal(&self, token: &str, new: CreateMeal) -> Result<Meal> {
        let user = self.authenticate(token).await?;
        new.fields.tidy().map_err(problem)?;
        let meal = self.store.create_meal(user.id, &new).await?;
        self.quest_event(user.id, QuestKind::MealPlanned, meal.id)
            .await;
        Ok(meal)
    }

    pub async fn update_meal(&self, token: &str, meal: u64, fields: MealFields) -> Result<Meal> {
        let user = self.authenticate(token).await?;
        fields.tidy().map_err(problem)?;
        Ok(self.store.update_meal(user.id, meal, &fields).await?)
    }

    pub async fn delete_meal(&self, token: &str, meal: u64) -> Result<Meal> {
        let user = self.authenticate(token).await?;
        Ok(self.store.delete_meal(user.id, meal).await?)
    }

    pub async fn meals(&self, token: &str, since: u64) -> Result<MealsResponse> {
        let user = self.authenticate(token).await?;
        Ok(self.store.meals_since(user.id, since).await?)
    }

    /// Puts the recipes planned in a range of days on a shopping list.
    pub async fn add_plan_to_list(
        &self,
        token: &str,
        plan: u64,
        request: AddPlanToList,
    ) -> Result<AddRecipeResponse> {
        let user = self.authenticate(token).await?;
        check_range(&request.from, &request.to).map_err(problem)?;
        Ok(self.store.add_plan_to_list(user.id, plan, &request).await?)
    }
}
