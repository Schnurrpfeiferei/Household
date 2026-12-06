// The web shell: forwards input to the core and draws its view model. All
// logic lives in the core, compiled to wasm.

import { drawAdmin, setUpAdmin } from "./admin";
import { drawJoin, drawSpaces, setUpHouseholds } from "./households";
import init, { HouseholdApp } from "./pkg/ffi_web.js";
import { drawNotes, openNoteAdd, setUpNotes } from "./notes";
import { drawProfile, setUpProfile } from "./profile";
import { drawShell, setUpShell, text } from "./shell";
import { drawContacts, openContactAdd, setUpContacts } from "./contacts";
import { drawInventory, openItemAdd, setUpInventory } from "./inventory";
import { drawCalendar, openEntryAdd, setUpCalendar } from "./calendar";
import { drawTasks, openRoutineAdd, openTaskAdd, setUpTasks } from "./tasks";
import { drawDock, setUpDock } from "./dock";
import { drawModalErrors, setUpConfirm } from "./modal";
import type { Event, ViewModel } from "./types";
import { drawWizard, setUpWizard } from "./wizard";

function element<T extends HTMLElement>(selector: string): T {
  const found = document.querySelector<T>(selector);
  if (!found) throw new Error(`missing element ${selector}`);
  return found;
}

const ui = {
  notFound: element("#not-found"),
  notFoundHeading: element("#not-found-heading"),
  join: element("#join"),
  joinHeading: element("#join-heading"),
  bannerHeading: element("#join-banner-heading"),
  joinError: element("#join-error"),
  invite: element("#invite"),
  inviteHeading: element("#invite-heading"),
  inviteNote: element("#invite-note"),
  inviteSignOut: element("#invite-sign-out"),
  inviteWelcome: element("#invite-welcome"),
  firstAccount: element("#first-account"),
  login: element("#login"),
  loginForm: element<HTMLFormElement>("#login-form"),
  email: element<HTMLInputElement>("#email"),
  password: element<HTMLInputElement>("#password"),
  loginNote: element("#login-note"),
  loginSwitch: element<HTMLButtonElement>("#login-switch"),
  loginButton: element<HTMLButtonElement>("#login-button"),
  passwordForm: element<HTMLFormElement>("#password-form"),
  currentPassword: element<HTMLInputElement>("#current-password"),
  newPassword: element<HTMLInputElement>("#new-password"),
  passwordButton: element<HTMLButtonElement>("#password-button"),
  passwordInfo: element("#password-info"),
  loginError: element("#login-error"),
  shell: element("#shell"),
  awaiting: element("#awaiting"),
  awaitingHeading: element("#awaiting-heading"),
  awaitingError: element("#awaiting-error"),
  wizard: element("#wizard"),
  wizardError: element("#wizard-error"),
  logout: element<HTMLButtonElement>("#logout"),
  heading: element("#heading"),
  error: element("#error"),
};

async function main() {
  await init();
  const app = new HouseholdApp(import.meta.env.VITE_SERVER_URL ?? window.location.origin);
  const send = (event: Event) => app.dispatch(JSON.stringify(event));

  let current: ViewModel | undefined;
  // Whether the sign-in form creates an account. Only the form's own state.
  let registering = false;
  let wasChangingPassword = false;
  let shown: HTMLElement | undefined;
  function render(vm: ViewModel) {
    const previous = current;
    current = vm;
    const kind = vm.connection.kind;
    const signedIn = kind !== "logged_out" && kind !== "signing_in";
    // The same page for everyone, signed in or not.
    const inside = vm.awaiting_profile ? ui.awaiting : vm.onboarding ? ui.wizard : ui.shell;
    // An invite link is shown instead of the app; one that works, as the form.
    const joining = vm.invite?.step === "register";
    // A household invite is shown instead of the app, along with the sign-in
    // form while nobody is signed in.
    const asksSignIn = vm.join?.step === "sign_in";
    const own = vm.invite && !joining ? ui.invite : vm.join && !asksSignIn ? ui.join : undefined;
    const usual = own ?? (signedIn ? inside : ui.login);
    const screen = vm.not_found ? ui.notFound : usual;
    // A link that works offers to create the account; leaving it, to sign in.
    if (!signedIn && joining !== (previous?.invite?.step === "register")) registering = joining;
    const screenChanged = screen !== shown;
    shown = screen;
    for (const each of [ui.notFound, ui.invite, ui.join, ui.awaiting, ui.wizard, ui.shell, ui.login]) {
      each.hidden = each !== screen;
    }
    const note = vm.invite?.note ?? "";
    if (ui.inviteNote.textContent !== note) ui.inviteNote.textContent = note;
    ui.inviteSignOut.hidden = vm.invite?.step !== "signed_in";
    const welcome = joining ? note : "";
    if (ui.inviteWelcome.textContent !== welcome) ui.inviteWelcome.textContent = welcome;
    // Someone with an account may sign in instead.
    ui.inviteWelcome.hidden = !joining || !registering;
    // The first account needs no invite.
    ui.firstAccount.hidden = Boolean(vm.invite);

    if (!ui.email.value) ui.email.value = vm.last_email;
    ui.loginButton.disabled = kind === "signing_in";
    ui.loginNote.hidden = !registering;
    ui.password.autocomplete = registering ? "new-password" : "current-password";
    // The password is not kept in the page once it was sent.
    if (signedIn) ui.password.value = "";
    ui.loginError.textContent = signedIn ? "" : (vm.error ?? "");

    ui.error.hidden = !vm.error;
    ui.error.querySelector("span")!.textContent = vm.error ?? "";
    drawModalErrors(vm.error);

    // Draws the page's texts first if the language changed.
    drawShell(vm, previous);
    drawAdmin(vm);
    drawProfile(vm, () => app.picture());
    drawWizard(vm);
    drawSpaces(vm);
    drawTasks(vm, send);
    drawContacts(vm);
    drawInventory(vm);
    drawNotes(vm);
    drawCalendar(vm);
    drawDock(vm);
    drawJoin(vm.join);
    for (const line of [ui.awaitingError, ui.wizardError, ui.joinError]) {
      if (line.textContent !== (vm.error ?? "")) line.textContent = vm.error ?? "";
    }
    const busy = kind === "signing_in";
    const action = registering ? "login-register" : "login-sign-in";
    ui.loginButton.textContent = text(busy ? (registering ? "login-creating" : "login-signing-in") : action);
    ui.loginSwitch.textContent = text(registering ? "login-to-sign-in" : "login-to-register");

    ui.passwordButton.disabled = vm.changing_password;
    ui.passwordButton.textContent = text(vm.changing_password ? "settings-changing-password" : "settings-change-password");
    ui.passwordInfo.textContent = vm.password_info ?? "";
    if (wasChangingPassword && !vm.changing_password && vm.password_info) ui.passwordForm.reset();
    wasChangingPassword = vm.changing_password;

    if (screenChanged) {
      const targets = new Map([
        [ui.notFound, ui.notFoundHeading],
        [ui.invite, ui.inviteHeading],
        [ui.shell, ui.heading],
        [ui.awaiting, ui.awaitingHeading],
        [ui.join, ui.joinHeading],
        [ui.login, asksSignIn ? ui.bannerHeading : ui.email],
      ]);
      targets.get(screen)?.focus();
    }

    // The address follows the screen, but not the other way round: a page
    // that was not found keeps the address that was opened.
    const moved = previous && (previous.not_found || previous.address !== vm.address);
    if (moved && !vm.not_found && window.location.pathname !== vm.address) {
      window.history.pushState(null, "", vm.address);
    }
  }

  setUpShell(send);
  setUpAdmin(send);
  setUpProfile(send);
  setUpWizard(send);
  setUpHouseholds(send);
  setUpConfirm();
  setUpTasks(send);
  setUpContacts(send);
  setUpInventory(send);
  setUpNotes(send);
  setUpCalendar(send);
  setUpDock(send, {
    tasks: openTaskAdd,
    contacts: openContactAdd,
    inventory: openItemAdd,
    notes: openNoteAdd,
    routines: openRoutineAdd,
    calendar: openEntryAdd,
  });
  // Before the first snapshot, so that it is already in the right language.
  const deviceLanguages = () => send({ type: "set_device_languages", languages: [...navigator.languages] });
  const deviceRegion = () =>
    send({
      type: "set_device_region",
      locale: navigator.language,
      utc_offset_minutes: -new Date().getTimezoneOffset(),
    });
  const device = () => {
    deviceLanguages();
    deviceRegion();
  };
  device();
  window.addEventListener("languagechange", device);
  // The date and the distance from UTC may have changed while away.
  document.addEventListener("visibilitychange", () => {
    if (!document.hidden) deviceRegion();
  });
  // The heading size depends on the width.
  new MutationObserver(() => {
    if (current) drawShell(current, current);
  }).observe(document.body, { attributeFilter: ["data-layout"] });

  app.subscribe((json: string) => render(JSON.parse(json) as ViewModel));

  ui.loginForm.addEventListener("submit", (event) => {
    event.preventDefault();
    const credentials = { email: ui.email.value, password: ui.password.value };
    send({ type: registering ? "register" : "login", ...credentials });
  });
  ui.loginSwitch.addEventListener("click", () => {
    registering = !registering;
    if (current) render(current);
  });
  ui.passwordForm.addEventListener("submit", (event) => {
    event.preventDefault();
    send({
      type: "change_password",
      current_password: ui.currentPassword.value,
      new_password: ui.newPassword.value,
    });
  });
  ui.logout.addEventListener("click", () => send({ type: "logout" }));
  for (const button of document.querySelectorAll("[data-sign-out]")) {
    button.addEventListener("click", () => send({ type: "logout" }));
  }
  ui.error
    .querySelector("button")!
    .addEventListener("click", () => send({ type: "dismiss_error" }));

  // After losing the network or being restored from the back-forward cache,
  // check the session and fetch what changed at once.
  window.addEventListener("online", () => send({ type: "foreground" }));
  window.addEventListener("pageshow", (event) => {
    if (event.persisted) send({ type: "foreground" });
  });

  // The fragment holds the token of an invite link.
  const openAddress = () =>
    send({ type: "open_address", path: window.location.pathname + window.location.hash });
  window.addEventListener("popstate", openAddress);

  send({ type: "init" });
  // After `init`, which says whether somebody is signed in.
  openAddress();
}

main().catch((error: unknown) => {
  console.error(error);
  // i18n-exempt: the texts are in the wasm module, which may be what failed.
  document.body.textContent = `The app could not start: ${String(error)}`;
});
