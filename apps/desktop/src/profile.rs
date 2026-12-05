//! The wizard after the first sign-in and the profile page.

use std::io::Read;
use std::path::Path;
use std::sync::Arc;

use app_core::{Event, OnboardingStep, ProfileView, RegionSetting, SettingView, Value};
use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use gpui::{
    AnyElement, ClickEvent, Context, Div, Entity, Image, ImageFormat, ObjectFit, PathPromptOptions,
    Role, SharedString, Stateful, Window, div, img, prelude::*, px, rgb,
};

use crate::text_input::TextInput;
use crate::theme::tokens::{self, radius, size, space};
use crate::ui::{self, Kind, text};
use crate::view::HouseholdView;

/// A little more than the largest picture, so that the core can refuse a file
/// that is too large without all of it being read.
const MOST_BYTES: u64 = 5 * 1024 * 1024 + 1;

/// The detail fields, which the wizard and the profile page share; only one of
/// them shows at a time.
pub(crate) struct Fields {
    pub handle: Entity<TextInput>,
    pub first_name: Entity<TextInput>,
    pub middle_name: Entity<TextInput>,
    pub surname: Entity<TextInput>,
    pub birthday: Entity<TextInput>,
}

impl Fields {
    pub fn all(&self) -> [&Entity<TextInput>; 5] {
        [
            &self.handle,
            &self.first_name,
            &self.middle_name,
            &self.surname,
            &self.birthday,
        ]
    }
}

/// The decoded picture, kept so that it is decoded once.
pub(crate) struct Picture {
    pub revision: u64,
    pub image: Option<Arc<Image>>,
}

fn image(file: &[u8]) -> Option<Arc<Image>> {
    let format = match app_core::picture_type(file)? {
        "image/jpeg" => ImageFormat::Jpeg,
        "image/png" => ImageFormat::Png,
        _ => ImageFormat::Webp,
    };
    Some(Arc::new(Image::from_bytes(format, file.to_vec())))
}

fn read(path: &Path) -> std::io::Result<Vec<u8>> {
    let mut file = Vec::new();
    std::fs::File::open(path)?
        .take(MOST_BYTES)
        .read_to_end(&mut file)?;
    Ok(file)
}

impl HouseholdView {
    /// Takes the saved details and picture of a new snapshot.
    pub(crate) fn apply_profile(
        &mut self,
        revision_before: u64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let revision = self.vm.profile.as_ref().map_or(0, |p| p.revision);
        if revision != revision_before {
            let profile = self.vm.profile.clone().unwrap_or_default();
            let values = [
                profile.handle,
                profile.first_name,
                profile.middle_name,
                profile.surname,
                profile.birthday,
            ];
            for (field, value) in self.fields.all().into_iter().zip(values) {
                field.update(cx, |input, cx| input.set_text(&value, window, cx));
            }
        }
        let errors = self.vm.profile.as_ref().map(|p| p.errors.clone());
        let errors = errors.unwrap_or_default();
        let invalid = [
            errors.handle,
            errors.first_name,
            errors.middle_name,
            errors.surname,
            errors.birthday,
        ];
        for (field, error) in self.fields.all().into_iter().zip(invalid) {
            field.update(cx, |input, cx| {
                input.invalid = error.is_some();
                cx.notify();
            });
        }
        let picture = self.vm.profile.as_ref().map_or(0, |p| p.picture_revision);
        if picture != self.picture.revision {
            self.picture = Picture {
                revision: picture,
                image: self.core.picture().and_then(|file| image(&file)),
            };
        }
    }

    /// Sends what the fields of the shown screen hold.
    pub(crate) fn submit_details(&mut self, cx: &mut Context<Self>) {
        use OnboardingStep as Step;
        let value = |field: &Entity<TextInput>| Some(field.read(cx).text().to_owned());
        let step = self.vm.onboarding.map(|o| o.step);
        let handle = matches!(step, None | Some(Step::Handle));
        let name = matches!(step, None | Some(Step::Name));
        let birthday = matches!(step, None | Some(Step::Birthday));
        let fields = &self.fields;
        let event = match step {
            Some(Step::Region | Step::Picture | Step::Welcome | Step::Done) => {
                Event::OnboardingNext
            }
            _ => Event::SaveProfile {
                handle: handle.then(|| value(&fields.handle)).flatten(),
                first_name: name.then(|| value(&fields.first_name)).flatten(),
                middle_name: name.then(|| value(&fields.middle_name)).flatten(),
                surname: name.then(|| value(&fields.surname)).flatten(),
                birthday: birthday.then(|| value(&fields.birthday)).flatten(),
            },
        };
        self.core.dispatch(event);
    }

    fn choose_picture(&mut self, cx: &mut Context<Self>) {
        self.file_unreadable = false;
        let chosen = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(self.t("profile-upload")),
        });
        cx.spawn(async move |this, cx| {
            // Cancelled, or the dialog could not open.
            let Ok(Ok(Some(paths))) = chosen.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let file = cx.background_spawn(async move { read(&path) }).await;
            let _ = this.update(cx, |this, cx| match file {
                Ok(file) => this.core.dispatch(Event::UploadPicture {
                    data: BASE64.encode(file),
                }),
                Err(error) => {
                    tracing::warn!(%error, "could not read the picture");
                    this.file_unreadable = true;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn detail(
        &self,
        key: &str,
        optional: bool,
        input: &Entity<TextInput>,
        error: Option<String>,
    ) -> Div {
        let label: SharedString = if optional {
            let label = Value::Text(self.texts.get(key));
            self.texts
                .format("profile-optional", &[("label", label)])
                .into()
        } else {
            self.t(key)
        };
        ui::field(
            self.theme.palette,
            label,
            input.clone(),
            error.map(Into::into),
        )
    }

    fn handle_field(&self, profile: &ProfileView) -> Div {
        let error = profile.errors.handle.clone();
        self.detail("profile-handle", false, &self.fields.handle, error)
            .child(ui::meta(self.theme.palette, self.t("profile-handle-hint")))
    }

    fn name_fields(&self, profile: &ProfileView) -> [Div; 3] {
        let errors = profile.errors.clone();
        [
            self.detail(
                "profile-first-name",
                false,
                &self.fields.first_name,
                errors.first_name,
            ),
            self.detail(
                "profile-middle-name",
                true,
                &self.fields.middle_name,
                errors.middle_name,
            ),
            self.detail(
                "profile-surname",
                true,
                &self.fields.surname,
                errors.surname,
            ),
        ]
    }

    fn birthday_field(&self, profile: &ProfileView) -> Div {
        let error = profile.errors.birthday.clone();
        let example = [("example", Value::Text("1990-04-12".to_owned()))];
        let hint = self.texts.format("profile-birthday-hint", &example);
        self.detail("profile-birthday", true, &self.fields.birthday, error)
            .child(ui::meta(self.theme.palette, hint))
    }

    /// The picture or the initials, and the buttons that change it.
    fn picture_block(&self, profile: &ProfileView, cx: &mut Context<Self>) -> Div {
        let palette = self.theme.palette;
        let name: SharedString = if self.picture.image.is_some() {
            self.t("profile-your-photo")
        } else {
            let initials = Value::Text(profile.initials.clone());
            self.texts
                .format("profile-your-initials", &[("initials", initials)])
                .into()
        };
        let side = px(128.);
        let avatar = div()
            .id("avatar")
            .role(Role::Image)
            .aria_label(name)
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(side)
            .rounded(px(radius::PILL))
            .overflow_hidden()
            .bg(rgb(palette.home_wash))
            .text_color(rgb(palette.home))
            .map(|this| match &self.picture.image {
                Some(image) => this.child(
                    img(image.clone())
                        .size(side)
                        .rounded(px(radius::PILL))
                        .object_fit(ObjectFit::Cover),
                ),
                None => this.child(
                    text(tokens::DISPLAY)
                        .text_size(px(48.))
                        .line_height(px(56.))
                        .child(profile.initials.clone()),
                ),
            });
        let upload = self.t(if profile.has_picture {
            "profile-replace"
        } else {
            "profile-upload"
        });
        let buttons = div()
            .flex()
            .flex_wrap()
            .justify_center()
            .gap(px(space::S2))
            .child(
                ui::small_button(palette, "upload", upload, Kind::Outline).on_click(cx.listener(
                    |this, _: &ClickEvent, _, cx| {
                        if !this.vm.profile.as_ref().is_some_and(|p| p.uploading) {
                            this.choose_picture(cx);
                        }
                    },
                )),
            )
            .when(profile.has_picture && !profile.uploading, |row| {
                row.child(self.event_button(
                    "remove-picture",
                    self.t("profile-remove-photo"),
                    Kind::Quiet,
                    Event::RemovePicture,
                ))
            });
        let error: Option<SharedString> =
            profile.errors.picture.clone().map(Into::into).or_else(|| {
                self.file_unreadable
                    .then(|| self.t("error-file-unreadable"))
            });
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(space::S3))
            .child(avatar)
            .child(buttons)
            .child(ui::meta(palette, self.t("profile-picture-hint")))
            .when(profile.uploading, |block| {
                block.child(ui::meta(palette, self.t("profile-uploading")))
            })
            .when_some(error, |block, error| {
                block.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(space::S2))
                        .text_color(rgb(palette.danger))
                        .child(ui::icon("warn", palette.danger))
                        .child(text(tokens::LABEL).child(error)),
                )
            })
    }

    /// One language or region setting: its name, where its value comes from,
    /// and the choices.
    fn setting(
        &self,
        setting: RegionSetting,
        key: &'static str,
        view: &SettingView,
        cx: &mut Context<Self>,
    ) -> Div {
        let palette = self.theme.palette;
        let choose = |value: Option<String>| {
            let core = self.core.clone();
            move |_: &ClickEvent, _: &mut Window, _: &mut gpui::App| {
                core.dispatch(Event::SetRegion {
                    setting,
                    value: value.clone(),
                });
            }
        };
        let origin: AnyElement = if view.from_device {
            ui::meta(palette, self.t("region-from-device")).into_any_element()
        } else {
            let id = SharedString::from(format!("reset-{key}"));
            ui::small_button(palette, id, self.t("region-use-device"), Kind::Quiet)
                .on_click(choose(None))
                .into_any_element()
        };
        let head = div()
            .flex()
            .flex_wrap()
            .justify_between()
            .items_center()
            .gap(px(space::S2))
            .child(text(tokens::LABEL).child(self.t(key)))
            .child(origin);
        let option = |value: &str, label: &str| -> Stateful<Div> {
            let id = SharedString::from(format!("{key}-{value}"));
            ui::segment(palette, id, label.to_owned(), view.selected == value)
        };
        let control: AnyElement = if setting == RegionSetting::FirstWeekday {
            let days = view
                .options
                .iter()
                .map(|o| option(&o.value, &o.label).on_click(choose(Some(o.value.clone()))));
            div()
                .flex()
                .child(ui::track(palette).flex_wrap().children(days))
                .into_any_element()
        } else {
            // A list that opens below the value in use.
            let open = self.open_setting == Some(setting);
            let current = view
                .options
                .iter()
                .find(|o| o.value == view.selected)
                .map_or_else(|| view.selected.clone(), |o| o.label.clone());
            let name = format!("{}: {current}", self.texts.get(key));
            let toggle = ui::pressable(palette, key, name)
                .aria_expanded(open)
                .flex()
                .items_center()
                .min_h(px(size::CONTROL))
                .px(px(space::S3))
                .rounded(px(radius::SMALL))
                .border_color(rgb(palette.control))
                .child(text(tokens::BODY).child(current))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.open_setting = (this.open_setting != Some(setting)).then_some(setting);
                    cx.notify();
                }));
            let options = view.options.iter().map(|o| {
                let value = o.value.clone();
                option(&o.value, &o.label)
                    .justify_start()
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.open_setting = None;
                        this.core.dispatch(Event::SetRegion {
                            setting,
                            value: Some(value.clone()),
                        });
                        cx.notify();
                    }))
            });
            div()
                .flex()
                .flex_col()
                .gap(px(space::S2))
                .child(toggle)
                .when(open, |control| {
                    control.child(
                        ui::track(palette)
                            .flex_col()
                            .rounded(px(radius::LARGE))
                            .children(options.collect::<Vec<_>>()),
                    )
                })
                .into_any_element()
        };
        div()
            .flex()
            .flex_col()
            .gap(px(space::S2))
            .child(head)
            .child(control)
    }

    fn region_block(&self, profile: &ProfileView, cx: &mut Context<Self>) -> Div {
        let region = &profile.region;
        let settings = [
            (RegionSetting::Language, "region-language", &region.language),
            (RegionSetting::Format, "region-format", &region.format),
            (RegionSetting::Currency, "region-currency", &region.currency),
            (
                RegionSetting::FirstWeekday,
                "region-first-weekday",
                &region.first_weekday,
            ),
        ];
        div().flex().flex_col().gap(px(space::S3)).children(
            settings
                .into_iter()
                .map(|(setting, key, view)| self.setting(setting, key, view, cx))
                .collect::<Vec<_>>(),
        )
    }

    /// The button that saves the shown screen or moves on from it.
    fn submit_button(&self, key: &str, busy: bool, cx: &mut Context<Self>) -> Stateful<Div> {
        let label = self.t(if busy { "profile-saving" } else { key });
        ui::button(self.theme.palette, "submit", label, Kind::Solid)
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.submit_details(cx)))
    }

    pub(crate) fn profile_page(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let palette = self.theme.palette;
        let Some(profile) = self.vm.profile.clone() else {
            return vec![ui::meta(palette, self.t("profile-loading")).into_any_element()];
        };
        let picture = ui::card(palette)
            .items_center()
            .child(text(tokens::LABEL).child(self.t("profile-picture")))
            .child(self.picture_block(&profile, cx));
        let details = ui::card(palette)
            .child(self.handle_field(&profile))
            .children(self.name_fields(&profile))
            .child(self.birthday_field(&profile))
            .when(!profile.birthday.is_empty(), |card| {
                let remove = Event::SaveProfile {
                    handle: None,
                    first_name: None,
                    middle_name: None,
                    surname: None,
                    birthday: Some(String::new()),
                };
                card.child(div().flex().child(self.event_button(
                    "remove-birthday",
                    self.t("profile-remove-birthday"),
                    Kind::Quiet,
                    remove,
                )))
            })
            .child(self.submit_button("profile-save", profile.saving, cx))
            .children(self.vm.info.clone().map(|info| ui::meta(palette, info)));
        let region = ui::card(palette)
            .child(text(tokens::LABEL).child(self.t("profile-region")))
            .child(self.region_block(&profile, cx))
            .child(ui::meta(palette, self.t("profile-region-note")));
        let mut page = vec![
            picture.into_any_element(),
            details.into_any_element(),
            region.into_any_element(),
        ];
        page.extend(self.account_cards(cx));
        page
    }

    /// Shown while it is not yet known whether the wizard is due.
    pub(crate) fn awaiting_screen(&self) -> AnyElement {
        let palette = self.theme.palette;
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .p(px(size::GUTTER))
            .child(
                ui::card(palette)
                    .w_full()
                    .max_w(px(352.))
                    .child(text(tokens::TITLE).child(self.t("profile-loading")))
                    .children(self.error_line())
                    .child(self.event_button(
                        "sign-out",
                        self.t("settings-sign-out"),
                        Kind::Quiet,
                        Event::Logout,
                    )),
            )
            .into_any_element()
    }

    pub(crate) fn wizard(
        &self,
        phone: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        use OnboardingStep as Step;
        let palette = self.theme.palette;
        let Some(onboarding) = self.vm.onboarding else {
            return div().into_any_element();
        };
        let profile = self.vm.profile.clone().unwrap_or_default();
        let step = onboarding.step;
        let framed = matches!(step, Step::Welcome | Step::Done);

        let progress = (onboarding.number > 0).then(|| {
            let args = [
                ("number", Value::from(onboarding.number)),
                ("total", Value::from(onboarding.total)),
            ];
            let label: SharedString = self.texts.format("onboarding-progress", &args).into();
            let fraction = onboarding.number as f32 / onboarding.total as f32;
            div()
                .flex_1()
                .flex()
                .flex_col()
                .gap(px(space::S1))
                .child(ui::meta(palette, label.clone()))
                .child(ui::meter(palette, label, fraction, palette.inverse))
        });
        let top = div()
            .flex()
            .items_center()
            .justify_end()
            .gap(px(space::S3))
            .children(progress)
            .child(self.event_button(
                "sign-out",
                self.t("settings-sign-out"),
                Kind::Quiet,
                Event::Logout,
            ));

        let (title, note, button) = match step {
            Step::Welcome => (
                "onboarding-welcome-title",
                Some("onboarding-welcome-note"),
                "onboarding-start",
            ),
            Step::Handle => (
                "onboarding-handle-title",
                Some("onboarding-handle-note"),
                "onboarding-continue",
            ),
            Step::Name => (
                "onboarding-name-title",
                Some("onboarding-private-note"),
                "onboarding-continue",
            ),
            Step::Region => (
                "profile-region",
                Some("onboarding-region-note"),
                "onboarding-continue",
            ),
            Step::Picture => (
                "onboarding-picture-title",
                Some("onboarding-picture-note"),
                "onboarding-continue",
            ),
            Step::Birthday => (
                "onboarding-birthday-title",
                Some("onboarding-private-note"),
                "onboarding-continue",
            ),
            Step::Done => ("onboarding-done-title", None, "onboarding-enter"),
        };
        let note: SharedString = match note {
            Some(key) => self.t(key),
            None => {
                let handle = [("handle", Value::Text(profile.handle.clone()))];
                self.texts.format("onboarding-done-note", &handle).into()
            }
        };
        let body: Vec<AnyElement> = match step {
            Step::Welcome | Step::Done => Vec::new(),
            Step::Handle => vec![self.handle_field(&profile).into_any_element()],
            Step::Name => self
                .name_fields(&profile)
                .map(IntoElement::into_any_element)
                .into(),
            Step::Region => vec![self.region_block(&profile, cx).into_any_element()],
            Step::Picture => vec![self.picture_block(&profile, cx).into_any_element()],
            Step::Birthday => vec![self.birthday_field(&profile).into_any_element()],
        };
        let stage = self.mascot.filter(|_| framed).map(|playing| {
            div()
                .w_full()
                .p(px(space::S3))
                .rounded(px(radius::LARGE))
                .bg(rgb(palette.sunken))
                .child(playing.element(palette.ink_soft, cx.reduce_motion(), window))
        });
        let heading = text(if framed {
            tokens::DISPLAY_PHONE
        } else {
            tokens::TITLE
        })
        .id("heading")
        .role(Role::Heading)
        .aria_level(1)
        .aria_label(self.t(title))
        .when(framed, |heading| heading.text_center())
        .child(self.t(title));

        let busy = profile.saving || (step == Step::Picture && profile.uploading);
        let actions = div()
            .flex()
            .flex_wrap()
            .gap(px(space::S2))
            .when(framed, |row| row.justify_center())
            .when(!framed, |row| {
                row.child(self.event_button(
                    "back",
                    self.t("onboarding-back"),
                    Kind::Quiet,
                    Event::OnboardingBack,
                ))
                .child(div().flex_1())
            })
            .when(onboarding.can_skip, |row| {
                row.child(self.event_button(
                    "skip",
                    self.t("onboarding-skip"),
                    Kind::Outline,
                    Event::OnboardingSkip,
                ))
            })
            .child(self.submit_button(button, busy, cx));

        let column = div()
            .w_full()
            .max_w(px(480.))
            .flex()
            .flex_none()
            .flex_col()
            .gap(px(space::S4))
            .p(px(if phone { size::GUTTER } else { space::S6 }))
            .when(!phone, |column| {
                column
                    .rounded(px(radius::LARGE))
                    .border_1()
                    .border_color(rgb(palette.line))
                    .bg(rgb(palette.surface))
            })
            .child(top)
            .children(self.error_line())
            .children(stage)
            .child(heading)
            .child(ui::note(palette, note).when(framed, |note| note.text_center()))
            .children(body)
            .child(actions);
        div()
            .id("wizard")
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            // Centred while there is room, and scrolling from the top after.
            .child(div().flex_1().min_h(px(space::S4)))
            .child(column)
            .child(div().flex_1().min_h(px(space::S4)))
            .into_any_element()
    }
}
