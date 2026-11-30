// The web shell: forwards input to the core and draws its view model. All
// logic lives in the core, compiled to wasm.

import init, { HouseholdApp } from "./pkg/ffi_web.js";
import type { Event, MessageRow, ViewModel } from "./types";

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
  chat: element("#chat"),
  channels: element("#channels"),
  me: element("#me"),
  status: element("#status"),
  logout: element<HTMLButtonElement>("#logout"),
  title: element("#title"),
  loading: element("#loading"),
  older: element<HTMLButtonElement>("#older"),
  newest: element<HTMLButtonElement>("#newest"),
  messages: element<HTMLOListElement>("#messages"),
  error: element("#error"),
  composer: element<HTMLFormElement>("#composer"),
  draft: element<HTMLInputElement>("#draft"),
};

function button(label: string, onClick: () => void): HTMLButtonElement {
  const node = document.createElement("button");
  node.type = "button";
  node.textContent = label;
  node.addEventListener("click", onClick);
  return node;
}

function span(className: string, text: string): HTMLSpanElement {
  const node = document.createElement("span");
  node.className = className;
  node.textContent = text;
  return node;
}

function statusText({ connection }: ViewModel): string {
  switch (connection.kind) {
    case "logged_out":
      return "Signed out";
    case "signing_in":
      return "Signing in…";
    case "connecting":
      return "Connecting…";
    case "online":
      return "Online";
    case "reconnecting":
      return `Reconnecting (attempt ${connection.attempt})…`;
    case "offline":
      return "Offline";
    case "update_required":
      return "Update required: reload the page";
  }
}

const time = new Intl.DateTimeFormat(undefined, { hour: "2-digit", minute: "2-digit" });

function messageNode(row: MessageRow, send: (event: Event) => void): HTMLLIElement {
  const item = document.createElement("li");
  item.className = `${row.status}${row.mine ? " mine" : ""}`;
  if (row.seq !== null) item.dataset.seq = String(row.seq);
  // Only `textContent` ever receives data from the server.
  const text = document.createElement("p");
  text.textContent = row.text;
  item.append(span("author", row.author), span("time", time.format(row.sent_at_ms)), text);
  if (row.status === "sending") item.append(span("note", "Sending…"));
  if (row.status === "failed") {
    item.append(
      span("note", "Not sent"),
      button("Retry", () => send({ type: "retry_message", nonce: row.key })),
      button("Discard", () => send({ type: "discard_message", nonce: row.key })),
    );
  }
  return item;
}

async function main() {
  await init();
  const app = new HouseholdApp(import.meta.env.VITE_SERVER_URL ?? window.location.origin);
  const send = (event: Event) => app.dispatch(JSON.stringify(event));

  let current: ViewModel | undefined;
  // Rendered message nodes by key, so unchanged ones keep their DOM node and
  // any text selected in them.
  let rendered = new Map<string, { json: string; node: HTMLLIElement }>();

  function renderMessages(vm: ViewModel, channelChanged: boolean) {
    const list = ui.messages;
    const atBottom = list.scrollHeight - list.scrollTop - list.clientHeight < 40;
    const next: typeof rendered = new Map();
    const nodes = vm.messages.map((row) => {
      const json = JSON.stringify(row);
      const old = rendered.get(row.key);
      const node = old?.json === json ? old.node : messageNode(row, send);
      next.set(row.key, { json, node });
      return node;
    });
    rendered = next;
    nodes.forEach((node, index) => {
      if (list.children[index] !== node) list.insertBefore(node, list.children[index] ?? null);
    });
    while (list.children.length > nodes.length) list.lastElementChild?.remove();
    if (channelChanged || atBottom) list.scrollTop = list.scrollHeight;
  }

  function render(vm: ViewModel) {
    const previous = current;
    current = vm;
    const kind = vm.connection.kind;
    const signedIn = kind !== "logged_out" && kind !== "signing_in";
    const screenChanged = ui.chat.hidden === signedIn || (ui.login.hidden && !signedIn);
    ui.chat.hidden = !signedIn;
    ui.login.hidden = signedIn;

    if (!ui.username.value) ui.username.value = vm.last_username;
    ui.loginButton.disabled = kind === "signing_in";
    ui.loginError.textContent = signedIn ? "" : (vm.error ?? "");

    ui.me.textContent = vm.me?.name ?? "";
    ui.status.textContent = statusText(vm);
    ui.status.className = kind;

    ui.channels.replaceChildren(
      ...vm.channels.map((channel) => {
        const item = document.createElement("li");
        const label = `# ${channel.name}`;
        const select = button(label, () => send({ type: "select_channel", channel: channel.id }));
        if (channel.selected) select.setAttribute("aria-current", "true");
        if (channel.unread > 0) select.append(span("unread", String(channel.unread)));
        item.append(select);
        return item;
      }),
    );

    const selected = vm.channels.find((channel) => channel.selected);
    ui.title.textContent = selected ? `# ${selected.name}` : "";
    ui.loading.hidden = !vm.loading;
    ui.older.hidden = !vm.has_older;
    ui.newest.hidden = !vm.has_newer;
    ui.error.hidden = !vm.error;
    ui.error.querySelector("span")!.textContent = vm.error ?? "";

    // Overwrite the field only when the core replaced the draft, so echoes of
    // typing never move the cursor.
    if (vm.draft_revision !== previous?.draft_revision) ui.draft.value = vm.draft;

    renderMessages(vm, vm.selected_channel !== previous?.selected_channel);

    if (screenChanged) (signedIn ? ui.draft : ui.username).focus();
  }

  app.subscribe((json: string) => render(JSON.parse(json) as ViewModel));

  ui.loginForm.addEventListener("submit", (event) => {
    event.preventDefault();
    send({ type: "login", username: ui.username.value });
  });
  ui.composer.addEventListener("submit", (event) => {
    event.preventDefault();
    const channel = current?.selected_channel;
    if (channel != null) send({ type: "send_message", channel, text: ui.draft.value });
  });
  ui.draft.addEventListener("input", () => send({ type: "set_draft", text: ui.draft.value }));
  ui.logout.addEventListener("click", () => send({ type: "logout" }));
  ui.older.addEventListener("click", () => send({ type: "load_older" }));
  ui.newest.addEventListener("click", () => send({ type: "set_window", skip_newest: 0, limit: 50 }));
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
  document.body.textContent = `The app could not start: ${String(error)}`;
});
