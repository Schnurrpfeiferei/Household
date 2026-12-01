//! Mirrors of the core's view models for the shared calendar.

use app_core as core;

use crate::SyncView;

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct EntryRow {
    /// What `EditEntry` and `DeleteEntry` take.
    pub id: String,
    pub title: String,
    /// A design token name.
    pub color: String,
    /// The colour in words.
    pub color_name: String,
    /// `YYYY-MM-DD`.
    pub day: String,
    pub day_text: Option<String>,
    /// Who made it, as a handle.
    pub owner: String,
    pub space: String,
    pub waiting: bool,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct ColorChoice {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct EntrySpaceChoice {
    pub household: Option<u64>,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct DayCell {
    /// `YYYY-MM-DD`.
    pub day: String,
    pub number: String,
    pub in_month: bool,
    pub today: bool,
    pub selected: bool,
    /// Up to three design token names.
    pub markers: Vec<String>,
    pub more: u32,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct DayDetail {
    pub day: String,
    pub title: String,
    pub entries: Vec<EntryRow>,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct CalendarView {
    /// `YYYY-MM`.
    pub month: String,
    pub month_title: String,
    /// Seven short names, Monday first.
    pub weekdays: Vec<String>,
    pub cells: Vec<DayCell>,
    pub on_today: bool,
    pub selected: Option<DayDetail>,
    pub today: Vec<EntryRow>,
    pub tomorrow: Vec<EntryRow>,
    pub colors: Vec<ColorChoice>,
    pub spaces: Vec<EntrySpaceChoice>,
    pub default_space: Option<u64>,
    pub sync: SyncView,
}

impl From<core::EntryRow> for EntryRow {
    fn from(value: core::EntryRow) -> Self {
        let core::EntryRow {
            id,
            title,
            color,
            color_name,
            day,
            day_text,
            owner,
            space,
            waiting,
        } = value;
        Self {
            id,
            title,
            color,
            color_name,
            day,
            day_text,
            owner,
            space,
            waiting,
        }
    }
}

impl From<core::CalendarView> for CalendarView {
    fn from(value: core::CalendarView) -> Self {
        let core::CalendarView {
            month,
            month_title,
            weekdays,
            cells,
            on_today,
            selected,
            today,
            tomorrow,
            colors,
            spaces,
            default_space,
            sync:
                core::SyncView {
                    offline,
                    waiting,
                    text,
                },
        } = value;
        let rows = |rows: Vec<core::EntryRow>| rows.into_iter().map(EntryRow::from).collect();
        Self {
            month,
            month_title,
            weekdays,
            cells: cells
                .into_iter()
                .map(|c| DayCell {
                    day: c.day,
                    number: c.number,
                    in_month: c.in_month,
                    today: c.today,
                    selected: c.selected,
                    markers: c.markers,
                    more: c.more,
                    label: c.label,
                })
                .collect(),
            on_today,
            selected: selected.map(|d| DayDetail {
                day: d.day,
                title: d.title,
                entries: rows(d.entries),
            }),
            today: rows(today),
            tomorrow: rows(tomorrow),
            colors: colors
                .into_iter()
                .map(|c| ColorChoice {
                    id: c.id,
                    name: c.name,
                })
                .collect(),
            spaces: spaces
                .into_iter()
                .map(|s| EntrySpaceChoice {
                    household: s.household,
                    name: s.name,
                })
                .collect(),
            default_space,
            sync: SyncView {
                offline,
                waiting,
                text,
            },
        }
    }
}
