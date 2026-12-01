// The admin page, which only the web app has. Each section is a card in
// index.html with a file here that sets it up and draws it. The server checks
// every request, so showing or hiding things here grants nothing.

import { inviteCard } from "../invites";
import type { Event, ViewModel } from "../types";
import { drawRegistration, setUpRegistration } from "./registration";

let drawInvites: ReturnType<typeof inviteCard>;

export function setUpAdmin(send: (event: Event) => void) {
  setUpRegistration(send);
  drawInvites = inviteCard("", {
    create: (valid_days) => send({ type: "create_invite", valid_days }),
    cancel: (id) => send({ type: "cancel_invite", id }),
    dismiss: () => send({ type: "dismiss_invite_link" }),
  });
}

export function drawAdmin(vm: ViewModel) {
  for (const entry of document.querySelectorAll<HTMLElement>("[data-admin-entry]")) {
    entry.hidden = !vm.admin;
  }
  if (!vm.admin) return;
  drawRegistration(vm.admin);
  const path = vm.admin.invites.new_link;
  // The link points at this web app, wherever it is served from.
  drawInvites(vm.admin.invites, path ? window.location.origin + path : "");
}
