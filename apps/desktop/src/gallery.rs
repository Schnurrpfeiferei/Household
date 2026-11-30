//! Examples of every component. Their state lives here only; nothing is saved.

use app_core::{CalendarDate, Texts, Value};
use gpui::{AnyElement, ClickEvent, Context, Entity, div, prelude::*, px, rgb};

use crate::text_input::TextInput;
use crate::theme::tokens::{self, space};
use crate::ui::{self, Kind, text};
use crate::view::HouseholdView;

/// Catalog keys of the segmented control's choices.
const RANGES: [&str; 3] = ["range-week", "range-month", "range-year"];
/// The first day of the example week strip.
const WEEK: CalendarDate = CalendarDate {
    year: 2026,
    month: 11,
    day: 30,
};

pub struct Gallery {
    range: usize,
    day: usize,
    done: [bool; 2],
    hint_dismissed: bool,
    name: Entity<TextInput>,
    amount: Entity<TextInput>,
}

impl Gallery {
    pub fn new(texts: &Texts, window: &mut gpui::Window, cx: &mut Context<HouseholdView>) -> Self {
        let name = cx.new(|cx| TextInput::new("", cx));
        let amount = cx.new(|cx| TextInput::new("", cx));
        amount.update(cx, |input, cx| {
            input.invalid = true;
            input.set_text("12,x", window, cx);
        });
        let gallery = Self {
            range: 0,
            day: 0,
            done: [true, false],
            hint_dismissed: false,
            name,
            amount,
        };
        gallery.translate(texts, window, cx);
        gallery
    }

    /// Puts the example fields into another language.
    pub fn translate(
        &self,
        texts: &Texts,
        window: &mut gpui::Window,
        cx: &mut Context<HouseholdView>,
    ) {
        self.name.update(cx, |input, cx| {
            input.set_placeholder(texts.get("field-recipe-name"), cx);
            input.set_text(&texts.get("example-recipe"), window, cx);
        });
        self.amount.update(cx, |input, cx| {
            input.set_placeholder(texts.get("field-amount"), cx);
        });
    }
}

impl HouseholdView {
    pub(crate) fn gallery(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let palette = self.theme.palette;
        let texts = self.texts;
        let state = &self.gallery;
        let label = |key: &str| text(tokens::LABEL).child(self.t(key));
        let wrap = || div().flex().flex_wrap().items_center().gap(px(space::S3));

        let ranges = RANGES.iter().enumerate().map(|(index, key)| {
            ui::segment(palette, ("range", index), self.t(key), state.range == index).on_click(
                cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.gallery.range = index;
                    cx.notify();
                }),
            )
        });
        let days = texts
            .week(WEEK)
            .into_iter()
            .enumerate()
            .map(|(index, day)| {
                let selected = state.day == index;
                ui::day(
                    palette,
                    ("day", index),
                    day.weekday,
                    day.number,
                    day.name,
                    selected,
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.gallery.day = index;
                    cx.notify();
                }))
            });
        let buttons = ui::card(palette)
            .child(label("gallery-buttons"))
            .child(
                wrap()
                    .child(ui::button(
                        palette,
                        "solid",
                        self.t("button-solid"),
                        Kind::Solid,
                    ))
                    .child(ui::button(
                        palette,
                        "quiet",
                        self.t("button-quiet"),
                        Kind::Quiet,
                    ))
                    .child(ui::button(
                        palette,
                        "outline",
                        self.t("button-outline"),
                        Kind::Outline,
                    ))
                    .child(ui::small_button(
                        palette,
                        "small",
                        self.t("button-small"),
                        Kind::Outline,
                    ))
                    .child(ui::disabled_button(palette, self.t("button-disabled")))
                    .child(ui::icon_button(
                        palette,
                        "add",
                        "plus",
                        self.t("action-add"),
                    )),
            )
            .child(label("gallery-segmented"))
            .child(div().flex().child(ui::track(palette).children(ranges)))
            .child(label("gallery-week-strip"))
            .child(ui::track(palette).children(days));

        let chips = wrap()
            .child(ui::chip(
                "recipes",
                self.t("chip-recipes"),
                palette.recipes,
                palette.recipes_wash,
            ))
            .child(ui::chip(
                "kitchen",
                self.t("chip-cooking"),
                palette.cooking,
                palette.cooking_wash,
            ))
            .child(ui::chip(
                "money",
                self.t("area-money"),
                palette.money,
                palette.money_wash,
            ))
            .child(ui::chip(
                "home",
                self.t("area-home"),
                palette.home,
                palette.home_wash,
            ));
        let items = [
            (
                "item-oat-milk",
                texts.format("quantity-litres", &[("amount", Value::Number(2.))]),
            ),
            ("item-lemons", texts.number(4., None)),
        ];
        let checks = items.into_iter().enumerate().map(|(index, (key, amount))| {
            ui::check_row(
                palette,
                ("item", index),
                self.t(key),
                amount,
                state.done[index],
            )
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.gallery.done[index] = !this.gallery.done[index];
                cx.notify();
            }))
        });
        let spent = texts.format(
            "meter-spent",
            &[
                ("spent", texts.amount(28600, "EUR").into()),
                ("budget", texts.amount(45000, "EUR").into()),
            ],
        );
        let lists = ui::card(palette)
            .child(label("gallery-chips"))
            .child(chips)
            .child(label("gallery-checklist"))
            .child(div().flex().flex_col().children(checks))
            .child(label("gallery-meter"))
            .child(ui::meter(
                palette,
                spent.clone().into(),
                286. / 450.,
                palette.money,
            ))
            .child(ui::meta(palette, spent));

        let example = texts.number(12.5, Some(2));
        let fields = ui::card(palette)
            .child(ui::field(
                palette,
                self.t("field-recipe-name"),
                state.name.clone(),
                None,
            ))
            .child(ui::field(
                palette,
                self.t("field-amount"),
                state.amount.clone(),
                Some(
                    texts
                        .format("error-not-a-number", &[("example", example.into())])
                        .into(),
                ),
            ));

        let pebble = ui::pebble(palette)
            .child(ui::token(
                palette,
                texts.number(6., None),
                texts.format("token-weeks", &[("count", 6.into())]),
                palette.home,
                palette.home_wash,
            ))
            .child(ui::chip(
                "home",
                self.t("area-home"),
                palette.home,
                palette.home_wash,
            ))
            .child(text(tokens::ITEM).child(self.t("chore-water-plants")))
            .child(ui::note(palette, self.t("chore-every-friday")))
            .child(ui::small_button(
                palette,
                "done",
                self.t("action-done"),
                Kind::Quiet,
            ));

        let mut screen = vec![
            ui::note(palette, self.t("gallery-note")).into_any_element(),
            buttons.into_any_element(),
            lists.into_any_element(),
            fields.into_any_element(),
            pebble.into_any_element(),
        ];
        if !state.hint_dismissed {
            // The usual focus colour is too faint on the inverse card.
            let ring = palette.on_inverse;
            let dismiss = ui::small_button(palette, "not-now", self.t("hint-not-now"), Kind::Quiet)
                .bg(rgb(palette.inverse))
                .text_color(rgb(palette.on_inverse))
                .border_color(rgb(palette.on_inverse))
                .focus_visible(move |style| style.border_color(rgb(ring)))
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.gallery.hint_dismissed = true;
                    cx.notify();
                }));
            let show = ui::small_button(palette, "show-me", self.t("hint-show-me"), Kind::Quiet)
                .focus_visible(move |style| style.border_color(rgb(ring)));
            screen.push(
                ui::hint(palette)
                    .child(
                        div()
                            .flex()
                            .gap(px(space::S2))
                            .child(ui::icon("idea", palette.on_inverse))
                            .child(label("hint-suggestion")),
                    )
                    .child(text(tokens::ITEM).child(self.t("hint-thursday-free")))
                    .child(wrap().child(show).child(dismiss))
                    .into_any_element(),
            );
        }
        screen
    }
}
