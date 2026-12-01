//! The space switcher, the household screen and an opened household invite.
//! The core decides what each shows.

use app_core::{Destination, Event, HouseholdView as Household, JoinStep, SpacesView};
use gpui::{
    AnyElement, ClickEvent, ClipboardItem, Context, Entity, Role, SharedString, Window, div,
    prelude::*, px, rgb,
};

use crate::text_input::TextInput;
use crate::theme::tokens::{self, radius, size, space};
use crate::ui::{self, Kind, text};
use crate::view::HouseholdView;

/// The household screen's own state: its fields and what was picked in them.
pub(crate) struct Forms {
    pub name: Entity<TextInput>,
    pub link: Entity<TextInput>,
    /// The chosen lifetime of the next link, in days.
    days: Option<u32>,
    /// The link on show was copied.
    copied: bool,
    /// The core's count of when to empty the fields.
    revision: u64,
}

impl Forms {
    pub fn new(name: Entity<TextInput>, link: Entity<TextInput>) -> Self {
        Self {
            name,
            link,
            days: None,
            copied: false,
            revision: 0,
        }
    }
}

impl HouseholdView {
    /// Follows a new snapshot, given the link that was on show before it.
    pub(crate) fn apply_spaces(
        &mut self,
        link_before: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if link_before.as_deref() != self.share_link() {
            self.forms.copied = false;
        }
        let revision = self.vm.spaces.as_ref().map_or(0, |s| s.form_revision);
        if revision != self.forms.revision || self.vm.spaces.is_none() {
            self.forms.revision = revision;
            for field in [&self.forms.name, &self.forms.link] {
                field.update(cx, |input, cx| input.set_text("", window, cx));
            }
        }
    }

    pub(crate) fn share_link(&self) -> Option<&str> {
        let household = self.vm.spaces.as_ref()?.household.as_ref()?;
        household.share_link.as_deref()
    }

    pub(crate) fn create_household(&mut self, cx: &mut Context<Self>) {
        let name = self.forms.name.read(cx).text().to_owned();
        self.core.dispatch(Event::CreateHousehold { name });
    }

    pub(crate) fn open_pasted_link(&mut self, cx: &mut Context<Self>) {
        let link = self.forms.link.read(cx).text().to_owned();
        self.core.dispatch(Event::OpenInviteLink { link });
    }

    /// The switcher and the latest news about a membership.
    pub(crate) fn space_bar(&self) -> Option<AnyElement> {
        let palette = self.theme.palette;
        let spaces = self.vm.spaces.as_ref()?;
        let choices = spaces.spaces.iter().map(|choice| {
            let core = self.core.clone();
            let household = choice.id;
            // Zero is no household's id, so it can stand for the personal one.
            let id = ("space", household.unwrap_or(0));
            ui::segment(palette, id, choice.name.clone(), choice.selected)
                .on_click(move |_, _, _| core.dispatch(Event::SelectSpace { household }))
        });
        let manage = (self.vm.destination != Destination::Household).then(|| {
            self.event_button(
                "manage-spaces",
                self.t("space-manage"),
                Kind::Outline,
                Event::Navigate {
                    to: Destination::Household,
                },
            )
        });
        let notice = spaces.notice.clone().map(|notice| {
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(px(space::S3))
                .child(text(tokens::LABEL).flex_1().child(notice))
                .child(self.event_button(
                    "dismiss-notice",
                    self.t("action-dismiss"),
                    Kind::Quiet,
                    Event::DismissError,
                ))
        });
        Some(
            div()
                .flex()
                .flex_col()
                .flex_none()
                .gap(px(space::S2))
                .child(text(tokens::LABEL).child(self.t("space-switch")))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(px(space::S2))
                        .child(ui::track(palette).flex_wrap().children(choices))
                        .children(manage),
                )
                .children(notice)
                .into_any_element(),
        )
    }

    pub(crate) fn household_page(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(spaces) = &self.vm.spaces else {
            return Vec::new();
        };
        let mut cards = Vec::new();
        if let Some(household) = &spaces.household {
            cards.push(self.members_card(household));
            cards.extend(self.confirm_card(household));
            cards.extend(self.invites_card(household, cx));
        }
        cards.push(self.create_card(spaces, cx));
        cards.push(self.paste_card(cx));
        cards
    }

    fn members_card(&self, household: &Household) -> AnyElement {
        let palette = self.theme.palette;
        let members = household.members.iter().flatten().map(|member| {
            let name = if member.you {
                format!(
                    "{} ({})",
                    member.name,
                    self.texts.get("household-member-you")
                )
            } else {
                member.name.clone()
            };
            let remove = member.can_remove.then(|| {
                let busy = household.removing == Some(member.id);
                let label = self.t(if busy {
                    "household-removing"
                } else {
                    "household-remove"
                });
                let core = self.core.clone();
                let user = member.id;
                ui::small_button(palette, ("remove-member", user.0), label, Kind::Quiet)
                    .aria_label(SharedString::from(member.remove_label.clone()))
                    .on_click(move |_, _, _| core.dispatch(Event::RemoveMember { user }))
            });
            row(palette.line)
                .child(
                    div()
                        .flex_1()
                        .child(text(tokens::LABEL).child(name))
                        .child(ui::meta(palette, member.role.clone())),
                )
                .children(remove)
        });
        let loading = household
            .members
            .is_none()
            .then(|| ui::meta(palette, self.t("household-members-loading")));
        let leaving = household.removing.is_some_and(|user| {
            let mut members = household.members.iter().flatten();
            members.any(|m| m.you && m.id == user)
        });
        let leave = household.can_leave.then(|| {
            self.event_button(
                "leave-household",
                self.t(if leaving {
                    "household-leaving"
                } else {
                    "household-leave"
                }),
                Kind::Quiet,
                Event::LeaveHousehold,
            )
        });
        ui::card(palette)
            .gap(px(space::S3))
            .child(
                div()
                    .child(text(tokens::ITEM).child(household.name.clone()))
                    .child(ui::meta(palette, household.role.clone())),
            )
            .child(text(tokens::LABEL).child(self.t("household-members")))
            .children(loading)
            .children(members)
            .children(
                household
                    .leave_note
                    .clone()
                    .map(|note| ui::meta(palette, note)),
            )
            .children(leave)
            .into_any_element()
    }

    /// The question before leaving or removing someone.
    fn confirm_card(&self, household: &Household) -> Option<AnyElement> {
        let palette = self.theme.palette;
        let confirm = household.confirm.as_ref()?;
        let card = ui::card(palette)
            .id("confirm")
            .role(Role::AlertDialog)
            .aria_label(SharedString::from(confirm.title.clone()))
            .gap(px(space::S3))
            .child(text(tokens::ITEM).child(confirm.title.clone()))
            .child(ui::note(palette, confirm.note.clone()))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(space::S3))
                    .child(self.event_button(
                        "confirm-go",
                        confirm.action.clone(),
                        Kind::Solid,
                        Event::ConfirmHousehold,
                    ))
                    .child(self.event_button(
                        "confirm-cancel",
                        self.t("household-cancel"),
                        Kind::Quiet,
                        Event::DismissConfirm,
                    )),
            );
        Some(card.into_any_element())
    }

    fn invites_card(&self, household: &Household, cx: &mut Context<Self>) -> Option<AnyElement> {
        let palette = self.theme.palette;
        let invites = household.invites.as_ref()?;
        let default = invites.validity.iter().find(|c| c.is_default);
        let days = self.forms.days.or(default.map(|c| c.days)).unwrap_or(1);
        let choices = invites.validity.iter().map(|choice| {
            let value = choice.days;
            ui::segment(
                palette,
                ("validity", u64::from(value)),
                choice.label.clone(),
                value == days,
            )
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.forms.days = Some(value);
                cx.notify();
            }))
        });
        let create = self.event_button(
            "create-invite",
            self.t(if invites.creating {
                "admin-invite-creating"
            } else {
                "admin-invite-create"
            }),
            Kind::Solid,
            Event::CreateHouseholdInvite { valid_days: days },
        );
        let new_link = household.share_link.clone().map(|link| {
            let copy = link.clone();
            div()
                .flex()
                .flex_col()
                .gap(px(space::S2))
                .child(text(tokens::LABEL).child(self.t("admin-invite-new")))
                .child(text(tokens::BODY).child(link))
                .child(ui::meta(palette, self.t("admin-invite-new-note")))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(space::S3))
                        .child(
                            ui::small_button(
                                palette,
                                "copy-invite",
                                self.t("admin-invite-copy"),
                                Kind::Outline,
                            )
                            .on_click(cx.listener(
                                move |this, _: &ClickEvent, _, cx| {
                                    cx.write_to_clipboard(ClipboardItem::new_string(copy.clone()));
                                    this.forms.copied = true;
                                    cx.notify();
                                },
                            )),
                        )
                        .child(self.event_button(
                            "dismiss-invite",
                            self.t("action-dismiss"),
                            Kind::Quiet,
                            Event::DismissHouseholdInviteLink,
                        )),
                )
                .when(self.forms.copied, |block| {
                    block.child(ui::meta(palette, self.t("admin-invite-copied")))
                })
        });
        let state = match &invites.list {
            None => Some("admin-invites-loading"),
            Some(list) if list.is_empty() => Some("admin-invites-none"),
            Some(_) => None,
        };
        let open = invites.list.iter().flatten().map(|invite| {
            let busy = invites.cancelling == Some(invite.id);
            let label = self.t(if busy {
                "admin-invite-cancelling"
            } else {
                "admin-invite-cancel"
            });
            let core = self.core.clone();
            let id = invite.id;
            row(palette.line)
                .child(
                    div()
                        .flex_1()
                        .child(ui::meta(palette, invite.created.clone()))
                        .child(ui::meta(palette, invite.expires.clone())),
                )
                .child(
                    ui::small_button(palette, ("cancel-invite", id), label, Kind::Quiet)
                        .aria_label(SharedString::from(invite.cancel_label.clone()))
                        .on_click(move |_, _, _| {
                            core.dispatch(Event::CancelHouseholdInvite { id });
                        }),
                )
        });
        let card = ui::card(palette)
            .gap(px(space::S3))
            .child(text(tokens::LABEL).child(self.t("admin-invites")))
            .child(ui::meta(palette, self.t("household-invites-note")))
            .child(text(tokens::LABEL).child(self.t("admin-invite-validity")))
            .child(div().flex().child(ui::track(palette).children(choices)))
            .child(create)
            .children(new_link)
            .child(text(tokens::LABEL).child(self.t("admin-invites-open")))
            .children(state.map(|key| ui::meta(palette, self.t(key))))
            .children(open);
        Some(card.into_any_element())
    }

    fn create_card(&self, spaces: &SpacesView, cx: &mut Context<Self>) -> AnyElement {
        let palette = self.theme.palette;
        let label = self.t(if spaces.creating {
            "household-creating"
        } else {
            "household-create"
        });
        ui::card(palette)
            .gap(px(space::S3))
            .child(text(tokens::LABEL).child(self.t("household-create-title")))
            .child(ui::meta(palette, self.t("household-create-note")))
            .child(ui::field(
                palette,
                self.t("household-name"),
                self.forms.name.clone(),
                spaces.name_error.clone().map(Into::into),
            ))
            .child(
                ui::button(palette, "create-household", label, Kind::Solid)
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.create_household(cx))),
            )
            .into_any_element()
    }

    fn paste_card(&self, cx: &mut Context<Self>) -> AnyElement {
        let palette = self.theme.palette;
        ui::card(palette)
            .gap(px(space::S3))
            .child(text(tokens::LABEL).child(self.t("household-link-title")))
            .child(ui::field(
                palette,
                self.t("household-link-label"),
                self.forms.link.clone(),
                None,
            ))
            .child(
                ui::button(
                    palette,
                    "open-link",
                    self.t("household-link-open"),
                    Kind::Outline,
                )
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.open_pasted_link(cx))),
            )
            .into_any_element()
    }

    /// The mascot, who the invite is from and what to do about it, without the
    /// button that accepts.
    pub(crate) fn invitation(&self, window: &Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let palette = self.theme.palette;
        let Some(join) = &self.vm.join else {
            return Vec::new();
        };
        let stage = self.mascot.map(|playing| {
            div()
                .w_full()
                .p(px(space::S3))
                .rounded(px(radius::LARGE))
                .bg(rgb(palette.sunken))
                .child(playing.element(palette.ink_soft, cx.reduce_motion(), window))
                .into_any_element()
        });
        let title = text(tokens::TITLE)
            .id("join-heading")
            .role(Role::Heading)
            .aria_level(1)
            .aria_label(SharedString::from(join.title.clone()))
            .text_center()
            .child(join.title.clone())
            .into_any_element();
        let note = ui::note(palette, join.note.clone())
            .text_center()
            .into_any_element();
        stage.into_iter().chain([title, note]).collect()
    }

    /// The button that declines the invite or puts it away.
    pub(crate) fn dismiss_invite(&self) -> Option<AnyElement> {
        let label = self.vm.join.as_ref()?.dismiss_label.clone();
        let button = self.event_button("dismiss-invite", label, Kind::Quiet, Event::DismissInvite);
        Some(button.into_any_element())
    }

    /// An opened invite on a screen of its own.
    pub(crate) fn join_screen(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let palette = self.theme.palette;
        let step = self.vm.join.as_ref().map(|join| join.step);
        let accept = matches!(step, Some(JoinStep::Offer | JoinStep::Joining)).then(|| {
            self.event_button(
                "accept-invite",
                self.t(if step == Some(JoinStep::Joining) {
                    "join-joining"
                } else {
                    "join-accept"
                }),
                Kind::Solid,
                Event::AcceptInvite,
            )
        });
        let card = ui::card(palette)
            .w_full()
            .max_w(px(352.))
            .gap(px(space::S3))
            .children(self.invitation(window, cx))
            .children(accept)
            .children(self.dismiss_invite())
            .children(self.error_line());
        div()
            .id("join")
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .overflow_y_scroll()
            .p(px(size::GUTTER))
            .child(card.my_auto())
            .into_any_element()
    }
}

/// One member or invite, under a line.
fn row(line: u32) -> gpui::Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(space::S3))
        .py(px(space::S2))
        .border_t_1()
        .border_color(rgb(line))
}
