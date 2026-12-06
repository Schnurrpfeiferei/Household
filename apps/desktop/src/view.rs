//! The window: a GPUI entity holding the latest view model, and the shell
//! around the screens.

use std::sync::Arc;

use app_core::{
    App as Core, Appearance, ConnectionState, Destination, Event, HomeSection, JoinStep, Language,
    MascotMove, Observer, OnboardingStep, RegionSetting, Texts, ViewModel,
};
use futures::StreamExt;
use futures::channel::mpsc::{UnboundedSender, unbounded};
use gpui::{
    AnyElement, App, ClickEvent, Context, Div, ElementId, Entity, FocusHandle, Focusable, Role,
    ScrollHandle, SharedString, Stateful, Subscription, Toggled, Window, actions, div, point,
    prelude::*, px, rgb, rgba,
};

use crate::calendar::EntryForms;
use crate::contacts::ContactForms;
use crate::households::Forms;
use crate::inventory::ItemForms;
use crate::mascot::Playing;
use crate::notes::NoteForms;
use crate::profile::{Fields, Picture};
use crate::tasks::TaskForms;
use crate::text_input::{InputEvent, TextInput};
use crate::theme::Theme;
use crate::theme::tokens::{self, radius, size, space};
use crate::ui::{self, Kind, text};

actions!(
    shell,
    [FocusNext, FocusPrevious, ScrollUp, ScrollDown, CloseModal]
);

/// The shell's keys. Tab moves between controls, Enter and Space press them.
pub fn key_bindings() -> Vec<gpui::KeyBinding> {
    vec![
        gpui::KeyBinding::new("tab", FocusNext, None),
        gpui::KeyBinding::new("shift-tab", FocusPrevious, None),
        gpui::KeyBinding::new("pageup", ScrollUp, None),
        gpui::KeyBinding::new("pagedown", ScrollDown, None),
        gpui::KeyBinding::new("escape", CloseModal, None),
    ]
}

/// The four areas, with their icon and the catalog key of their name. The
/// key also identifies their controls, whatever the language.
const AREAS: [(Destination, &str, &str); 4] = [
    (Destination::Today, "today", "area-today"),
    (Destination::Kitchen, "kitchen", "area-kitchen"),
    (Destination::Money, "money", "area-money"),
    (Destination::Home, "home", "area-home"),
];

/// The catalog key of a screen's title.
fn title(destination: Destination) -> &'static str {
    match destination {
        Destination::Today => "area-today",
        Destination::Kitchen => "area-kitchen",
        Destination::Money => "area-money",
        Destination::Home => "area-home",
        Destination::Settings => "screen-settings",
        Destination::Profile => "screen-profile",
        Destination::Appearance => "screen-appearance",
        Destination::Household => "screen-household",
        // The admin page is drawn only on the web; nothing here navigates to
        // it.
        Destination::Admin => "screen-admin",
        Destination::About => "screen-about",
    }
}

/// What the settings menu says about a category: its note.
fn settings_note(destination: Destination) -> Option<&'static str> {
    match destination {
        Destination::Profile => Some("settings-profile-note"),
        Destination::Appearance => Some("settings-appearance-note"),
        Destination::Household => Some("settings-households-note"),
        Destination::Admin => Some("settings-server-note"),
        Destination::About => Some("settings-about-note"),
        _ => None,
    }
}

/// Hands snapshots from the core's thread to the UI thread.
struct Bridge(UnboundedSender<ViewModel>);

impl Observer for Bridge {
    fn changed(&self, vm: ViewModel) {
        // Fails once the window is gone.
        let _ = self.0.unbounded_send(vm);
    }
}

/// A dialog over the screen: a form, or a question before something goes.
#[derive(Clone, PartialEq, Eq)]
pub(crate) enum Modal {
    Task,
    Contact,
    Item,
    Note,
    Entry,
    Routine,
    DeleteRoutine { id: String, title: String },
}

pub struct HouseholdView {
    pub(crate) core: Arc<Core>,
    pub(crate) vm: ViewModel,
    pub(crate) theme: Theme,
    /// In the view model's language.
    pub(crate) texts: Texts,
    email: Entity<TextInput>,
    password: Entity<TextInput>,
    /// The sign-in form creates an account instead.
    registering: bool,
    current_password: Entity<TextInput>,
    new_password: Entity<TextInput>,
    was_changing_password: bool,
    show_licences: bool,
    pub(crate) scroll: ScrollHandle,
    /// Nothing has focus until the first snapshot says which screen shows.
    focused_screen: Option<Screen>,
    focus_handle: FocusHandle,
    pub(crate) fields: Fields,
    pub(crate) picture: Picture,
    /// The language or region list that is open.
    pub(crate) open_setting: Option<RegionSetting>,
    /// The chosen picture could not be read from disk.
    pub(crate) file_unreadable: bool,
    /// The mascot's move on the wizard's first or last screen.
    pub(crate) mascot: Option<Playing>,
    pub(crate) forms: Forms,
    pub(crate) task_forms: TaskForms,
    pub(crate) contact_forms: ContactForms,
    pub(crate) item_forms: ItemForms,
    pub(crate) note_forms: NoteForms,
    _note_subscriptions: Vec<Subscription>,
    pub(crate) entry_forms: EntryForms,
    /// The dialog that is open, if any.
    pub(crate) modal: Option<Modal>,
    /// The search above the page island is open.
    pub(crate) search_open: bool,
    /// The recurring task whose check is being shown.
    pub(crate) checking: Option<String>,
    /// The format locale of `texts`.
    format_locale: String,
    _subscriptions: [Subscription; 3],
    _field_subscriptions: Vec<Subscription>,
    _form_subscriptions: [Subscription; 2],
    _task_subscriptions: Vec<Subscription>,
    _contact_subscriptions: Vec<Subscription>,
    _item_subscriptions: Vec<Subscription>,
}

/// What fills the window.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    SignIn,
    /// The sign-in form with the household invite that led here.
    Invited,
    /// A household invite on its own.
    Join,
    Loading,
    Wizard(OnboardingStep),
    Shell,
}

impl HouseholdView {
    pub fn new(core: Arc<Core>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let theme = Theme::new(Appearance::default(), window.appearance());
        cx.set_global(theme);
        let texts = Texts::new(Language::default());
        let email = cx.new(|cx| TextInput::new(texts.get("login-email"), cx));
        let password = cx.new(|cx| TextInput::new(texts.get("login-password"), cx).secret());
        let current_password =
            cx.new(|cx| TextInput::new(texts.get("settings-current-password"), cx).secret());
        let new_password =
            cx.new(|cx| TextInput::new(texts.get("settings-new-password"), cx).secret());
        let subscriptions = [
            cx.subscribe(&email, |this, _, event, cx| match event {
                InputEvent::Submitted => this.sign_in(cx),
                InputEvent::Changed => {}
            }),
            cx.subscribe(&password, |this, _, event, cx| match event {
                InputEvent::Submitted => this.sign_in(cx),
                InputEvent::Changed => {}
            }),
            cx.observe_window_appearance(window, |this, window, cx| {
                this.apply_theme(window, cx);
            }),
        ];

        let mut field = |key: &str| {
            let name = texts.get(key);
            cx.new(|cx| TextInput::new(name, cx))
        };
        let fields = Fields {
            handle: field("profile-handle"),
            first_name: field("profile-first-name"),
            middle_name: field("profile-middle-name"),
            surname: field("profile-surname"),
            birthday: field("profile-birthday"),
        };
        let task_forms = TaskForms::new(
            field("tasks-field-title"),
            field("tasks-field-note"),
            field("tasks-field-due"),
            [
                field("tasks-field-title"),
                field("tasks-field-note"),
                field("routine-field-every"),
            ],
        );
        let contact_forms = ContactForms::new(
            [
                field("contacts-field-name"),
                field("contacts-field-role"),
                field("contacts-field-phone"),
                field("contacts-field-email"),
                field("contacts-field-note"),
            ],
            field("contacts-search"),
        );
        let item_forms = ItemForms::new(
            [
                field("inventory-field-name"),
                field("inventory-field-place"),
                field("inventory-field-quantity"),
                field("inventory-field-note"),
            ],
            field("inventory-search"),
        );
        let note_forms = NoteForms::new([
            field("notes-field-title"),
            field("notes-field-text"),
            field("notes-search"),
            field("notes-field-title"),
            field("notes-field-text"),
        ]);
        let entry_forms =
            EntryForms::new(field("calendar-field-title"), field("calendar-field-day"));
        let household_name = field("household-name");
        let pasted_link = field("household-link-label");
        for search in [
            &contact_forms.search,
            &item_forms.search,
            &note_forms.search,
        ] {
            search.update(cx, |input, _| input.bare());
        }
        let mut contact_subscriptions: Vec<Subscription> = contact_forms
            .fields()
            .into_iter()
            .map(|input| {
                cx.subscribe(input, |this: &mut Self, _, event, cx| match event {
                    InputEvent::Submitted => this.save_contact(cx),
                    InputEvent::Changed => {}
                })
            })
            .collect();
        // Every edit of the search text notifies its observers.
        contact_subscriptions.push(cx.observe(&contact_forms.search, |this: &mut Self, _, cx| {
            this.search_changed(cx);
        }));
        let mut item_subscriptions: Vec<Subscription> = item_forms
            .fields()
            .into_iter()
            .map(|input| {
                cx.subscribe(input, |this: &mut Self, _, event, cx| match event {
                    InputEvent::Submitted => this.save_item(cx),
                    InputEvent::Changed => {}
                })
            })
            .collect();
        item_subscriptions.push(cx.observe(&item_forms.search, |this: &mut Self, _, cx| {
            this.item_search_changed(cx);
        }));
        let note_subscriptions = note_forms
            .fields()
            .map(|input| {
                cx.subscribe_in(
                    input,
                    window,
                    |this: &mut Self, input, event, window, cx| {
                        let is = |other: &Entity<TextInput>| input == other;
                        match event {
                            InputEvent::Submitted if is(&this.note_forms.search) => {}
                            InputEvent::Submitted
                                if is(&this.note_forms.edit_title)
                                    || is(&this.note_forms.edit_text) =>
                            {
                                this.save_note(window, cx);
                            }
                            InputEvent::Submitted => this.add_note(window, cx),
                            InputEvent::Changed if is(&this.note_forms.search) => {
                                this.search_notes(cx)
                            }
                            InputEvent::Changed => {}
                        }
                    },
                )
            })
            .into();
        let mut task_subscriptions: Vec<Subscription> =
            task_forms
                .fields()
                .map(|input| {
                    cx.subscribe_in(input, window, |this: &mut Self, _, event, window, cx| {
                        match event {
                            InputEvent::Submitted => this.add_task(window, cx),
                            InputEvent::Changed => {}
                        }
                    })
                })
                .into();
        task_subscriptions.extend(task_forms.routine_fields().map(|input| {
            cx.subscribe_in(
                input,
                window,
                |this: &mut Self, _, event, window, cx| match event {
                    InputEvent::Submitted => this.submit_routine(window, cx),
                    InputEvent::Changed => {}
                },
            )
        }));
        for input in entry_forms.fields() {
            task_subscriptions.push(cx.subscribe_in(
                input,
                window,
                |this: &mut Self, _, event, window, cx| match event {
                    InputEvent::Submitted => this.save_entry(window, cx),
                    InputEvent::Changed => {}
                },
            ));
        }
        let field_subscriptions = fields
            .all()
            .map(|field| {
                cx.subscribe(field, |this: &mut Self, _, event, cx| match event {
                    InputEvent::Submitted => this.submit_details(cx),
                    InputEvent::Changed => {}
                })
            })
            .into();

        let form_subscriptions = [
            cx.subscribe(
                &household_name,
                |this: &mut Self, _, event, cx| match event {
                    InputEvent::Submitted => this.create_household(cx),
                    InputEvent::Changed => {}
                },
            ),
            cx.subscribe(&pasted_link, |this: &mut Self, _, event, cx| match event {
                InputEvent::Submitted => this.open_pasted_link(cx),
                InputEvent::Changed => {}
            }),
        ];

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
            theme,
            texts,
            email,
            password,
            registering: false,
            current_password,
            new_password,
            was_changing_password: false,
            show_licences: false,
            scroll: ScrollHandle::new(),
            focused_screen: None,
            focus_handle: cx.focus_handle(),
            fields,
            picture: Picture {
                revision: 0,
                image: None,
            },
            open_setting: None,
            file_unreadable: false,
            mascot: None,
            forms: Forms::new(household_name, pasted_link),
            task_forms,
            contact_forms,
            item_forms,
            note_forms,
            _note_subscriptions: note_subscriptions,
            entry_forms,
            modal: None,
            search_open: false,
            checking: None,
            format_locale: String::new(),
            _subscriptions: subscriptions,
            _field_subscriptions: field_subscriptions,
            _form_subscriptions: form_subscriptions,
            _task_subscriptions: task_subscriptions,
            _contact_subscriptions: contact_subscriptions,
            _item_subscriptions: item_subscriptions,
        }
    }

    fn signed_in(&self) -> bool {
        !matches!(
            self.vm.connection,
            ConnectionState::LoggedOut | ConnectionState::SigningIn
        )
    }

    fn apply_theme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.theme = Theme::new(self.vm.appearance, window.appearance());
        cx.set_global(self.theme);
        cx.refresh_windows();
    }

    /// A text in the current language.
    pub(crate) fn t(&self, key: &str) -> SharedString {
        self.texts.get(key).into()
    }

    fn apply_language(&mut self, language: Language, cx: &mut Context<Self>) {
        self.texts = Texts::with_formats(language, &self.format_locale);
        let texts = self.texts;
        let keys = [
            "profile-handle",
            "profile-first-name",
            "profile-middle-name",
            "profile-surname",
            "profile-birthday",
        ];
        for (field, key) in self.fields.all().into_iter().zip(keys) {
            field.update(cx, |input, cx| input.set_placeholder(texts.get(key), cx));
        }
        for (field, key) in [
            (&self.forms.name, "household-name"),
            (&self.forms.link, "household-link-label"),
            (&self.task_forms.title, "tasks-field-title"),
            (&self.task_forms.note, "tasks-field-note"),
            (&self.task_forms.due, "tasks-field-due"),
            (&self.contact_forms.name, "contacts-field-name"),
            (&self.contact_forms.role, "contacts-field-role"),
            (&self.contact_forms.phone, "contacts-field-phone"),
            (&self.contact_forms.email, "contacts-field-email"),
            (&self.contact_forms.note, "contacts-field-note"),
            (&self.contact_forms.search, "contacts-search"),
            (&self.item_forms.name, "inventory-field-name"),
            (&self.item_forms.place, "inventory-field-place"),
            (&self.item_forms.quantity, "inventory-field-quantity"),
            (&self.item_forms.note, "inventory-field-note"),
            (&self.item_forms.search, "inventory-search"),
            (&self.note_forms.title, "notes-field-title"),
            (&self.note_forms.text, "notes-field-text"),
            (&self.note_forms.search, "notes-search"),
            (&self.note_forms.edit_title, "notes-field-title"),
            (&self.note_forms.edit_text, "notes-field-text"),
            (&self.task_forms.routine_title, "tasks-field-title"),
            (&self.task_forms.routine_note, "tasks-field-note"),
            (&self.task_forms.routine_every, "routine-field-every"),
            (&self.entry_forms.title, "calendar-field-title"),
            (&self.entry_forms.day, "calendar-field-day"),
        ] {
            field.update(cx, |input, cx| input.set_placeholder(texts.get(key), cx));
        }
        self.email.update(cx, |input, cx| {
            input.set_placeholder(texts.get("login-email"), cx);
        });
        self.password.update(cx, |input, cx| {
            input.set_placeholder(texts.get("login-password"), cx);
        });
        self.current_password.update(cx, |input, cx| {
            input.set_placeholder(texts.get("settings-current-password"), cx);
        });
        self.new_password.update(cx, |input, cx| {
            input.set_placeholder(texts.get("settings-new-password"), cx);
        });
    }

    fn apply(&mut self, vm: ViewModel, window: &mut Window, cx: &mut Context<Self>) {
        if vm.language != self.texts.language() || vm.format_locale != self.format_locale {
            self.format_locale.clone_from(&vm.format_locale);
            self.apply_language(vm.language, cx);
        }
        let revision_before = self.vm.profile.as_ref().map_or(0, |p| p.revision);
        let appearance_changed = vm.appearance != self.vm.appearance;
        let moved = vm.destination != self.vm.destination;
        if vm.home_section != self.vm.home_section {
            self.search_open = false;
        }
        if self.email.read(cx).text().is_empty() && !vm.last_email.is_empty() {
            let email = vm.last_email.clone();
            self.email
                .update(cx, |input, cx| input.set_text(&email, window, cx));
        }
        // Passwords are not kept in the fields once they were sent.
        let signed_in_now = !matches!(
            vm.connection,
            ConnectionState::LoggedOut | ConnectionState::SigningIn
        );
        if signed_in_now {
            self.password
                .update(cx, |input, cx| input.set_text("", window, cx));
        }
        if self.was_changing_password && !vm.changing_password && vm.password_info.is_some() {
            for field in [&self.current_password, &self.new_password] {
                field.update(cx, |input, cx| input.set_text("", window, cx));
            }
        }
        self.was_changing_password = vm.changing_password;

        let link_before = self.share_link().map(str::to_owned);
        self.vm = vm;
        if appearance_changed {
            self.apply_theme(window, cx);
        }

        self.apply_profile(revision_before, window, cx);
        self.apply_spaces(link_before, window, cx);
        self.contacts_applied(window, cx);
        self.items_applied(window, cx);

        let signed_in = self.signed_in();
        let screen = self.current_screen();
        if self.focused_screen != Some(screen) {
            self.focused_screen = Some(screen);
            self.scroll.set_offset(point(px(0.), px(0.)));
            self.open_setting = None;
            self.file_unreadable = false;
            let mascot = match screen {
                Screen::Invited | Screen::Join | Screen::Wizard(OnboardingStep::Welcome) => {
                    Some(MascotMove::Hello)
                }
                Screen::Wizard(OnboardingStep::Done) => Some(MascotMove::Done),
                _ => None,
            };
            self.mascot = mascot.map(Playing::new);
            let handle = match screen {
                Screen::SignIn => self.email.focus_handle(cx),
                Screen::Wizard(OnboardingStep::Handle) => self.fields.handle.focus_handle(cx),
                Screen::Wizard(OnboardingStep::Name) => self.fields.first_name.focus_handle(cx),
                Screen::Wizard(OnboardingStep::Birthday) => self.fields.birthday.focus_handle(cx),
                _ => self.focus_handle.clone(),
            };
            window.focus(&handle, cx);
        } else if moved && signed_in {
            self.search_open = false;
            self.scroll.set_offset(point(px(0.), px(0.)));
            self.show_licences = false;
            self.open_setting = None;
            // The focused control may belong to the screen just left, which
            // is known once the new screen has been drawn: two frames on.
            cx.on_next_frame(window, |_, window, cx| {
                cx.on_next_frame(window, |this, window, cx| {
                    if !this.focus_handle.contains_focused(window, cx) {
                        window.focus(&this.focus_handle, cx);
                    }
                });
                cx.notify();
            });
        }
        cx.notify();
    }

    fn current_screen(&self) -> Screen {
        if let Some(join) = &self.vm.join {
            if join.step == JoinStep::SignIn {
                Screen::Invited
            } else {
                Screen::Join
            }
        } else if !self.signed_in() {
            Screen::SignIn
        } else if self.vm.awaiting_profile {
            Screen::Loading
        } else if let Some(onboarding) = self.vm.onboarding {
            Screen::Wizard(onboarding.step)
        } else {
            Screen::Shell
        }
    }

    fn sign_in(&mut self, cx: &mut Context<Self>) {
        let email = self.email.read(cx).text().to_owned();
        let password = self.password.read(cx).text().to_owned();
        self.core.dispatch(if self.registering {
            Event::Register { email, password }
        } else {
            Event::Login { email, password }
        });
    }

    fn change_password(&mut self, cx: &mut Context<Self>) {
        self.core.dispatch(Event::ChangePassword {
            current_password: self.current_password.read(cx).text().to_owned(),
            new_password: self.new_password.read(cx).text().to_owned(),
        });
    }

    /// A button that sends one event.
    pub(crate) fn event_button(
        &self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        kind: Kind,
        event: Event,
    ) -> Stateful<gpui::Div> {
        let core = self.core.clone();
        ui::button(self.theme.palette, id, label, kind)
            .on_click(move |_, _, _| core.dispatch(event.clone()))
    }

    fn login_screen(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let palette = self.theme.palette;
        let busy = self.vm.connection == ConnectionState::SigningIn;
        let label = self.t(match (busy, self.registering) {
            (true, true) => "login-creating",
            (true, false) => "login-signing-in",
            (false, true) => "login-register",
            (false, false) => "login-sign-in",
        });
        let switch = self.t(if self.registering {
            "login-to-sign-in"
        } else {
            "login-to-register"
        });
        // The invite, if one led here, above the form.
        let invitation = self.invitation(window, cx);
        let dismiss = self.dismiss_invite();
        div()
            .id("sign-in-screen")
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .overflow_y_scroll()
            .p(px(size::GUTTER))
            .child(
                ui::card(palette)
                    .my_auto()
                    .w_full()
                    .max_w(px(352.))
                    .child(text(tokens::TITLE).child(self.t("app-name")))
                    .children(invitation)
                    .children(dismiss)
                    .child(ui::field(
                        palette,
                        self.t("login-email"),
                        self.email.clone(),
                        None,
                    ))
                    .child(ui::field(
                        palette,
                        self.t("login-password"),
                        self.password.clone(),
                        None,
                    ))
                    .when(self.registering, |card| {
                        card.child(ui::meta(
                            palette,
                            format!(
                                "{} {}",
                                self.texts.get("login-password-hint"),
                                self.texts.get("login-first-account")
                            ),
                        ))
                    })
                    .child(
                        ui::button(palette, "sign-in", label, Kind::Solid)
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.sign_in(cx))),
                    )
                    .child(
                        ui::button(palette, "switch-mode", switch, Kind::Quiet).on_click(
                            cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.registering = !this.registering;
                                cx.notify();
                            }),
                        ),
                    )
                    .children(self.error_line()),
            )
            .into_any_element()
    }

    pub(crate) fn error_line(&self) -> Option<impl IntoElement + use<>> {
        let palette = self.theme.palette;
        let error = self.vm.error.clone()?;
        Some(
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(px(space::S2))
                .text_color(rgb(palette.danger))
                .child(ui::icon("warn", palette.danger))
                .child(text(tokens::LABEL).flex_1().child(error))
                .child(self.event_button(
                    "dismiss",
                    self.t("action-dismiss"),
                    Kind::Quiet,
                    Event::DismissError,
                )),
        )
    }

    /// One entry of the sidebar or the tab bar.
    fn destination_button(
        &self,
        to: Destination,
        icon: &'static str,
        key: &'static str,
        tab: bool,
    ) -> Stateful<gpui::Div> {
        let palette = self.theme.palette;
        let current = self.vm.destination == to;
        let core = self.core.clone();
        let name = self.t(key);
        let entry = ui::pressable(palette, key, name.clone())
            .role(Role::Tab)
            .aria_toggled(if current {
                Toggled::True
            } else {
                Toggled::False
            })
            .flex()
            .flex_none()
            .items_center()
            .min_h(px(size::CONTROL))
            .rounded(px(radius::PILL))
            .text_color(rgb(if current {
                palette.ink
            } else {
                palette.ink_soft
            }))
            .on_click(move |_, _, _| core.dispatch(Event::Navigate { to }));
        if tab {
            let (back, front) = if current {
                (Some(palette.inverse), palette.on_inverse)
            } else {
                (None, palette.ink_soft)
            };
            entry
                .flex_col()
                .flex_1()
                .justify_center()
                .gap(px(space::S1))
                .child(
                    div()
                        .px(px(space::S4))
                        .py(px(space::S1))
                        .rounded(px(radius::PILL))
                        .when_some(back, |this, back| this.bg(rgb(back)))
                        .child(ui::icon(icon, front)),
                )
                .child(text(tokens::META).child(name))
        } else {
            let color = if current {
                palette.ink
            } else {
                palette.ink_soft
            };
            entry
                .gap(px(space::S3))
                .px(px(space::S3))
                .when(current, |this| {
                    this.bg(rgb(palette.surface)).shadow(ui::lifted(palette))
                })
                .child(ui::icon(icon, color))
                .child(text(tokens::LABEL).child(name))
        }
    }

    fn sidebar(&self) -> impl IntoElement + use<> {
        let palette = self.theme.palette;
        let areas = AREAS
            .into_iter()
            .map(|(to, icon, name)| self.destination_button(to, icon, name, false));
        div()
            .id("sidebar")
            .w(px(size::SIDEBAR))
            .flex_none()
            .h_full()
            .flex()
            .flex_col()
            .gap(px(space::S1))
            .px(px(space::S3))
            .py(px(space::S4))
            .overflow_y_scroll()
            .bg(rgb(palette.sunken))
            .child(
                text(tokens::ITEM)
                    .px(px(space::S3))
                    .pb(px(space::S4))
                    .child(self.t("app-name")),
            )
            .children(areas)
    }

    /// An island: a rounded shelf of buttons that floats over the screen.
    fn island(&self) -> Div {
        let palette = self.theme.palette;
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(space::S1))
            .p(px(space::S2))
            .rounded(px(radius::PILL))
            .bg(rgb(palette.surface))
            .border_1()
            .border_color(rgb(palette.line))
            .shadow(ui::lifted(palette))
    }

    /// A round button of an island; `filled` marks the page that is open or
    /// the main action.
    fn island_button(
        &self,
        id: impl Into<ElementId>,
        icon: &str,
        label: impl Into<SharedString>,
        filled: bool,
    ) -> Stateful<Div> {
        let palette = self.theme.palette;
        ui::pressable(palette, id, label)
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(size::CONTROL))
            .rounded(px(radius::PILL))
            .when(filled, |this| this.bg(rgb(palette.inverse)))
            .child(ui::icon(
                icon,
                if filled {
                    palette.on_inverse
                } else {
                    palette.ink_soft
                },
            ))
    }

    /// The page of Home that is open, if one is.
    fn open_section(&self) -> Option<HomeSection> {
        (self.vm.destination == Destination::Home)
            .then_some(self.vm.home_section)
            .flatten()
    }

    /// Only a page that has something to search shows the search.
    fn has_search(&self) -> bool {
        matches!(
            self.open_section(),
            Some(
                HomeSection::Contacts
                    | HomeSection::Inventory
                    | HomeSection::Notes
                    | HomeSection::Routines
            )
        )
    }

    /// What the search holds: a text, or the kinds of recurring tasks.
    fn search_panel(&self, phone: bool, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.search_open {
            return None;
        }
        let palette = self.theme.palette;
        // Text search is a pill of its own: the icon and the field, with no
        // label, because the field's placeholder already says what it is.
        let search = match self.open_section()? {
            HomeSection::Contacts => Some(self.contact_forms.search.clone()),
            HomeSection::Inventory => Some(self.item_forms.search.clone()),
            HomeSection::Notes => Some(self.note_forms.search.clone()),
            // The choices are the panel: a pill of their own.
            HomeSection::Routines => {
                return Some(
                    self.island()
                        .max_w_full()
                        .when(phone, |this| this.flex_wrap().rounded(px(radius::LARGE)))
                        .children(self.routine_filter_choices(cx))
                        .into_any_element(),
                );
            }
            _ => None,
        }?;
        Some(
            self.island()
                .w(px(360.))
                .max_w_full()
                .px(px(space::S4))
                .gap(px(space::S2))
                .child(ui::icon("search", palette.ink_soft))
                .child(div().flex_1().child(search))
                .into_any_element(),
        )
    }

    /// The island with the page's search and add. Empty on a page with
    /// neither.
    fn context_island(&self, phone: bool, cx: &mut Context<Self>) -> Option<AnyElement> {
        let search = self.has_search();
        let add = self.open_section().is_some();
        if !search && !add {
            return None;
        }
        let island = self
            .island()
            .when(search, |this| {
                this.child(
                    self.island_button(
                        "dock-search",
                        "search",
                        self.t("nav-search"),
                        self.search_open,
                    )
                    .aria_expanded(self.search_open)
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.search_open = !this.search_open;
                        cx.notify();
                    })),
                )
            })
            .when(add, |this| {
                this.child(
                    self.island_button("dock-add", "plus", self.t("nav-add"), true)
                        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                            this.open_add(window, cx);
                        })),
                )
            });
        Some(
            div()
                .flex()
                .flex_col()
                // Stays where it is when the search opens above it.
                .when(phone, |this| this.items_end())
                .when(!phone, |this| this.items_center())
                .gap(px(space::S2))
                .children(self.search_panel(phone, cx))
                .child(island)
                .into_any_element(),
        )
    }

    /// The islands that float over the bottom of the screen: on a phone the
    /// four areas and the page's actions, otherwise only the actions, because
    /// the sidebar holds the areas.
    fn dock(&self, phone: bool, cx: &mut Context<Self>) -> AnyElement {
        let areas = phone.then(|| {
            self.island()
                .children(AREAS.into_iter().map(|(to, icon, key)| {
                    let core = self.core.clone();
                    self.island_button(key, icon, self.t(key), self.vm.destination == to)
                        .role(Role::Tab)
                        .on_click(move |_, _, _| core.dispatch(Event::Navigate { to }))
                }))
        });
        div()
            .absolute()
            .left_0()
            .right_0()
            .bottom(px(space::S4))
            .px(px(space::S3))
            .flex()
            .items_end()
            .when(phone, |this| this.justify_between())
            .when(!phone, |this| this.justify_center())
            .children(areas)
            .children(self.context_island(phone, cx))
            .into_any_element()
    }

    /// Opens the form that adds to the page that is open.
    fn open_add(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let modal = match self.open_section() {
            Some(HomeSection::Tasks) => {
                self.clear_task_form(window, cx);
                Modal::Task
            }
            Some(HomeSection::Contacts) => {
                self.stop_editing(window, cx);
                Modal::Contact
            }
            Some(HomeSection::Inventory) => {
                self.stop_editing_item(window, cx);
                Modal::Item
            }
            Some(HomeSection::Notes) => {
                self.clear_note_form(window, cx);
                Modal::Note
            }
            Some(HomeSection::Routines) => {
                self.stop_editing_task(window, cx);
                Modal::Routine
            }
            Some(HomeSection::Calendar) => {
                self.stop_editing_entry(window, cx);
                // A new entry starts on the day just looked at.
                let day = self
                    .vm
                    .calendar
                    .as_ref()
                    .and_then(|c| c.selected.as_ref())
                    .map(|selected| selected.day.clone());
                if let Some(day) = day {
                    self.entry_forms
                        .day
                        .update(cx, |input, cx| input.set_text(&day, window, cx));
                }
                Modal::Entry
            }
            None => return,
        };
        self.open_modal(modal, window, cx);
    }

    /// Shows a dialog and puts the keyboard in its first field.
    pub(crate) fn open_modal(&mut self, modal: Modal, window: &mut Window, cx: &mut Context<Self>) {
        let first = match &modal {
            Modal::Task => Some(self.task_forms.title.clone()),
            Modal::Contact => Some(self.contact_forms.name.clone()),
            Modal::Item => Some(self.item_forms.name.clone()),
            Modal::Note => Some(self.note_forms.first_field()),
            Modal::Entry => Some(self.entry_forms.title.clone()),
            Modal::Routine => Some(self.task_forms.routine_title.clone()),
            Modal::DeleteRoutine { .. } => None,
        };
        self.modal = Some(modal);
        self.search_open = false;
        // The field exists once the dialog has been drawn.
        cx.on_next_frame(window, move |_, window, cx| {
            if let Some(field) = first {
                field.focus_handle(cx).focus(window, cx);
            }
        });
        cx.notify();
    }

    /// Closes the dialog and empties its form.
    pub(crate) fn close_modal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.modal.take() {
            Some(Modal::Task) => self.clear_task_form(window, cx),
            Some(Modal::Contact) => self.stop_editing(window, cx),
            Some(Modal::Item) => self.stop_editing_item(window, cx),
            Some(Modal::Note) => self.clear_note_form(window, cx),
            Some(Modal::Entry) => self.stop_editing_entry(window, cx),
            Some(Modal::Routine) => self.stop_editing_task(window, cx),
            Some(Modal::DeleteRoutine { .. }) | None => {}
        }
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    /// The dialog over the screen, if one is open.
    fn modal_layer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let body = match self.modal.clone()? {
            Modal::Task => self.task_form(cx),
            Modal::Contact => self.contact_form(cx),
            Modal::Item => self.item_form(cx),
            Modal::Note => self.note_form(cx),
            Modal::Entry => self.entry_form(cx),
            Modal::Routine => self.routine_form(cx),
            Modal::DeleteRoutine { id, title } => self.delete_routine_dialog(&id, &title, cx),
        };
        Some(
            div()
                .id("modal")
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .p(px(space::S4))
                .bg(rgba(0x0000_007a))
                .occlude()
                .child(
                    div()
                        .id("modal-body")
                        .w_full()
                        .max_w(px(512.))
                        .max_h_full()
                        .overflow_y_scroll()
                        .child(body),
                )
                .into_any_element(),
        )
    }

    fn header(&self, phone: bool, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let palette = self.theme.palette;
        let destination = self.vm.destination;
        let core = self.core.clone();
        let go = move |to| {
            let core = core.clone();
            move |_: &ClickEvent, _: &mut Window, _: &mut App| core.dispatch(Event::Navigate { to })
        };
        let home_core = self.core.clone();
        // A settings category has a way back to the menu.
        let back = self.vm.settings_menu.contains(&destination);
        let section = (destination == Destination::Home)
            .then_some(self.vm.home_section)
            .flatten();
        let heading = match section {
            Some(section) => self.t(crate::tasks::home_section_key(section)),
            None => self.t(title(destination)),
        };
        let area = AREAS.iter().any(|(to, _, _)| *to == destination);
        let style = match (area, phone) {
            (true, false) => tokens::DISPLAY,
            (true, true) => tokens::DISPLAY_PHONE,
            (false, _) => tokens::TITLE,
        };
        div()
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(space::S3))
            .when(back, |row| {
                row.child(
                    ui::icon_button(palette, "back", "back", self.t("action-back-to-settings"))
                        .on_click(go(Destination::Settings)),
                )
            })
            .when(section.is_some(), |row| {
                row.child(
                    ui::icon_button(palette, "back-home", "back", self.t("action-back-to-home"))
                        .on_click(move |_, _, _| {
                            home_core.dispatch(Event::OpenHomeSection { section: None });
                        }),
                )
            })
            .child(
                text(style)
                    .id("heading")
                    .role(Role::Heading)
                    .aria_level(1)
                    .aria_label(heading.clone())
                    .flex_1()
                    .child(heading),
            )
            .children(self.space_switcher(cx))
            .child(
                ui::icon_button(
                    palette,
                    "open-settings",
                    "settings",
                    self.t("screen-settings"),
                )
                .on_click(go(Destination::Settings)),
            )
            .children(self.space_menu(cx))
    }

    /// An empty screen, from the catalog keys of its two lines.
    fn empty(&self, headline: &str, detail: &str) -> AnyElement {
        let palette = self.theme.palette;
        ui::card(palette)
            .border_1()
            .border_color(rgb(palette.line))
            .child(text(tokens::ITEM).child(self.t(headline)))
            .child(ui::note(palette, self.t(detail)))
            .into_any_element()
    }

    /// The menu of the settings categories: one button each, with its note.
    /// A category this app cannot draw is left out.
    fn settings_menu(&self) -> Vec<AnyElement> {
        let palette = self.theme.palette;
        self.vm
            .settings_menu
            .iter()
            .copied()
            .filter(|to| *to != Destination::Admin)
            .map(|to| {
                let note = settings_note(to).map(|key| self.t(key));
                ui::card(palette)
                    .child(self.event_button(
                        format!("settings-{}", title(to)),
                        self.t(title(to)),
                        Kind::Outline,
                        Event::Navigate { to },
                    ))
                    .children(note.map(|note| ui::meta(palette, note)))
                    .into_any_element()
            })
            .collect()
    }

    /// How the app looks on this device.
    fn appearance_page(&self) -> Vec<AnyElement> {
        let palette = self.theme.palette;
        let choices = [
            (Appearance::System, "appearance-system"),
            (Appearance::Light, "appearance-light"),
            (Appearance::Dark, "appearance-dark"),
        ]
        .into_iter()
        .map(|(appearance, key)| {
            let core = self.core.clone();
            ui::segment(palette, key, self.t(key), self.vm.appearance == appearance)
                .on_click(move |_, _, _| core.dispatch(Event::SetAppearance { appearance }))
        });
        vec![
            ui::card(palette)
                .child(text(tokens::LABEL).child(self.t("settings-appearance")))
                .child(div().flex().child(ui::track(palette).children(choices)))
                .child(ui::meta(palette, self.t("settings-saved-on-device")))
                .into_any_element(),
        ]
    }

    /// Change password and sign out, for the bottom of the profile page.
    pub(crate) fn account_cards(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let palette = self.theme.palette;
        let changing = self.vm.changing_password;
        let password = ui::card(palette)
            .child(text(tokens::LABEL).child(self.t("settings-password")))
            .child(ui::field(
                palette,
                self.t("settings-current-password"),
                self.current_password.clone(),
                None,
            ))
            .child(ui::field(
                palette,
                self.t("settings-new-password"),
                self.new_password.clone(),
                None,
            ))
            .child(ui::meta(palette, self.t("login-password-hint")))
            .child(
                ui::button(
                    palette,
                    "change-password",
                    self.t(if changing {
                        "settings-changing-password"
                    } else {
                        "settings-change-password"
                    }),
                    Kind::Solid,
                )
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.change_password(cx))),
            )
            .children(
                self.vm
                    .password_info
                    .clone()
                    .map(|info| ui::meta(palette, info).into_any_element()),
            );
        let sign_out = div().flex().child(self.event_button(
            "sign-out",
            self.t("settings-sign-out"),
            Kind::Quiet,
            Event::Logout,
        ));
        vec![password.into_any_element(), sign_out.into_any_element()]
    }

    /// The font licences.
    fn about_page(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let palette = self.theme.palette;
        let licences = self.t(if self.show_licences {
            "settings-hide-font-licences"
        } else {
            "settings-font-licences"
        });
        let mut screen = vec![
            ui::card(palette)
                .child(div().flex().child(
                    ui::button(palette, "licences", licences, Kind::Outline).on_click(cx.listener(
                        |this, _: &ClickEvent, _, cx| {
                            this.show_licences = !this.show_licences;
                            cx.notify();
                        },
                    )),
                ))
                .into_any_element(),
        ];
        if self.show_licences {
            screen.extend(
                tokens::FONT_LICENCES
                    .iter()
                    .map(|licence| ui::meta(palette, *licence).flex_none().into_any_element()),
            );
        }
        screen
    }

    fn screen(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        match self.vm.destination {
            Destination::Today => self.today_screen(cx),
            Destination::Kitchen => vec![self.empty("kitchen-empty-title", "kitchen-empty-note")],
            Destination::Money => vec![self.empty("money-empty-title", "money-empty-note")],
            Destination::Home => self.home_screen(cx),
            Destination::Settings | Destination::Admin => self.settings_menu(),
            Destination::Profile => self.profile_page(cx),
            Destination::Appearance => self.appearance_page(),
            Destination::About => self.about_page(cx),
            Destination::Household => self.household_page(cx),
        }
    }

    /// Moves the screen by most of its height.
    fn scroll_by(&mut self, pages: f32, cx: &mut Context<Self>) {
        let height = self.scroll.bounds().size.height;
        let limit = self.scroll.max_offset().y;
        let mut offset = self.scroll.offset();
        offset.y = (offset.y - height * (pages * 0.8)).clamp(-limit, px(0.));
        self.scroll.set_offset(offset);
        cx.notify();
    }

    fn content(&self, phone: bool, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let screen = self.screen(cx);

        // One readable column, centred in whatever room there is.
        let column = div()
            .w_full()
            .max_w(px(size::COLUMN))
            .flex()
            .flex_col()
            .gap(px(space::S4))
            .p(px(size::GUTTER))
            // Clears the islands that float over the bottom.
            .pb(px(size::CONTROL + space::S7))
            // Keeps its height, so that the content scrolls.
            .flex_none()
            .child(self.header(phone, cx))
            .children(self.error_line())
            .children(self.space_notice())
            .children(screen);
        div()
            .id("content")
            .flex_1()
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_col()
            .items_center()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .child(column)
    }
}

impl Focusable for HouseholdView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for HouseholdView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = self.theme.palette;
        let phone = window.viewport_size().width < px(size::TABLET_FROM);
        let current = self.current_screen();
        let content = if matches!(current, Screen::SignIn | Screen::Invited) {
            self.login_screen(window, cx)
        } else if current == Screen::Join {
            self.join_screen(window, cx)
        } else if current == Screen::Loading {
            self.awaiting_screen()
        } else if matches!(current, Screen::Wizard(_)) {
            self.wizard(phone, window, cx)
        } else if phone {
            div()
                .size_full()
                .relative()
                .flex()
                .flex_col()
                .child(self.content(true, cx))
                .child(self.dock(true, cx))
                .into_any_element()
        } else {
            div()
                .size_full()
                .flex()
                .child(self.sidebar())
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .relative()
                        .flex()
                        .child(self.content(false, cx))
                        .child(self.dock(false, cx)),
                )
                .into_any_element()
        };
        div()
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(|_, _: &FocusNext, window, cx| window.focus_next(cx)))
            .on_action(cx.listener(|_, _: &FocusPrevious, window, cx| window.focus_prev(cx)))
            .on_action(cx.listener(|this, _: &ScrollUp, _, cx| this.scroll_by(-1., cx)))
            .on_action(cx.listener(|this, _: &ScrollDown, _, cx| this.scroll_by(1., cx)))
            .on_action(cx.listener(|this, _: &CloseModal, window, cx| {
                if this.modal.is_some() {
                    this.close_modal(window, cx);
                } else if this.search_open {
                    this.search_open = false;
                    cx.notify();
                }
            }))
            .size_full()
            .font_family(tokens::BODY.family)
            .text_size(px(tokens::BODY.size))
            .line_height(px(tokens::BODY.line))
            .bg(rgb(palette.paper))
            .text_color(rgb(palette.ink))
            .child(content)
            .children(self.modal_layer(cx))
    }
}
