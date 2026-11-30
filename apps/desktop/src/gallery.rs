//! Examples of every component. Their state lives here only; nothing is saved.

use gpui::{AnyElement, ClickEvent, Context, Entity, div, prelude::*, px, rgb};

use crate::text_input::TextInput;
use crate::theme::tokens::{self, space};
use crate::ui::{self, Kind, text};
use crate::view::HouseholdView;

const RANGES: [&str; 3] = ["Week", "Month", "Year"];
const DAYS: [(&str, &str); 7] = [
    ("Mon", "1"),
    ("Tue", "2"),
    ("Wed", "3"),
    ("Thu", "4"),
    ("Fri", "5"),
    ("Sat", "6"),
    ("Sun", "7"),
];
const ITEMS: [(&str, &str); 2] = [("Oat milk", "2 l"), ("Lemons", "4")];

pub struct Gallery {
    range: usize,
    day: usize,
    done: [bool; 2],
    hint_dismissed: bool,
    name: Entity<TextInput>,
    amount: Entity<TextInput>,
}

impl Gallery {
    pub fn new(window: &mut gpui::Window, cx: &mut Context<HouseholdView>) -> Self {
        let name = cx.new(|cx| TextInput::new("Recipe name", cx));
        let amount = cx.new(|cx| TextInput::new("Amount", cx));
        name.update(cx, |input, cx| input.set_text("Lemon orzo", window, cx));
        amount.update(cx, |input, cx| {
            input.invalid = true;
            input.set_text("12,x", window, cx);
        });
        Self {
            range: 0,
            day: 0,
            done: [true, false],
            hint_dismissed: false,
            name,
            amount,
        }
    }
}

impl HouseholdView {
    pub(crate) fn gallery(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let palette = self.theme.palette;
        let state = &self.gallery;
        let label = |content: &'static str| text(tokens::LABEL).child(content);
        let wrap = || div().flex().flex_wrap().items_center().gap(px(space::S3));

        let ranges = RANGES.iter().enumerate().map(|(index, name)| {
            ui::segment(palette, ("range", index), name, state.range == index).on_click(
                cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.gallery.range = index;
                    cx.notify();
                }),
            )
        });
        let days = DAYS.iter().enumerate().map(|(index, (weekday, number))| {
            ui::day(palette, ("day", index), weekday, number, state.day == index).on_click(
                cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.gallery.day = index;
                    cx.notify();
                }),
            )
        });
        let buttons = ui::card(palette)
            .child(label("Buttons"))
            .child(
                wrap()
                    .child(ui::button(palette, "solid", "Solid", Kind::Solid))
                    .child(ui::button(palette, "quiet", "Quiet", Kind::Quiet))
                    .child(ui::button(palette, "outline", "Outline", Kind::Outline))
                    .child(ui::small_button(palette, "small", "Small", Kind::Outline))
                    .child(ui::disabled_button(palette, "Disabled: example only"))
                    .child(ui::icon_button(palette, "add", "plus", "Add")),
            )
            .child(label("Segmented control"))
            .child(div().flex().child(ui::track(palette).children(ranges)))
            .child(label("Week strip"))
            .child(ui::track(palette).children(days));

        let chips = wrap()
            .child(ui::chip(
                "recipes",
                "Recipes",
                palette.recipes,
                palette.recipes_wash,
            ))
            .child(ui::chip(
                "kitchen",
                "Cooking",
                palette.cooking,
                palette.cooking_wash,
            ))
            .child(ui::chip(
                "money",
                "Money",
                palette.money,
                palette.money_wash,
            ))
            .child(ui::chip("home", "Home", palette.home, palette.home_wash));
        let checks = ITEMS.iter().enumerate().map(|(index, (name, amount))| {
            ui::check_row(palette, ("item", index), name, amount, state.done[index]).on_click(
                cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.gallery.done[index] = !this.gallery.done[index];
                    cx.notify();
                }),
            )
        });
        let lists = ui::card(palette)
            .child(label("Area chips"))
            .child(chips)
            .child(label("Checklist"))
            .child(div().flex().flex_col().children(checks))
            .child(label("Meter"))
            .child(ui::meter(
                palette,
                "286 of 450".into(),
                286. / 450.,
                palette.money,
            ))
            .child(ui::meta(palette, "286 of 450"));

        let fields = ui::card(palette)
            .child(ui::field(palette, "Recipe name", state.name.clone(), None))
            .child(ui::field(
                palette,
                "Amount",
                state.amount.clone(),
                Some("Enter a number, like 12,50"),
            ));

        let pebble = ui::pebble(palette)
            .child(ui::token(
                palette,
                "6",
                "weeks",
                palette.home,
                palette.home_wash,
            ))
            .child(ui::chip("home", "Home", palette.home, palette.home_wash))
            .child(text(tokens::ITEM).child("Water the plants"))
            .child(ui::note(palette, "every Friday"))
            .child(ui::small_button(palette, "done", "Done", Kind::Quiet));

        let mut screen = vec![
            ui::note(palette, "Examples only. Nothing here is saved.").into_any_element(),
            buttons.into_any_element(),
            lists.into_any_element(),
            fields.into_any_element(),
            pebble.into_any_element(),
        ];
        if !state.hint_dismissed {
            // The usual focus colour is too faint on the inverse card.
            let ring = palette.on_inverse;
            let dismiss = ui::small_button(palette, "not-now", "Not now", Kind::Quiet)
                .bg(rgb(palette.inverse))
                .text_color(rgb(palette.on_inverse))
                .border_color(rgb(palette.on_inverse))
                .focus_visible(move |style| style.border_color(rgb(ring)))
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.gallery.hint_dismissed = true;
                    cx.notify();
                }));
            let show = ui::small_button(palette, "show-me", "Show me", Kind::Quiet)
                .focus_visible(move |style| style.border_color(rgb(ring)));
            screen.push(
                ui::hint(palette)
                    .child(
                        div()
                            .flex()
                            .gap(px(space::S2))
                            .child(ui::icon("idea", palette.on_inverse))
                            .child(label("Suggestion")),
                    )
                    .child(text(tokens::ITEM).child("Thursday is free."))
                    .child(wrap().child(show).child(dismiss))
                    .into_any_element(),
            );
        }
        screen
    }
}
