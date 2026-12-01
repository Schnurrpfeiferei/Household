//! The signed-in person's profile: what the wizard and the profile page show,
//! and the rules for what was entered. No I/O happens here, and the server
//! checks everything again.

use std::collections::VecDeque;

use i18n::{CalendarDate, DateLength, Language, Texts, region};
use jiff::Timestamp;
use jiff::civil::Date;
use jiff::tz::Offset;
use protocol::ErrorCode;
use protocol::profile::{
    MAX_NAME_CHARS, MAX_PICTURE_BYTES, MIN_BIRTH_YEAR, Profile, ProfileUpdate, normalize_handle,
    picture_type,
};

use crate::view::{
    ChoiceRow, OnboardingStep, OnboardingView, ProfileErrors, ProfileView, RegionSetting,
    RegionView, SettingView,
};

/// The steps that ask for something, in order.
const STEPS: [OnboardingStep; 5] = [
    OnboardingStep::Handle,
    OnboardingStep::Name,
    OnboardingStep::Region,
    OnboardingStep::Picture,
    OnboardingStep::Birthday,
];

/// What is wrong with something entered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Problem {
    HandleRules,
    HandleTaken,
    FirstNameMissing,
    NameUnusable,
    BirthdayInvalid,
    BirthdayInFuture,
    PictureTooLarge,
    NotAnImage,
}

impl Problem {
    pub fn key(self) -> &'static str {
        match self {
            Self::HandleRules => "error-handle-rules",
            Self::HandleTaken => "error-handle-taken",
            Self::FirstNameMissing => "error-first-name-missing",
            Self::NameUnusable => "error-name-unusable",
            Self::BirthdayInvalid => "error-birthday-invalid",
            Self::BirthdayInFuture => "error-birthday-future",
            Self::PictureTooLarge => "error-picture-too-large",
            Self::NotAnImage => "error-not-an-image",
        }
    }

    pub fn from_code(code: ErrorCode) -> Option<Self> {
        Some(match code {
            ErrorCode::InvalidHandle => Self::HandleRules,
            ErrorCode::HandleTaken => Self::HandleTaken,
            ErrorCode::InvalidName => Self::NameUnusable,
            ErrorCode::InvalidBirthday => Self::BirthdayInvalid,
            ErrorCode::BirthdayInFuture => Self::BirthdayInFuture,
            ErrorCode::PictureTooLarge => Self::PictureTooLarge,
            ErrorCode::NotAnImage => Self::NotAnImage,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Problems {
    pub handle: Option<Problem>,
    pub first_name: Option<Problem>,
    pub middle_name: Option<Problem>,
    pub surname: Option<Problem>,
    pub birthday: Option<Problem>,
    pub picture: Option<Problem>,
}

impl Problems {
    /// Puts a problem the server reported next to the field it is about, as far
    /// as the change that was sent tells which one.
    pub fn place(&mut self, problem: Problem, sent: &ProfileUpdate) {
        let field = match problem {
            Problem::HandleRules | Problem::HandleTaken => &mut self.handle,
            Problem::NameUnusable if sent.first_name.is_some() => &mut self.first_name,
            Problem::NameUnusable if sent.middle_name.is_some() => &mut self.middle_name,
            Problem::NameUnusable => &mut self.surname,
            Problem::FirstNameMissing => &mut self.first_name,
            Problem::BirthdayInvalid | Problem::BirthdayInFuture => &mut self.birthday,
            Problem::PictureTooLarge | Problem::NotAnImage => &mut self.picture,
        };
        *field = Some(problem);
    }
}

/// What the device says about itself.
#[derive(Debug, Default)]
pub(crate) struct Device {
    /// Preferred languages as BCP 47 tags, most preferred first.
    pub languages: Vec<String>,
    /// The locale the device writes dates and numbers for.
    pub locale: Option<String>,
    /// How far local time is ahead of UTC.
    pub utc_offset_minutes: i32,
}

impl Device {
    pub fn language(&self) -> Language {
        Language::negotiate(&self.languages)
    }

    pub fn locale(&self) -> String {
        self.locale
            .iter()
            .chain(&self.languages)
            .find_map(|tag| region::locale_tag(tag))
            .unwrap_or_else(|| "en-US".to_owned())
    }

    /// The date on this device, if the clock gives a usable one.
    /// A moment in words, as the device's clock shows it.
    pub(crate) fn date_time(&self, ms: u64, texts: &Texts) -> Option<String> {
        let moment = Timestamp::from_millisecond(i64::try_from(ms).ok()?).ok()?;
        let offset = Offset::from_seconds(self.utc_offset_minutes.checked_mul(60)?).ok()?;
        let local = offset.to_datetime(moment);
        let date = CalendarDate {
            year: i32::from(local.year()),
            month: u8::try_from(local.month()).ok()?,
            day: u8::try_from(local.day()).ok()?,
        };
        let hour = u8::try_from(local.hour()).ok()?;
        let minute = u8::try_from(local.minute()).ok()?;
        Some(texts.date_time(date, hour, minute))
    }

    pub(crate) fn today(&self, now_ms: u64) -> Option<Date> {
        let now = Timestamp::from_millisecond(i64::try_from(now_ms).ok()?).ok()?;
        let offset = Offset::from_seconds(self.utc_offset_minutes.checked_mul(60)?).ok()?;
        Some(offset.to_datetime(now).date())
    }
}

#[derive(Debug, Default)]
pub(crate) struct ProfileState {
    /// As the server last reported it; `None` until it has.
    pub saved: Option<Profile>,
    /// This device saw the profile complete before, so the app need not wait
    /// for the server to know that there is no wizard to show.
    pub known_complete: bool,
    /// The language to use until the server has answered.
    pub cached_language: Option<Language>,
    /// The server may hold something newer than `saved`.
    pub stale: bool,
    pub loading: bool,
    /// Changes sent so far, so that an older answer to a read is dropped.
    pub writes: u64,
    /// Entered details are on their way to the server.
    pub saving: bool,
    /// A new picture, or its removal, is on its way.
    pub uploading: bool,
    /// Region settings chosen but not yet confirmed, oldest first. The first
    /// is on its way.
    pub pending: VecDeque<(RegionSetting, String)>,
    pub onboarding: Option<OnboardingStep>,
    pub problems: Problems,
    /// Changes whenever `saved` does, so that shells refill their fields.
    pub revision: u64,
    /// The version of the picture whose bytes the app holds.
    pub picture_version: Option<u64>,
    /// The picture is being fetched.
    pub loading_picture: bool,
}

impl ProfileState {
    /// Takes a profile the server reported.
    pub fn accept(&mut self, profile: Profile) {
        let first = self.saved.is_none();
        let complete = profile.is_complete();
        if first && !complete {
            self.onboarding = Some(OnboardingStep::Welcome);
        } else if complete && self.onboarding == Some(OnboardingStep::Welcome) && !first {
            // Finished on another device before it was started here.
            self.onboarding = None;
        }
        // Only the details that fill a form count.
        let details = |p: &Profile| {
            (
                p.handle.clone(),
                p.first_name.clone(),
                p.middle_name.clone(),
                p.surname.clone(),
                p.birthday.clone(),
            )
        };
        if self.saved.as_ref().map(details) != Some(details(&profile)) {
            self.revision += 1;
        }
        self.cached_language = profile.language.as_deref().and_then(Language::from_code);
        self.saved = Some(profile);
    }

    /// A setting as chosen, whether or not the server has confirmed it.
    /// `None` follows the device.
    pub fn chosen(&self, setting: RegionSetting) -> Option<String> {
        if let Some((_, value)) = self.pending.iter().rev().find(|(s, _)| *s == setting) {
            return (!value.is_empty()).then(|| value.clone());
        }
        let saved = self.saved.as_ref()?;
        match setting {
            RegionSetting::Language => saved.language.clone(),
            RegionSetting::Format => saved.format_locale.clone(),
            RegionSetting::Currency => saved.currency.clone(),
            RegionSetting::FirstWeekday => saved.first_weekday.clone(),
        }
    }

    pub fn language(&self, device: &Device) -> Language {
        let chosen = if self.saved.is_none() && self.pending.is_empty() {
            self.cached_language
        } else {
            self.chosen(RegionSetting::Language)
                .and_then(|code| Language::from_code(&code))
        };
        chosen.unwrap_or_else(|| device.language())
    }

    pub fn format_locale(&self, device: &Device) -> String {
        self.chosen(RegionSetting::Format)
            .unwrap_or_else(|| device.locale())
    }

    /// The wizard's next step after the current one.
    pub fn advance(&mut self) {
        use OnboardingStep as Step;
        self.problems = Problems::default();
        self.onboarding = match self.onboarding {
            Some(Step::Welcome) => Some(Step::Handle),
            Some(Step::Handle) => Some(Step::Name),
            Some(Step::Name) => Some(Step::Region),
            Some(Step::Region) => Some(Step::Picture),
            Some(Step::Picture) => Some(Step::Birthday),
            Some(Step::Birthday) => Some(Step::Done),
            Some(Step::Done) | None => None,
        };
    }

    pub fn back(&mut self) {
        use OnboardingStep as Step;
        self.problems = Problems::default();
        self.onboarding = match self.onboarding {
            Some(Step::Handle) => Some(Step::Welcome),
            Some(Step::Name) => Some(Step::Handle),
            Some(Step::Region) => Some(Step::Name),
            Some(Step::Picture) => Some(Step::Region),
            Some(Step::Birthday) => Some(Step::Picture),
            other => other,
        };
    }

    pub fn onboarding_view(&self) -> Option<OnboardingView> {
        let step = self.onboarding?;
        let number = STEPS.iter().position(|s| *s == step).map_or(0, |i| i + 1);
        Some(OnboardingView {
            step,
            number: number as u32,
            total: STEPS.len() as u32,
            can_skip: matches!(
                step,
                OnboardingStep::Region | OnboardingStep::Picture | OnboardingStep::Birthday
            ),
        })
    }

    pub fn view(&self, device: &Device, texts: &Texts, picture: u64) -> Option<ProfileView> {
        let saved = self.saved.as_ref()?;
        let text = |value: &Option<String>| value.clone().unwrap_or_default();
        let problem = |p: Option<Problem>| p.map(|p| texts.get(p.key()));
        Some(ProfileView {
            handle: text(&saved.handle),
            first_name: text(&saved.first_name),
            middle_name: text(&saved.middle_name),
            surname: text(&saved.surname),
            birthday: text(&saved.birthday),
            revision: self.revision,
            initials: initials(saved),
            has_picture: saved.picture.is_some(),
            picture_revision: picture,
            saving: self.saving,
            uploading: self.uploading,
            errors: ProfileErrors {
                handle: problem(self.problems.handle),
                first_name: problem(self.problems.first_name),
                middle_name: problem(self.problems.middle_name),
                surname: problem(self.problems.surname),
                birthday: problem(self.problems.birthday),
                picture: problem(self.problems.picture),
            },
            region: self.region_view(device, texts),
        })
    }

    fn region_view(&self, device: &Device, texts: &Texts) -> RegionView {
        let setting = |setting, from_device: String, options: Vec<ChoiceRow>| {
            let chosen = self.chosen(setting);
            SettingView {
                from_device: chosen.is_none(),
                selected: chosen.unwrap_or(from_device),
                options,
            }
        };
        // The listed values, and whatever else is in use.
        let values = |listed: &[&str], used: [Option<String>; 2]| {
            let mut values: Vec<String> = listed.iter().map(|v| (*v).to_owned()).collect();
            for value in used.into_iter().flatten() {
                if !values.contains(&value) {
                    values.push(value);
                }
            }
            values
        };
        let rows = |values: Vec<String>, label: &dyn Fn(&str) -> String| {
            values
                .into_iter()
                .map(|value| ChoiceRow {
                    label: label(&value),
                    value,
                })
                .collect::<Vec<_>>()
        };

        let languages = Language::ALL
            .into_iter()
            .map(|language| ChoiceRow {
                value: language.code().to_owned(),
                label: language.name(),
            })
            .collect();

        let locale = device.locale();
        let listed: Vec<&str> = region::FORMAT_LOCALES.iter().map(|(tag, _)| *tag).collect();
        let used = [Some(locale.clone()), self.chosen(RegionSetting::Format)];
        let formats = rows(values(&listed, used), &|tag| {
            let name = region::FORMAT_LOCALES
                .iter()
                .find(|(listed, _)| *listed == tag)
                .map_or(tag, |(_, name)| *name);
            format!("{name} · {}", sample(texts.language(), tag))
        });

        let currency = region::currency_for(&locale).to_owned();
        let used = [Some(currency.clone()), self.chosen(RegionSetting::Currency)];
        let listed = region::CURRENCIES.map(|(code, _)| code);
        let currencies = rows(values(&listed, used), &|code| match region::CURRENCIES
            .iter()
            .find(|(listed, _)| *listed == code)
        {
            Some((_, name)) => format!("{code} · {}", texts.get(name)),
            None => code.to_owned(),
        });

        let weekday = region::first_weekday_for(&locale).to_owned();
        let used = [
            Some(weekday.clone()),
            self.chosen(RegionSetting::FirstWeekday),
        ];
        let weekdays = rows(values(&["monday", "saturday", "sunday"], used), &|day| {
            texts.get(match day {
                "monday" => "weekday-monday",
                "tuesday" => "weekday-tuesday",
                "wednesday" => "weekday-wednesday",
                "thursday" => "weekday-thursday",
                "friday" => "weekday-friday",
                "saturday" => "weekday-saturday",
                _ => "weekday-sunday",
            })
        });

        RegionView {
            language: setting(
                RegionSetting::Language,
                device.language().code().to_owned(),
                languages,
            ),
            format: setting(RegionSetting::Format, locale, formats),
            currency: setting(RegionSetting::Currency, currency, currencies),
            first_weekday: setting(RegionSetting::FirstWeekday, weekday, weekdays),
        }
    }
}

/// How a locale writes a date and a number.
fn sample(language: Language, locale: &str) -> String {
    let texts = Texts::with_formats(language, locale);
    let date = CalendarDate {
        year: 2026,
        month: 12,
        day: 31,
    };
    format!(
        "{} · {}",
        texts.date(date, DateLength::Short),
        texts.number(1234.5, Some(2))
    )
}

/// The first letters of the first name and the surname, or of the handle.
fn initials(profile: &Profile) -> String {
    let first = |value: &Option<String>| value.as_deref().and_then(|v| v.chars().next());
    let mut letters: String = [first(&profile.first_name), first(&profile.surname)]
        .into_iter()
        .flatten()
        .collect();
    if letters.is_empty() {
        letters.extend(first(&profile.handle));
    }
    letters.to_uppercase()
}

/// Details as entered in a form; `None` for a field the form does not have.
#[derive(Debug, Default)]
pub(crate) struct Entered {
    pub handle: Option<String>,
    pub first_name: Option<String>,
    pub middle_name: Option<String>,
    pub surname: Option<String>,
    pub birthday: Option<String>,
}

/// What to send: the entered details that differ from the saved ones, or what
/// is wrong with them.
pub(crate) fn check(
    entered: Entered,
    saved: &Profile,
    device: &Device,
    now_ms: u64,
) -> Result<ProfileUpdate, Problems> {
    let mut problems = Problems::default();
    let changed = |value: String, saved: &Option<String>| {
        (value != saved.as_deref().unwrap_or_default()).then_some(value)
    };

    let handle = entered.handle.and_then(|handle| {
        let normalized = normalize_handle(&handle);
        if normalized.is_none() {
            problems.handle = Some(Problem::HandleRules);
        }
        changed(normalized?, &saved.handle)
    });

    let name = |value: Option<String>, slot: &mut Option<Problem>, saved: &Option<String>| {
        let value = value?.trim().to_owned();
        if value.chars().count() > MAX_NAME_CHARS || value.chars().any(char::is_control) {
            *slot = Some(Problem::NameUnusable);
        }
        changed(value, saved)
    };
    if entered
        .first_name
        .as_deref()
        .is_some_and(|n| n.trim().is_empty())
    {
        problems.first_name = Some(Problem::FirstNameMissing);
    }
    let first_name = name(
        entered.first_name,
        &mut problems.first_name,
        &saved.first_name,
    );
    let middle_name = name(
        entered.middle_name,
        &mut problems.middle_name,
        &saved.middle_name,
    );
    let surname = name(entered.surname, &mut problems.surname, &saved.surname);

    let birthday = entered.birthday.and_then(|birthday| {
        let birthday = birthday.trim().to_owned();
        if !birthday.is_empty() {
            problems.birthday = birthday_problem(&birthday, device.today(now_ms));
        }
        changed(birthday, &saved.birthday)
    });

    if problems != Problems::default() {
        return Err(problems);
    }
    Ok(ProfileUpdate {
        handle,
        first_name,
        middle_name,
        surname,
        birthday,
        ..ProfileUpdate::default()
    })
}

fn birthday_problem(text: &str, today: Option<Date>) -> Option<Problem> {
    let Ok(date) = text.parse::<Date>() else {
        return Some(Problem::BirthdayInvalid);
    };
    if date.to_string() != text || date.year() < MIN_BIRTH_YEAR {
        Some(Problem::BirthdayInvalid)
    } else if today.is_some_and(|today| date > today) {
        Some(Problem::BirthdayInFuture)
    } else {
        None
    }
}

/// Whether a file may be uploaded as a picture.
pub(crate) fn picture_problem(bytes: &[u8]) -> Option<Problem> {
    if bytes.len() > MAX_PICTURE_BYTES {
        Some(Problem::PictureTooLarge)
    } else if picture_type(bytes).is_none() {
        Some(Problem::NotAnImage)
    } else {
        None
    }
}
