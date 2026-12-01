// The admin page, which only the web app has. Each section is a card in
// index.html with a file here that sets it up and draws it. The server checks
// every request, so showing or hiding things here grants nothing.

import type { Event, ViewModel } from "../types";
import { drawInvites, setUpInvites } from "./invites";
import { drawRegistration, setUpRegistration } from "./registration";

export function setUpAdmin(send: (event: Event) => void) {
  setUpRegistration(send);
  setUpInvites(send);
}

export function drawAdmin(vm: ViewModel) {
  for (const entry of document.querySelectorAll<HTMLElement>("[data-admin-entry]")) {
    entry.hidden = !vm.admin;
  }
  if (!vm.admin) return;
  drawRegistration(vm.admin);
  drawInvites(vm.admin.invites);
}
