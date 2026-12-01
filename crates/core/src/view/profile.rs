//! The view models of the wizard and the profile page.

use serde::{Deserialize, Serialize};

/// The screens of the wizard, in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OnboardingStep {
    /// The mascot says hello.
    Welcome,
    Handle,
    Name,
    /// Language and region.
    Region,
    Picture,
    Birthday,
    /// The mascot celebrates.
    Done,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct OnboardingView {
    pub step: OnboardingStep,
    /// Counted from 1; 0 on the welcome and success screens.
    pub number: u32,
    pub total: u32,
    pub can_skip: bool,
}

/// A setting that follows the device until chosen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RegionSetting {
    Language,
    /// The locale dates and numbers are written for.
    Format,
    Currency,
    FirstWeekday,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChoiceRow {
    pub value: String,
    pub label: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettingView {
    pub options: Vec<ChoiceRow>,
    /// The value in use.
    pub selected: String,
    /// Nothing was chosen, so the value is the device's.
    pub from_device: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegionView {
    pub language: SettingView,
    pub format: SettingView,
    pub currency: SettingView,
    pub first_weekday: SettingView,
}

/// What is wrong with what was entered, in words.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileErrors {
    pub handle: Option<String>,
    pub first_name: Option<String>,
    pub middle_name: Option<String>,
    pub surname: Option<String>,
    pub birthday: Option<String>,
    pub picture: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileView {
    /// The saved details; empty where there is none.
    pub handle: String,
    pub first_name: String,
    pub middle_name: String,
    pub surname: String,
    /// `YYYY-MM-DD`.
    pub birthday: String,
    /// Changes when the saved details do. Shells with native text fields fill
    /// them only then, so that typing is never overwritten.
    pub revision: u64,
    /// Shown where there is no picture.
    pub initials: String,
    pub has_picture: bool,
    /// Changes when the picture file the app holds does; 0 while it holds
    /// none.
    pub picture_revision: u64,
    pub saving: bool,
    pub uploading: bool,
    pub errors: ProfileErrors,
    pub region: RegionView,
}
