//! The Kiesel components, drawn with GPUI. They hold no state: what is
//! selected or ticked comes from the caller.

use gpui::{
    BoxShadow, Div, ElementId, FontWeight, Role, SharedString, Stateful, Svg, Toggled, div, point,
    prelude::*, px, relative, rgb, rgba, svg,
};

use crate::theme::icon_path;
use crate::theme::tokens::{self, Palette, TextStyle, radius, size, space};

/// A piece of text in one of the design system's styles.
pub fn text(style: TextStyle) -> Div {
    div()
        .font_family(style.family)
        .text_size(px(style.size))
        .line_height(px(style.line))
        .font_weight(FontWeight(style.weight))
        .when(style.italic, |this| this.italic())
}

pub fn note(palette: &Palette, content: impl Into<SharedString>) -> Div {
    text(tokens::NOTE)
        .text_color(rgb(palette.ink_soft))
        .child(content.into())
}

pub fn meta(palette: &Palette, content: impl Into<SharedString>) -> Div {
    text(tokens::META)
        .text_color(rgb(palette.ink_soft))
        .child(content.into())
}

pub fn icon(name: &str, color: u32) -> Svg {
    svg()
        .path(icon_path(name))
        .flex_none()
        .size(px(size::ICON))
        .text_color(rgb(color))
}

pub fn lifted(palette: &Palette) -> Vec<BoxShadow> {
    palette
        .shadow
        .iter()
        .map(|layer| BoxShadow {
            color: rgba(layer.rgba).into(),
            offset: point(px(0.), px(layer.y)),
            blur_radius: px(layer.blur),
            spread_radius: px(0.),
            inset: false,
        })
        .collect()
}

/// Anything that can be pressed: reachable with Tab, activated with Enter or
/// Space, with an outline while focused from the keyboard.
pub fn pressable(
    palette: &'static Palette,
    id: impl Into<ElementId>,
    name: impl Into<SharedString>,
) -> Stateful<Div> {
    let focus = palette.focus;
    div()
        .id(id.into())
        .role(Role::Button)
        .aria_label(name.into())
        .tab_index(0)
        .cursor_pointer()
        .border_2()
        .border_color(rgba(0))
        .focus_visible(move |style| style.border_color(rgb(focus)))
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Solid,
    Quiet,
    Outline,
    /// Deletes something.
    Danger,
}

fn pill(
    palette: &'static Palette,
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    kind: Kind,
    height: f32,
) -> Stateful<Div> {
    let label = label.into();
    pressable(palette, id, label.clone())
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .min_h(px(height))
        .px(px(space::S5))
        .rounded(px(radius::PILL))
        .map(|this| match kind {
            Kind::Solid => this
                .bg(rgb(palette.inverse))
                .text_color(rgb(palette.on_inverse)),
            Kind::Quiet => this.bg(rgb(palette.sunken)).text_color(rgb(palette.ink)),
            Kind::Outline => this
                .border_color(rgb(palette.control))
                .text_color(rgb(palette.ink)),
            Kind::Danger => this.bg(rgb(palette.danger)).text_color(rgb(palette.paper)),
        })
        .hover(|this| this.opacity(0.85))
        .child(text(tokens::LABEL).child(label))
}

pub fn button(
    palette: &'static Palette,
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    kind: Kind,
) -> Stateful<Div> {
    pill(palette, id, label, kind, size::CONTROL)
}

pub fn small_button(
    palette: &'static Palette,
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    kind: Kind,
) -> Stateful<Div> {
    pill(palette, id, label, kind, size::CONTROL_SMALL)
}

/// Dashed, not focusable, and saying why.
pub fn disabled_button(palette: &Palette, label: impl Into<SharedString>) -> Stateful<Div> {
    let label = label.into();
    div()
        .id("disabled-button")
        .role(Role::Button)
        .aria_label(label.clone())
        .flex()
        .items_center()
        .min_h(px(size::CONTROL))
        .px(px(space::S5))
        .rounded(px(radius::PILL))
        .border_1()
        .border_dashed()
        .border_color(rgb(palette.control))
        .text_color(rgb(palette.ink_soft))
        .child(text(tokens::LABEL).child(label))
}

pub fn icon_button(
    palette: &'static Palette,
    id: impl Into<ElementId>,
    name: &str,
    label: impl Into<SharedString>,
) -> Stateful<Div> {
    pressable(palette, id, label)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(size::CONTROL))
        .rounded(px(radius::PILL))
        .bg(rgb(palette.surface))
        .shadow(lifted(palette))
        .child(icon(name, palette.ink))
}

/// An icon on its own, without a background; `color` is its colour.
pub fn icon_action(
    palette: &'static Palette,
    id: impl Into<ElementId>,
    name: &str,
    label: impl Into<SharedString>,
    color: u32,
) -> Stateful<Div> {
    pressable(palette, id, label)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(size::CONTROL))
        .rounded(px(radius::PILL))
        .hover(|this| this.bg(rgb(palette.sunken)))
        .child(icon(name, color))
}

pub fn card(palette: &Palette) -> Div {
    div()
        .flex()
        .flex_col()
        .flex_none()
        .gap(px(space::S3))
        .p(px(space::S5))
        .rounded(px(radius::LARGE))
        .bg(rgb(palette.surface))
        .shadow(lifted(palette))
}

/// One item on a soft shape with four different corners.
pub fn pebble(palette: &Palette) -> Div {
    let [top_left, top_right, bottom_right, bottom_left] = tokens::PEBBLE;
    div()
        .relative()
        .flex()
        .flex_col()
        .flex_none()
        .items_center()
        .gap(px(space::S2))
        .pt(px(space::S6))
        .pb(px(space::S5))
        .px(px(space::S5))
        .rounded_tl(px(top_left))
        .rounded_tr(px(top_right))
        .rounded_br(px(bottom_right))
        .rounded_bl(px(bottom_left))
        .bg(rgb(palette.surface))
        .shadow(lifted(palette))
}

/// A count with its unit written out, placed on a pebble's corner.
pub fn token(
    palette: &Palette,
    count: impl Into<SharedString>,
    unit: impl Into<SharedString>,
    area: u32,
    wash: u32,
) -> Div {
    div()
        .absolute()
        .top(px(-space::S2))
        .right(px(-space::S1))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .min_w(px(space::S7))
        .min_h(px(space::S7))
        .px(px(space::S2))
        .rounded(px(radius::MEDIUM))
        .bg(rgb(wash))
        .text_color(rgb(area))
        .shadow(lifted(palette))
        .child(
            text(tokens::BODY)
                .font_weight(FontWeight::BOLD)
                .child(count.into()),
        )
        .child(text(tokens::META).child(unit.into()))
}

/// Names an area with an icon and a word. Not a button.
pub fn chip(icon_name: &str, label: impl Into<SharedString>, area: u32, wash: u32) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(space::S2))
        .px(px(space::S3))
        .py(px(space::S1))
        .rounded(px(radius::PILL))
        .bg(rgb(wash))
        .text_color(rgb(area))
        .child(icon(icon_name, area).size(px(14.)))
        .child(text(tokens::LABEL).child(label.into()))
}

pub fn check_row(
    palette: &'static Palette,
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    amount: impl Into<SharedString>,
    done: bool,
) -> Stateful<Div> {
    let (label, amount) = (label.into(), amount.into());
    pressable(palette, id, format!("{label}, {amount}"))
        .role(Role::CheckBox)
        .aria_toggled(if done { Toggled::True } else { Toggled::False })
        .flex()
        .items_center()
        .gap(px(space::S3))
        .min_h(px(size::ROW))
        .rounded(px(radius::SMALL))
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(space::S5))
                .rounded(px(space::S2))
                .border_1()
                .border_color(rgb(palette.control))
                .when(done, |tick| {
                    tick.bg(rgb(palette.inverse))
                        .border_color(rgb(palette.inverse))
                        .child(icon("tick", palette.on_inverse).size(px(space::S4)))
                }),
        )
        .child(
            text(tokens::BODY)
                .flex_1()
                .when(done, |what| {
                    what.line_through().text_color(rgb(palette.ink_soft))
                })
                .child(label),
        )
        .child(meta(palette, amount))
}

/// The track of a segmented control or week strip.
pub fn track(palette: &Palette) -> Div {
    div()
        .flex()
        .flex_none()
        .gap(px(space::S1))
        .p(px(space::S1))
        .rounded(px(radius::PILL))
        .bg(rgb(palette.sunken))
}

/// One choice of a segmented control; the selected one is filled.
pub fn segment(
    palette: &'static Palette,
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    selected: bool,
) -> Stateful<Div> {
    let label = label.into();
    choice(palette, id, label.clone(), selected)
        .min_h(px(size::SEGMENT))
        .px(px(space::S4))
        .child(text(tokens::LABEL).child(label))
}

/// One day of a week strip. `name` is the full date, for screen readers.
pub fn day(
    palette: &'static Palette,
    id: impl Into<ElementId>,
    weekday: impl Into<SharedString>,
    number: impl Into<SharedString>,
    name: impl Into<SharedString>,
    selected: bool,
) -> Stateful<Div> {
    let (weekday, number) = (weekday.into(), number.into());
    choice(palette, id, name, selected)
        .flex_col()
        .flex_1()
        .min_h(px(size::ROW))
        .child(text(tokens::META).child(weekday))
        .child(text(tokens::ITEM).child(number))
}

fn choice(
    palette: &'static Palette,
    id: impl Into<ElementId>,
    name: impl Into<SharedString>,
    selected: bool,
) -> Stateful<Div> {
    pressable(palette, id, name)
        .aria_toggled(if selected {
            Toggled::True
        } else {
            Toggled::False
        })
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(radius::PILL))
        .map(|this| {
            if selected {
                this.bg(rgb(palette.inverse))
                    .text_color(rgb(palette.on_inverse))
            } else {
                this.text_color(rgb(palette.ink_soft))
            }
        })
}

/// Progress, which the caller must also state in text.
pub fn meter(palette: &Palette, name: SharedString, fraction: f32, area: u32) -> Stateful<Div> {
    div()
        .id("meter")
        .role(Role::Meter)
        .aria_label(name)
        .flex_none()
        .h(px(10.))
        .rounded(px(radius::PILL))
        .border_1()
        .border_color(rgb(palette.line))
        .bg(rgb(palette.sunken))
        .child(
            div()
                .h_full()
                .w(relative(fraction.clamp(0., 1.)))
                .rounded(px(radius::PILL))
                .bg(rgb(area)),
        )
}

/// A visible label above its input, and the error below it.
pub fn field(
    palette: &Palette,
    label: impl Into<SharedString>,
    input: impl IntoElement,
    error: Option<SharedString>,
) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(space::S2))
        .child(text(tokens::LABEL).child(label.into()))
        .child(input)
        .when_some(error, |this, error| {
            this.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(space::S2))
                    .text_color(rgb(palette.danger))
                    .child(icon("warn", palette.danger))
                    .child(text(tokens::LABEL).child(error)),
            )
        })
}

/// The inverse card that holds one suggestion.
pub fn hint(palette: &Palette) -> Div {
    div()
        .flex()
        .flex_col()
        .flex_none()
        .gap(px(space::S3))
        .p(px(space::S4))
        .rounded(px(radius::MEDIUM))
        .bg(rgb(palette.inverse))
        .text_color(rgb(palette.on_inverse))
        .shadow(lifted(palette))
}
