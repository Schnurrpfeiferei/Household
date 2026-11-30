//! The window: a GPUI entity holding the latest view model.

use std::ops::Range;
use std::sync::Arc;

use app_core::{
    App as Core, ConnectionState, DeliveryStatus, Event, MessageRow, Observer, Uuid, ViewModel,
};
use chrono::{Local, TimeZone};
use futures::StreamExt;
use futures::channel::mpsc::{UnboundedSender, unbounded};
use gpui::{
    AnyElement, App, ClickEvent, Context, Entity, FocusHandle, Focusable, FollowMode, FontWeight,
    ListAlignment, ListState, SharedString, Stateful, Subscription, Window, div, list, prelude::*,
    px, rgb,
};

use crate::text_input::{InputEvent, TextInput};

const BACKGROUND: u32 = 0x1d2026;
const SIDEBAR: u32 = 0x16181d;
const TEXT: u32 = 0xe4e6eb;
const MUTED: u32 = 0x8a8f98;
const ACCENT: u32 = 0x2f6fde;
const DANGER: u32 = 0xe5646b;

/// Hands snapshots from the core's thread to the UI thread.
struct Bridge(UnboundedSender<ViewModel>);

impl Observer for Bridge {
    fn changed(&self, vm: ViewModel) {
        // Fails once the window is gone.
        let _ = self.0.unbounded_send(vm);
    }
}

pub struct HouseholdView {
    core: Arc<Core>,
    vm: ViewModel,
    username: Entity<TextInput>,
    composer: Entity<TextInput>,
    messages: ListState,
    /// What the list was last told about, to re-measure only what changed.
    rows: Arc<Vec<MessageRow>>,
    /// Nothing has focus until the first snapshot says which screen shows.
    focused_screen: Option<bool>,
    focus_handle: FocusHandle,
    _subscriptions: [Subscription; 2],
}

/// The range of `old` that must be replaced, and by how many items, to turn it
/// into `new`. Items that compare equal keep their measured height.
fn splice<T: PartialEq>(old: &[T], new: &[T]) -> Option<(Range<usize>, usize)> {
    let prefix = old.iter().zip(new).take_while(|(a, b)| a == b).count();
    if prefix == old.len() && prefix == new.len() {
        return None;
    }
    let suffix = old[prefix..]
        .iter()
        .rev()
        .zip(new[prefix..].iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    Some((prefix..old.len() - suffix, new.len() - suffix - prefix))
}

impl HouseholdView {
    pub fn new(core: Arc<Core>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let username = cx.new(|cx| TextInput::new("User name", cx));
        let composer = cx.new(|cx| TextInput::new("Message", cx));
        let subscriptions = [
            cx.subscribe(&username, |this, _, event, cx| {
                if matches!(event, InputEvent::Submitted) {
                    this.sign_in(cx);
                }
            }),
            cx.subscribe(&composer, |this, _, event, cx| match event {
                InputEvent::Changed(text) => {
                    this.core.dispatch(Event::SetDraft { text: text.clone() });
                }
                InputEvent::Submitted => this.send(cx),
            }),
        ];

        let messages = ListState::new(0, ListAlignment::Bottom, px(200.));
        messages.set_follow_mode(FollowMode::Tail);

        let (sender, mut snapshots) = unbounded();
        core.subscribe(Arc::new(Bridge(sender)));
        cx.spawn_in(window, async move |this, cx| {
            while let Some(mut vm) = snapshots.next().await {
                // Only the newest of a burst needs drawing.
                while let Ok(newer) = snapshots.try_recv() {
                    vm = newer;
                }
                let applied = this.update_in(cx, |this, window, cx| this.apply(vm, window, cx));
                if applied.is_err() {
                    break;
                }
            }
        })
        .detach();

        Self {
            core,
            vm: ViewModel::default(),
            username,
            composer,
            messages,
            rows: Arc::default(),
            focused_screen: None,
            focus_handle: cx.focus_handle(),
            _subscriptions: subscriptions,
        }
    }

    fn signed_in(&self) -> bool {
        !matches!(
            self.vm.connection,
            ConnectionState::LoggedOut | ConnectionState::SigningIn
        )
    }

    fn apply(&mut self, vm: ViewModel, window: &mut Window, cx: &mut Context<Self>) {
        let channel_changed = vm.selected_channel != self.vm.selected_channel;
        if vm.draft_revision != self.vm.draft_revision {
            self.composer
                .update(cx, |input, cx| input.set_text(&vm.draft, window, cx));
        }
        if channel_changed {
            let name = vm
                .channels
                .iter()
                .find(|c| c.selected)
                .map_or("Message".to_owned(), |c| format!("Message #{}", c.name));
            self.composer
                .update(cx, |input, _| input.set_placeholder(name));
        }
        if self.username.read(cx).text().is_empty() && !vm.last_username.is_empty() {
            let name = vm.last_username.clone();
            self.username
                .update(cx, |input, cx| input.set_text(&name, window, cx));
        }

        if channel_changed {
            self.messages.reset(vm.messages.len());
            self.messages.set_follow_mode(FollowMode::Tail);
        } else if let Some((old, count)) = splice(&self.rows, &vm.messages) {
            self.messages.splice(old, count);
        }
        self.rows = Arc::new(vm.messages.clone());
        self.vm = vm;

        let signed_in = self.signed_in();
        if self.focused_screen != Some(signed_in) {
            self.focused_screen = Some(signed_in);
            let input = if signed_in {
                &self.composer
            } else {
                &self.username
            };
            let handle = input.focus_handle(cx);
            window.focus(&handle, cx);
        }
        cx.notify();
    }

    fn sign_in(&mut self, cx: &mut Context<Self>) {
        let username = self.username.read(cx).text().to_owned();
        self.core.dispatch(Event::Login { username });
    }

    fn send(&mut self, cx: &mut Context<Self>) {
        if let Some(channel) = self.vm.selected_channel {
            let text = self.composer.read(cx).text().to_owned();
            // The core clears the draft, which clears the composer.
            self.core.dispatch(Event::SendMessage { channel, text });
        }
    }

    /// A button that sends one event.
    fn event_button(
        &self,
        id: impl Into<gpui::ElementId>,
        label: impl Into<SharedString>,
        event: Event,
    ) -> Stateful<gpui::Div> {
        let core = self.core.clone();
        button(id, label).on_click(move |_, _, _| core.dispatch(event.clone()))
    }

    fn status(&self) -> (SharedString, u32) {
        match self.vm.connection {
            ConnectionState::LoggedOut => ("Signed out".into(), MUTED),
            ConnectionState::SigningIn => ("Signing in…".into(), MUTED),
            ConnectionState::Connecting => ("Connecting…".into(), MUTED),
            ConnectionState::Online => ("Online".into(), 0x4cc38a),
            ConnectionState::Reconnecting { attempt } => (
                format!("Reconnecting (attempt {attempt})…").into(),
                0xe2a336,
            ),
            ConnectionState::Offline => ("Offline".into(), MUTED),
            ConnectionState::UpdateRequired => ("Update required".into(), DANGER),
        }
    }

    fn login_screen(&self, cx: &mut Context<Self>) -> AnyElement {
        let busy = self.vm.connection == ConnectionState::SigningIn;
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .w(px(320.))
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .text_xl()
                            .font_weight(FontWeight::BOLD)
                            .child("Household"),
                    )
                    .child(self.username.clone())
                    .child(
                        button("sign-in", if busy { "Signing in…" } else { "Sign in" })
                            .bg(rgb(ACCENT))
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.sign_in(cx))),
                    )
                    .children(self.error_line()),
            )
            .into_any_element()
    }

    fn error_line(&self) -> Option<impl IntoElement + use<>> {
        let error = self.vm.error.clone()?;
        Some(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap_2()
                .text_sm()
                .text_color(rgb(DANGER))
                .child(div().flex_1().child(error))
                .child(self.event_button("dismiss", "Dismiss", Event::DismissError)),
        )
    }

    fn sidebar(&self) -> impl IntoElement + use<> {
        let me = self.vm.me.as_ref().map_or("", |u| u.name.as_str());
        let (status, color) = self.status();
        let channels = self.vm.channels.iter().map(|channel| {
            let id = channel.id;
            let core = self.core.clone();
            div()
                .id(("channel", id.0))
                .flex()
                .justify_between()
                .px_2()
                .py_1()
                .rounded_md()
                .cursor_pointer()
                .when(channel.selected, |row| row.bg(rgb(0x2a2e37)))
                .when(channel.unread > 0, |row| row.font_weight(FontWeight::BOLD))
                .hover(|row| row.bg(rgb(0x24272f)))
                .child(format!("# {}", channel.name))
                .when(channel.unread > 0, |row| {
                    row.child(
                        div()
                            .px_2()
                            .rounded_full()
                            .bg(rgb(ACCENT))
                            .text_sm()
                            .child(channel.unread.to_string()),
                    )
                })
                .on_click(move |_, _, _| core.dispatch(Event::SelectChannel { channel: id }))
        });
        div()
            .w(px(200.))
            .h_full()
            .flex()
            .flex_col()
            .gap_1()
            .p_3()
            .bg(rgb(SIDEBAR))
            .children(channels)
            .child(div().flex_1())
            .child(div().font_weight(FontWeight::BOLD).child(me.to_owned()))
            .child(div().text_sm().text_color(rgb(color)).child(status))
            .child(self.event_button("sign-out", "Sign out", Event::Logout))
    }

    fn timeline(&self) -> impl IntoElement + use<> {
        let rows = self.rows.clone();
        let core = self.core.clone();
        list(self.messages.clone(), move |index, _, _| {
            rows.get(index)
                .map_or_else(|| div().into_any_element(), |row| message(row, &core))
        })
        .size_full()
    }

    fn conversation(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let title = self
            .vm
            .channels
            .iter()
            .find(|c| c.selected)
            .map_or_else(String::new, |c| format!("# {}", c.name));
        let newest = Event::SetWindow {
            skip_newest: 0,
            limit: 50,
        };
        div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .gap_2()
            .p_3()
            .child(
                div()
                    .flex()
                    .justify_between()
                    .items_center()
                    .child(div().font_weight(FontWeight::BOLD).child(title))
                    .when(self.vm.loading, |header| {
                        header.child(div().text_sm().text_color(rgb(MUTED)).child("Loading…"))
                    })
                    .when(self.vm.has_older, |header| {
                        header.child(self.event_button("older", "Load older", Event::LoadOlder))
                    }),
            )
            .child(div().flex_1().min_h_0().child(self.timeline()))
            .when(self.vm.has_newer, |column| {
                column.child(self.event_button("newest", "Jump to newest", newest))
            })
            .children(self.error_line())
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(div().flex_1().min_w_0().child(self.composer.clone()))
                    .child(
                        button("send", "Send")
                            .bg(rgb(ACCENT))
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.send(cx))),
                    ),
            )
    }
}

fn button(id: impl Into<gpui::ElementId>, label: impl Into<SharedString>) -> Stateful<gpui::Div> {
    div()
        .id(id.into())
        .flex()
        .justify_center()
        .items_center()
        .px_3()
        .py_1()
        .rounded_md()
        .bg(rgb(0x2a2e37))
        .cursor_pointer()
        .hover(|button| button.opacity(0.85))
        .child(label.into())
}

fn clock_time(sent_at_ms: u64) -> String {
    i64::try_from(sent_at_ms)
        .ok()
        .and_then(|ms| Local.timestamp_millis_opt(ms).single())
        .map_or_else(String::new, |time| time.format("%H:%M").to_string())
}

fn message(row: &MessageRow, core: &Arc<Core>) -> AnyElement {
    let note = match row.status {
        DeliveryStatus::Sent => None,
        DeliveryStatus::Sending => Some(("Sending…", MUTED)),
        DeliveryStatus::Failed => Some(("Not sent", DANGER)),
    };
    // A failed message always has its nonce as the key.
    let failed = (row.status == DeliveryStatus::Failed)
        .then(|| row.key.parse::<Uuid>().ok())
        .flatten();
    let action = |label: &'static str, event: Event| {
        let core = core.clone();
        button(SharedString::from(format!("{label}-{}", row.key)), label)
            .text_sm()
            .on_click(move |_, _, _| core.dispatch(event.clone()))
    };
    div()
        .w_full()
        .flex()
        .flex_col()
        .py_1()
        .child(
            div()
                .flex()
                .gap_2()
                .items_baseline()
                .child(
                    div()
                        .font_weight(FontWeight::BOLD)
                        .when(row.mine, |name| name.text_color(rgb(0x6ea8fe)))
                        .child(row.author.clone()),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(MUTED))
                        .child(clock_time(row.sent_at_ms)),
                ),
        )
        .child(
            div()
                .w_full()
                .when(row.status == DeliveryStatus::Sending, |text| {
                    text.text_color(rgb(MUTED))
                })
                .child(row.text.clone()),
        )
        .when_some(note, |column, (note, color)| {
            column.child(
                div()
                    .flex()
                    .gap_2()
                    .items_center()
                    .text_sm()
                    .text_color(rgb(color))
                    .child(note)
                    .when_some(failed, |line, nonce| {
                        line.child(action("Retry", Event::RetryMessage { nonce }))
                            .child(action("Discard", Event::DiscardMessage { nonce }))
                    }),
            )
        })
        .into_any_element()
}

impl Focusable for HouseholdView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for HouseholdView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = if self.signed_in() {
            div()
                .size_full()
                .flex()
                .child(self.sidebar())
                .child(self.conversation(cx))
                .into_any_element()
        } else {
            self.login_screen(cx)
        };
        div()
            .track_focus(&self.focus_handle)
            .size_full()
            .bg(rgb(BACKGROUND))
            .text_color(rgb(TEXT))
            .child(content)
    }
}

#[cfg(test)]
mod tests {
    use super::splice;

    fn check(old: &[u8], new: &[u8], expected: Option<(std::ops::Range<usize>, usize)>) {
        assert_eq!(splice(old, new), expected, "{old:?} -> {new:?}");
    }

    #[test]
    fn replaces_only_what_changed() {
        check(&[], &[], None);
        check(&[1, 2], &[1, 2], None);
        check(&[1, 2], &[1, 2, 3], Some((2..2, 1)));
        check(&[2, 3], &[1, 2, 3], Some((0..0, 1)));
        check(&[1, 2, 3], &[1, 9, 3], Some((1..2, 1)));
        check(&[1, 2, 3], &[], Some((0..3, 0)));
        check(&[1, 1], &[1, 1, 1], Some((2..2, 1)));
    }
}
