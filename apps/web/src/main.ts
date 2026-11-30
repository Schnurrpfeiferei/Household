// The web shell: forwards input to the core and draws its view model. All
// logic lives in the core, compiled to wasm.

import init, { HouseholdApp } from "./pkg/ffi_web.js";
import { drawShell, setUpShell, text } from "./shell";
import type { Event, ViewModel } from "./types";

function element<T extends HTMLElement>(selector: string): T {
  const found = document.querySelector<T>(selector);
  if (!found) throw new Error(`missing element ${selector}`);
  return found;
}

const ui = {
  login: element("#login"),
  loginForm: element<HTMLFormElement>("#login-form"),
  username: element<HTMLInputElement>("#username"),
  loginButton: element<HTMLButtonElement>("#login-button"),
  loginError: element("#login-error"),
  shell: element("#shell"),
  me: element("#me"),
  status: element("#status"),
  logout: element<HTMLButtonElement>("#logout"),
  heading: element("#heading"),
  error: element("#error"),
};

async function main() {
  await init();
  const app = new HouseholdApp(import.meta.env.VITE_SERVER_URL ?? window.location.origin);
  const send = (event: Event) => app.dispatch(JSON.stringify(event));

  let current: ViewModel | undefined;
  function render(vm: ViewModel) {
    const previous = current;
    current = vm;
    const kind = vm.connection.kind;
    const signedIn = kind !== "logged_out" && kind !== "signing_in";
    const screenChanged = ui.shell.hidden === signedIn || (ui.login.hidden && !signedIn);
    ui.shell.hidden = !signedIn;
    ui.login.hidden = signedIn;

    if (!ui.username.value) ui.username.value = vm.last_username;
    ui.loginButton.disabled = kind === "signing_in";
    ui.loginError.textContent = signedIn ? "" : (vm.error ?? "");

    ui.me.textContent = vm.me?.name ?? "";
    ui.status.textContent = vm.status;
    ui.status.className = kind;

    ui.error.hidden = !vm.error;
    ui.error.querySelector("span")!.textContent = vm.error ?? "";

    // Draws the page's texts first if the language changed.
    drawShell(vm, previous);
    ui.loginButton.textContent = text(kind === "signing_in" ? "login-signing-in" : "login-sign-in");

    if (screenChanged) (signedIn ? ui.heading : ui.username).focus();
  }

  setUpShell(send);
  // Before the first snapshot, so that it is already in the right language.
  const deviceLanguages = () => send({ type: "set_device_languages", languages: [...navigator.languages] });
  deviceLanguages();
  window.addEventListener("languagechange", deviceLanguages);
  // The heading size depends on the width.
  new MutationObserver(() => {
    if (current) drawShell(current, current);
  }).observe(document.body, { attributeFilter: ["data-layout"] });

  app.subscribe((json: string) => render(JSON.parse(json) as ViewModel));

  ui.loginForm.addEventListener("submit", (event) => {
    event.preventDefault();
    send({ type: "login", username: ui.username.value });
  });
  ui.logout.addEventListener("click", () => send({ type: "logout" }));
  ui.error
    .querySelector("button")!
    .addEventListener("click", () => send({ type: "dismiss_error" }));

  // The socket is probably dead after losing the network or being restored
  // from the back-forward cache, so reconnect at once.
  window.addEventListener("online", () => send({ type: "foreground" }));
  window.addEventListener("pageshow", (event) => {
    if (event.persisted) send({ type: "foreground" });
  });

  send({ type: "init" });
}

main().catch((error: unknown) => {
  console.error(error);
  // i18n-exempt: the texts are in the wasm module, which may be what failed.
  document.body.textContent = `The app could not start: ${String(error)}`;
});
