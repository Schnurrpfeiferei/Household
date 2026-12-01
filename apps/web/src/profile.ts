// What the wizard and the profile page share: the detail fields, the picture
// and the language and region settings. The core says what to show and what
// is wrong; this only forwards what was entered.

import { format, text } from "./shell";
import type { Event, ProfileView, RegionSetting, ViewModel } from "./types";

type Detail = "handle" | "first_name" | "middle_name" | "surname" | "birthday";

// A little more than the largest picture, so that the core can refuse a file
// that is too large without the page reading all of it.
const MOST_BYTES = 5 * 1024 * 1024 + 1;

const SETTINGS: [RegionSetting, string][] = [
  ["language", "region-language"],
  ["format", "region-format"],
  ["currency", "region-currency"],
  ["first_weekday", "region-first-weekday"],
];

const all = <T extends Element = HTMLElement>(selector: string, within: ParentNode = document) =>
  Array.from(within.querySelectorAll<T & Element>(selector));

function make<K extends keyof HTMLElementTagNameMap>(tag: K, ...classes: string[]): HTMLElementTagNameMap[K] {
  const element = document.createElement(tag);
  element.classList.add(...classes);
  return element;
}

/** The entered details of a form, as a `save_profile` event. */
export function details(form: HTMLFormElement): Event {
  const event: Extract<Event, { type: "save_profile" }> = { type: "save_profile" };
  for (const input of all<HTMLInputElement>("input[data-detail]", form)) {
    // A half-typed date reads as empty, which would remove the birthday.
    event[input.dataset.detail as Detail] = input.validity.badInput ? "?" : input.value;
  }
  return event;
}

// ---- the picture -----------------------------------------------------------

function buildPicture(container: HTMLElement, send: (event: Event) => void) {
  const avatar = make("div", "avatar");
  avatar.setAttribute("role", "img");

  const file = make("input");
  file.type = "file";
  file.accept = "image/jpeg,image/png,image/webp";
  file.hidden = true;

  const upload = make("button", "btn", "outline", "small", "upload");
  upload.type = "button";
  upload.addEventListener("click", () => {
    if (upload.getAttribute("aria-disabled") !== "true") file.click();
  });
  const remove = make("button", "btn", "quiet", "small", "remove");
  remove.type = "button";
  remove.dataset.i18n = "profile-remove-photo";
  remove.addEventListener("click", () => {
    send({ type: "remove_picture" });
    upload.focus();
  });
  const buttons = make("div", "wrap");
  buttons.append(upload, remove);

  const hint = make("p", "text-meta");
  hint.dataset.i18n = "profile-picture-hint";
  const busy = make("p", "text-meta", "busy");
  busy.setAttribute("role", "status");
  const problem = make("p", "field-error", "text-label", "problem");
  problem.setAttribute("role", "alert");

  file.addEventListener("change", () => {
    const chosen = file.files?.[0];
    // So that choosing the same file again is a change too.
    file.value = "";
    if (!chosen) return;
    const reader = new FileReader();
    reader.addEventListener("load", () => {
      const url = String(reader.result);
      send({ type: "upload_picture", data: url.slice(url.indexOf(",") + 1) });
    });
    reader.addEventListener("error", () => {
      problem.textContent = text("error-file-unreadable");
    });
    reader.readAsDataURL(chosen.slice(0, MOST_BYTES));
  });

  container.append(avatar, file, buttons, hint, busy, problem);
}

let pictureShown = 0;
let pictureUrl = "";

function drawPicture(profile: ProfileView, picture: () => Uint8Array | undefined) {
  if (profile.picture_revision !== pictureShown) {
    pictureShown = profile.picture_revision;
    if (pictureUrl) URL.revokeObjectURL(pictureUrl);
    const file = pictureShown ? picture() : undefined;
    pictureUrl = file ? URL.createObjectURL(new Blob([file as BlobPart])) : "";
  }
  const label = pictureUrl
    ? text("profile-your-photo")
    : format("profile-your-initials", { initials: profile.initials });
  for (const avatar of all(".avatar")) {
    avatar.setAttribute("aria-label", label);
    const shown = pictureUrl || profile.initials;
    if (avatar.dataset.shown === shown) continue;
    avatar.dataset.shown = shown;
    if (pictureUrl) {
      const image = make("img");
      image.src = pictureUrl;
      image.alt = "";
      avatar.replaceChildren(image);
    } else {
      avatar.textContent = profile.initials;
    }
  }
  for (const container of all("[data-picture]")) {
    const upload = container.querySelector(".upload")!;
    upload.textContent = text(profile.has_picture ? "profile-replace" : "profile-upload");
    // Not `disabled`, which would drop the keyboard focus while saving.
    upload.setAttribute("aria-disabled", String(profile.uploading));
    container.querySelector<HTMLElement>(".remove")!.hidden = !profile.has_picture || profile.uploading;
    const busy = container.querySelector(".busy")!;
    const now = profile.uploading ? text("profile-uploading") : "";
    if (busy.textContent !== now) busy.textContent = now;
    const problem = container.querySelector(".problem")!;
    const error = profile.errors.picture ?? "";
    if (problem.textContent !== error) problem.textContent = error;
  }
}

// ---- language and region ---------------------------------------------------

function buildRegion(container: HTMLElement, prefix: string, send: (event: Event) => void) {
  for (const [setting, label] of SETTINGS) {
    const group = make("div", "field");
    group.dataset.setting = setting;

    const head = make("div", "row-head");
    const name = make("label", "text-label");
    name.dataset.i18n = label;
    name.id = `${prefix}-${setting}-label`;
    const origin = make("span", "text-meta", "origin");
    origin.dataset.i18n = "region-from-device";
    const reset = make("button", "link", "reset");
    reset.type = "button";
    reset.dataset.i18n = "region-use-device";
    head.append(name, origin, reset);

    let control: HTMLElement;
    if (setting === "first_weekday") {
      control = make("div", "segments");
      control.setAttribute("role", "group");
      control.setAttribute("aria-labelledby", name.id);
    } else {
      const select = make("select");
      select.id = `${prefix}-${setting}`;
      name.htmlFor = select.id;
      select.addEventListener("change", () => {
        send({ type: "set_region", setting, value: select.value });
      });
      control = select;
    }
    control.classList.add("control");
    reset.addEventListener("click", () => {
      send({ type: "set_region", setting, value: null });
      (control.querySelector("button") ?? control).focus();
    });
    control.addEventListener("click", (event) => {
      const button = (event.target as Element).closest<HTMLButtonElement>("button[data-value]");
      if (button) send({ type: "set_region", setting, value: button.dataset.value! });
    });
    group.append(head, control);
    container.append(group);
  }
}

function drawRegion(profile: ProfileView) {
  for (const group of all("[data-setting]")) {
    const view = profile.region[group.dataset.setting as RegionSetting];
    const control = group.querySelector<HTMLElement>(".control")!;
    // Rebuilt only on a change, so that an open list stays open.
    const options = JSON.stringify(view.options);
    if (control.dataset.options !== options) {
      control.dataset.options = options;
      control.replaceChildren(
        ...view.options.map((option) => {
          if (control instanceof HTMLSelectElement) return new Option(option.label, option.value);
          const button = make("button");
          button.type = "button";
          button.dataset.value = option.value;
          button.textContent = option.label;
          return button;
        }),
      );
    }
    if (control instanceof HTMLSelectElement) control.value = view.selected;
    for (const button of all("button[data-value]", control)) {
      button.setAttribute("aria-pressed", String(button.dataset.value === view.selected));
    }
    group.querySelector<HTMLElement>(".origin")!.hidden = !view.from_device;
    group.querySelector<HTMLElement>(".reset")!.hidden = view.from_device;
  }
}

// ---- both screens ----------------------------------------------------------

export function setUpProfile(send: (event: Event) => void) {
  for (const container of all("[data-picture]")) buildPicture(container, send);
  all("[data-region]").forEach((container) => buildRegion(container, container.dataset.region!, send));
  const form = document.getElementById("profile-form") as HTMLFormElement;
  form.addEventListener("submit", (event) => {
    event.preventDefault();
    send(details(form));
  });
  document.getElementById("remove-birthday")!.addEventListener("click", () => {
    send({ type: "save_profile", birthday: "" });
    form.querySelector<HTMLInputElement>('[data-detail="birthday"]')!.focus();
  });
}

let filled = 0;

export function drawProfile(vm: ViewModel, picture: () => Uint8Array | undefined) {
  const profile = vm.profile;
  const inputs = all<HTMLInputElement>("input[data-detail]");
  if (!profile) {
    // Nothing of one person is left in the page for the next.
    for (const input of inputs) input.value = "";
    for (const avatar of all(".avatar")) {
      avatar.replaceChildren();
      delete avatar.dataset.shown;
    }
    if (pictureUrl) URL.revokeObjectURL(pictureUrl);
    pictureUrl = "";
    pictureShown = 0;
    filled = 0;
    return;
  }
  if (profile.revision !== filled) {
    filled = profile.revision;
    for (const input of inputs) input.value = profile[input.dataset.detail as Detail];
  }
  for (const input of inputs) {
    const error = profile.errors[input.dataset.detail as Detail] ?? "";
    const field = input.closest(".field")!;
    field.classList.toggle("bad", Boolean(error));
    input.setAttribute("aria-invalid", String(Boolean(error)));
    const problem = field.querySelector<HTMLElement>(".field-error")!;
    const line = problem.querySelector("span")!;
    if (line.textContent !== error) line.textContent = error;
    problem.hidden = !error;
  }
  document.getElementById("remove-birthday")!.hidden = !profile.birthday;
  const save = document.getElementById("profile-save")!;
  save.textContent = text(profile.saving ? "profile-saving" : "profile-save");
  save.setAttribute("aria-disabled", String(profile.saving));
  const info = document.getElementById("profile-info")!;
  if (info.textContent !== (vm.info ?? "")) info.textContent = vm.info ?? "";
  drawPicture(profile, picture);
  drawRegion(profile);
}
