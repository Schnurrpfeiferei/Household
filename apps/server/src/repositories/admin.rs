//! What the admin dashboard shows: counts and lists about accounts and
//! households, never what a household wrote. Every type here is also a page
//! prop, so it holds no secret and no email address.

use serde::Serialize;

/// Accounts and households listed on one page of a table.
pub const PER_PAGE: u32 = 25;

/// An account as the admin sees it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AdminUser {
    pub id: u64,
    /// The public name, as other members see it.
    pub name: String,
    pub is_admin: bool,
    pub banned: bool,
    pub created_ms: u64,
    pub last_seen_ms: Option<u64>,
    pub sessions: u32,
    pub households: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AdminUsers {
    pub users: Vec<AdminUser>,
    pub total: u64,
    pub page: u32,
    pub per_page: u32,
}

/// A household as the admin sees it: counts only.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AdminHousehold {
    pub id: u64,
    pub name: String,
    pub created_ms: u64,
    pub members: u32,
    pub owners: Vec<String>,
    /// Recipes, tasks, notes and expenses together.
    pub items: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AdminHouseholds {
    pub households: Vec<AdminHousehold>,
    pub total: u64,
    pub page: u32,
    pub per_page: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AdminMember {
    pub id: u64,
    pub name: String,
    pub is_owner: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AdminHouseholdDetail {
    pub household: AdminHousehold,
    pub members: Vec<AdminMember>,
}

/// One value on a day (`YYYY-MM-DD`) or under a label.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Point {
    pub label: String,
    pub value: u64,
}

/// The figures and charts of the dashboard's start page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Overview {
    pub days: u32,
    pub accounts: u64,
    pub households: u64,
    pub banned: u64,
    pub open_invites: u64,
    pub active_today: u64,
    pub new_accounts: Vec<Point>,
    pub new_households: Vec<Point>,
    pub active_accounts: Vec<Point>,
    pub content: Vec<Point>,
    pub household_sizes: Vec<Point>,
    pub imports_done: Vec<Point>,
    pub imports_failed: Vec<Point>,
}

/// What the admin asked of a list: a search text and a page, from 1.
#[derive(Debug, Clone, Default)]
pub struct ListQuery {
    pub search: String,
    pub page: u32,
}
