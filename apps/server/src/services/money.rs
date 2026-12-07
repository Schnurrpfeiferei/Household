//! Expenses and their categories. Who may see or change one is decided in the
//! store, in the same step as the change.

use crate::protocol::money::{
    Bill, BillFields, BillsResponse, Budget, BudgetsResponse, CURRENCIES, CreateBill, CreateBudget,
    CreateExpense, CreateExpenseCategory, CreateReceipt, CreateSavingEntry, CreateSavingGoal,
    Currency, Expense, ExpenseCategoriesResponse, ExpenseCategory, ExpenseFields, ExpensesResponse,
    MoneyProblem, Paid, PayBill, Receipt, ReceiptFields, ReceiptsResponse, SavingEntriesResponse,
    SavingEntry, SavingGoal, SavingGoalFields, SavingGoalsResponse, SetCurrency,
    tidy_category_name,
};
use crate::protocol::quest::QuestKind;
use crate::protocol::task::TaskSpace;

use super::{HouseholdService, Result, ServiceError};

fn problem(problem: MoneyProblem) -> ServiceError {
    match problem {
        MoneyProblem::Name => ServiceError::InvalidCategoryName,
        MoneyProblem::Amount | MoneyProblem::Day | MoneyProblem::Note => {
            ServiceError::InvalidExpenseFields
        }
        MoneyProblem::Currency => ServiceError::InvalidCurrency,
        MoneyProblem::Split => ServiceError::InvalidSplit,
        MoneyProblem::Receipt => ServiceError::InvalidReceipt,
    }
}

impl HouseholdService {
    pub async fn create_expense_category(
        &self,
        token: &str,
        mut new: CreateExpenseCategory,
    ) -> Result<ExpenseCategory> {
        let user = self.authenticate(token).await?;
        tidy_category_name(&mut new.name).map_err(problem)?;
        Ok(self.store.create_expense_category(user.id, &new).await?)
    }

    pub async fn rename_expense_category(
        &self,
        token: &str,
        category: u64,
        mut name: String,
    ) -> Result<ExpenseCategory> {
        let user = self.authenticate(token).await?;
        tidy_category_name(&mut name).map_err(problem)?;
        Ok(self
            .store
            .rename_expense_category(user.id, category, &name)
            .await?)
    }

    /// Deletes a category; its expenses keep no category.
    pub async fn delete_expense_category(
        &self,
        token: &str,
        category: u64,
    ) -> Result<ExpenseCategory> {
        let user = self.authenticate(token).await?;
        Ok(self
            .store
            .delete_expense_category(user.id, category)
            .await?)
    }

    pub async fn expense_categories(
        &self,
        token: &str,
        since: u64,
    ) -> Result<ExpenseCategoriesResponse> {
        let user = self.authenticate(token).await?;
        Ok(self.store.expense_categories_since(user.id, since).await?)
    }

    pub async fn create_expense(&self, token: &str, mut new: CreateExpense) -> Result<Expense> {
        let user = self.authenticate(token).await?;
        new.fields.tidy().map_err(problem)?;
        let expense = self.store.create_expense(user.id, &new).await?;
        self.quest_event(user.id, QuestKind::ExpenseLogged, expense.id)
            .await;
        Ok(expense)
    }

    pub async fn update_expense(
        &self,
        token: &str,
        expense: u64,
        mut fields: ExpenseFields,
    ) -> Result<Expense> {
        let user = self.authenticate(token).await?;
        fields.tidy().map_err(problem)?;
        Ok(self.store.update_expense(user.id, expense, &fields).await?)
    }

    pub async fn delete_expense(&self, token: &str, expense: u64) -> Result<Expense> {
        let user = self.authenticate(token).await?;
        Ok(self.store.delete_expense(user.id, expense).await?)
    }

    pub async fn expenses(&self, token: &str, since: u64) -> Result<ExpensesResponse> {
        let user = self.authenticate(token).await?;
        Ok(self.store.expenses_since(user.id, since).await?)
    }

    /// Creates a budget, or changes the one this space already has for the category.
    pub async fn create_budget(&self, token: &str, new: CreateBudget) -> Result<Budget> {
        let user = self.authenticate(token).await?;
        new.fields.tidy().map_err(problem)?;
        Ok(self.store.create_budget(user.id, &new).await?)
    }

    pub async fn update_budget(&self, token: &str, budget: u64, amount: i64) -> Result<Budget> {
        let user = self.authenticate(token).await?;
        crate::protocol::money::BudgetFields {
            category: None,
            amount,
        }
        .tidy()
        .map_err(problem)?;
        Ok(self.store.update_budget(user.id, budget, amount).await?)
    }

    pub async fn delete_budget(&self, token: &str, budget: u64) -> Result<Budget> {
        let user = self.authenticate(token).await?;
        Ok(self.store.delete_budget(user.id, budget).await?)
    }

    pub async fn budgets(&self, token: &str, since: u64) -> Result<BudgetsResponse> {
        let user = self.authenticate(token).await?;
        Ok(self.store.budgets_since(user.id, since).await?)
    }

    pub async fn create_bill(&self, token: &str, mut new: CreateBill) -> Result<Bill> {
        let user = self.authenticate(token).await?;
        new.fields.tidy().map_err(problem)?;
        Ok(self.store.create_bill(user.id, &new).await?)
    }

    pub async fn update_bill(
        &self,
        token: &str,
        bill: u64,
        mut fields: BillFields,
    ) -> Result<Bill> {
        let user = self.authenticate(token).await?;
        fields.tidy().map_err(problem)?;
        Ok(self.store.update_bill(user.id, bill, &fields).await?)
    }

    pub async fn delete_bill(&self, token: &str, bill: u64) -> Result<Bill> {
        let user = self.authenticate(token).await?;
        Ok(self.store.delete_bill(user.id, bill).await?)
    }

    pub async fn bills(&self, token: &str, since: u64) -> Result<BillsResponse> {
        let user = self.authenticate(token).await?;
        Ok(self.store.bills_since(user.id, since).await?)
    }

    /// Marks a bill paid: the expense and the next due day, once per key.
    pub async fn pay_bill(&self, token: &str, bill: u64, pay: PayBill) -> Result<Paid> {
        let user = self.authenticate(token).await?;
        if !crate::protocol::meal::is_day(&pay.day) {
            return Err(problem(MoneyProblem::Day));
        }
        if let Some(split) = &pay.split {
            split.check().map_err(problem)?;
        }
        let paid = self.store.pay_bill(user.id, bill, &pay).await?;
        self.quest_event(user.id, QuestKind::BillPaid, paid.expense.id)
            .await;
        Ok(paid)
    }

    pub async fn create_saving_goal(
        &self,
        token: &str,
        mut new: CreateSavingGoal,
    ) -> Result<SavingGoal> {
        let user = self.authenticate(token).await?;
        new.fields.tidy().map_err(problem)?;
        Ok(self.store.create_saving_goal(user.id, &new).await?)
    }

    pub async fn update_saving_goal(
        &self,
        token: &str,
        goal: u64,
        mut fields: SavingGoalFields,
    ) -> Result<SavingGoal> {
        let user = self.authenticate(token).await?;
        fields.tidy().map_err(problem)?;
        Ok(self
            .store
            .update_saving_goal(user.id, goal, &fields)
            .await?)
    }

    pub async fn delete_saving_goal(&self, token: &str, goal: u64) -> Result<SavingGoal> {
        let user = self.authenticate(token).await?;
        Ok(self.store.delete_saving_goal(user.id, goal).await?)
    }

    pub async fn saving_goals(&self, token: &str, since: u64) -> Result<SavingGoalsResponse> {
        let user = self.authenticate(token).await?;
        Ok(self.store.saving_goals_since(user.id, since).await?)
    }

    pub async fn create_saving_entry(
        &self,
        token: &str,
        mut new: CreateSavingEntry,
    ) -> Result<SavingEntry> {
        let user = self.authenticate(token).await?;
        new.fields.tidy().map_err(problem)?;
        let entry = self.store.create_saving_entry(user.id, &new).await?;
        if entry.fields.amount > 0 {
            self.quest_event(user.id, QuestKind::SavingDeposited, entry.id)
                .await;
        }
        Ok(entry)
    }

    pub async fn delete_saving_entry(&self, token: &str, entry: u64) -> Result<SavingEntry> {
        let user = self.authenticate(token).await?;
        Ok(self.store.delete_saving_entry(user.id, entry).await?)
    }

    pub async fn saving_entries(&self, token: &str, since: u64) -> Result<SavingEntriesResponse> {
        let user = self.authenticate(token).await?;
        Ok(self.store.saving_entries_since(user.id, since).await?)
    }

    pub async fn create_receipt(&self, token: &str, mut new: CreateReceipt) -> Result<Receipt> {
        let user = self.authenticate(token).await?;
        new.fields.tidy().map_err(problem)?;
        Ok(self.store.create_receipt(user.id, &new).await?)
    }

    pub async fn update_receipt(
        &self,
        token: &str,
        receipt: u64,
        mut fields: ReceiptFields,
    ) -> Result<Receipt> {
        let user = self.authenticate(token).await?;
        fields.tidy().map_err(problem)?;
        Ok(self.store.update_receipt(user.id, receipt, &fields).await?)
    }

    pub async fn delete_receipt(&self, token: &str, receipt: u64) -> Result<Receipt> {
        let user = self.authenticate(token).await?;
        Ok(self.store.delete_receipt(user.id, receipt).await?)
    }

    pub async fn receipts(&self, token: &str, since: u64) -> Result<ReceiptsResponse> {
        let user = self.authenticate(token).await?;
        Ok(self.store.receipts_since(user.id, since).await?)
    }

    pub async fn currency(&self, token: &str, space: TaskSpace) -> Result<Currency> {
        let user = self.authenticate(token).await?;
        Ok(Currency {
            currency: self.store.currency(user.id, space).await?,
        })
    }

    pub async fn set_currency(&self, token: &str, set: SetCurrency) -> Result<Currency> {
        let user = self.authenticate(token).await?;
        if !CURRENCIES.contains(&set.currency.as_str()) {
            return Err(problem(MoneyProblem::Currency));
        }
        Ok(Currency {
            currency: self
                .store
                .set_currency(user.id, set.space, &set.currency)
                .await?,
        })
    }
}
