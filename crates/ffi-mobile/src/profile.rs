//! Mirrors of the core's wizard and profile views.

use app_core as core;

#[derive(Debug, Clone, Copy, PartialEq, uniffi::Enum)]
pub enum OnboardingStep {
    Welcome,
    Handle,
    Name,
    Region,
    Picture,
    Birthday,
    Done,
}

#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct OnboardingView {
    pub step: OnboardingStep,
    /// Counted from 1; 0 on the welcome and success screens.
    pub number: u32,
    pub total: u32,
    pub can_skip: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, uniffi::Enum)]
pub enum RegionSetting {
    Language,
    Format,
    Currency,
    FirstWeekday,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct ChoiceRow {
    pub value: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct SettingView {
    pub options: Vec<ChoiceRow>,
    pub selected: String,
    pub from_device: bool,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct RegionView {
    pub language: SettingView,
    pub format: SettingView,
    pub currency: SettingView,
    pub first_weekday: SettingView,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct ProfileErrors {
    pub handle: Option<String>,
    pub first_name: Option<String>,
    pub middle_name: Option<String>,
    pub surname: Option<String>,
    pub birthday: Option<String>,
    pub picture: Option<String>,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct ProfileView {
    pub handle: String,
    pub first_name: String,
    pub middle_name: String,
    pub surname: String,
    /// `YYYY-MM-DD`, or empty.
    pub birthday: String,
    /// Refill text fields only when this changes.
    pub revision: u64,
    pub initials: String,
    pub has_picture: bool,
    /// Read the picture again when this changes; 0 while there is none.
    pub picture_revision: u64,
    pub saving: bool,
    pub uploading: bool,
    pub errors: ProfileErrors,
    pub region: RegionView,
}

impl From<core::OnboardingStep> for OnboardingStep {
    fn from(value: core::OnboardingStep) -> Self {
        use core::OnboardingStep as S;
        match value {
            S::Welcome => Self::Welcome,
            S::Handle => Self::Handle,
            S::Name => Self::Name,
            S::Region => Self::Region,
            S::Picture => Self::Picture,
            S::Birthday => Self::Birthday,
            S::Done => Self::Done,
        }
    }
}

impl From<core::OnboardingView> for OnboardingView {
    fn from(value: core::OnboardingView) -> Self {
        let core::OnboardingView {
            step,
            number,
            total,
            can_skip,
        } = value;
        Self {
            step: step.into(),
            number,
            total,
            can_skip,
        }
    }
}

impl From<RegionSetting> for core::RegionSetting {
    fn from(value: RegionSetting) -> Self {
        match value {
            RegionSetting::Language => Self::Language,
            RegionSetting::Format => Self::Format,
            RegionSetting::Currency => Self::Currency,
            RegionSetting::FirstWeekday => Self::FirstWeekday,
        }
    }
}

impl From<core::SettingView> for SettingView {
    fn from(value: core::SettingView) -> Self {
        let core::SettingView {
            options,
            selected,
            from_device,
        } = value;
        Self {
            options: options
                .into_iter()
                .map(|core::ChoiceRow { value, label }| ChoiceRow { value, label })
                .collect(),
            selected,
            from_device,
        }
    }
}

impl From<core::ProfileView> for ProfileView {
    fn from(value: core::ProfileView) -> Self {
        let core::ProfileView {
            handle,
            first_name,
            middle_name,
            surname,
            birthday,
            revision,
            initials,
            has_picture,
            picture_revision,
            saving,
            uploading,
            errors,
            region,
        } = value;
        let core::ProfileErrors {
            handle: handle_error,
            first_name: first_name_error,
            middle_name: middle_name_error,
            surname: surname_error,
            birthday: birthday_error,
            picture: picture_error,
        } = errors;
        let core::RegionView {
            language,
            format,
            currency,
            first_weekday,
        } = region;
        Self {
            handle,
            first_name,
            middle_name,
            surname,
            birthday,
            revision,
            initials,
            has_picture,
            picture_revision,
            saving,
            uploading,
            errors: ProfileErrors {
                handle: handle_error,
                first_name: first_name_error,
                middle_name: middle_name_error,
                surname: surname_error,
                birthday: birthday_error,
                picture: picture_error,
            },
            region: RegionView {
                language: language.into(),
                format: format.into(),
                currency: currency.into(),
                first_weekday: first_weekday.into(),
            },
        }
    }
}
