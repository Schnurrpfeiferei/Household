// Invite links: creating them, and the ones still open.

import { text } from "../shell";
import type { Event, InvitesView } from "../types";

const byId = <T extends HTMLElement = HTMLElement>(id: string) => document.getElementById(id) as T;

let send: (event: Event) => void;
// What was drawn last, so that the page is only touched on a change: it keeps
// the keyboard focus and the chosen time, and screen readers hear news once.
let drawnList = "";
let drawnChoices = "";

export function setUpInvites(dispatch: (event: Event) => void) {
  send = dispatch;
  byId("invite-form").addEventListener("submit", (event) => {
    event.preventDefault();
    send({ type: "create_invite", valid_days: Number(byId<HTMLSelectElement>("invite-days").value) });
  });
  const link = byId<HTMLInputElement>("new-invite-link");
  byId("copy-invite").addEventListener("click", async () => {
    try {
      // The clipboard is missing on pages served without HTTPS.
      await navigator.clipboard.writeText(link.value);
      byId("copy-state").textContent = text("admin-invite-copied");
    } catch {
      link.select();
      byId("copy-state").textContent = text("admin-invite-copy-failed");
    }
  });
  byId("dismiss-invite").addEventListener("click", () => {
    send({ type: "dismiss_invite_link" });
    byId("invite-days").focus();
  });
}

function put(element: HTMLElement, value: string) {
  if (element.textContent !== value) element.textContent = value;
}

function drawChoices(validity: InvitesView["validity"]) {
  const wanted = JSON.stringify(validity);
  if (wanted === drawnChoices) return;
  drawnChoices = wanted;
  const select = byId<HTMLSelectElement>("invite-days");
  const chosen = select.value;
  select.replaceChildren(
    ...validity.map(({ days, label, is_default }) => new Option(label, String(days), is_default, is_default)),
  );
  if (chosen) select.value = chosen;
}

function drawList(list: NonNullable<InvitesView["list"]>, cancelling: number | null) {
  const wanted = JSON.stringify([list, cancelling, text("admin-invite-cancel")]);
  if (wanted === drawnList) return;
  drawnList = wanted;
  const rows = byId("invite-list");
  const focused = (document.activeElement as HTMLElement | null)?.dataset.invite;
  rows.replaceChildren(
    ...list.map((invite) => {
      const row = document.createElement("li");
      const when = document.createElement("div");
      for (const line of [invite.created, invite.expires]) {
        const span = document.createElement("span");
        span.textContent = line;
        when.append(span);
      }
      const button = document.createElement("button");
      button.type = "button";
      button.className = "btn quiet small";
      button.dataset.invite = String(invite.id);
      const busy = cancelling === invite.id;
      button.textContent = text(busy ? "admin-invite-cancelling" : "admin-invite-cancel");
      if (!busy) button.setAttribute("aria-label", invite.cancel_label);
      // Not `disabled`, which would drop the keyboard focus.
      button.setAttribute("aria-disabled", String(cancelling !== null));
      button.addEventListener("click", () => send({ type: "cancel_invite", id: invite.id }));
      row.append(when, button);
      return row;
    }),
  );
  if (focused) {
    const again = rows.querySelector<HTMLElement>(`[data-invite="${focused}"]`);
    (again ?? byId("open-invites")).focus();
  }
}

export function drawInvites(invites: InvitesView) {
  drawChoices(invites.validity);
  const create = byId("invite-create");
  put(create, text(invites.creating ? "admin-invite-creating" : "admin-invite-create"));
  create.setAttribute("aria-disabled", String(invites.creating));

  const link = byId<HTMLInputElement>("new-invite-link");
  // The link points at this web app, wherever it is served from.
  const value = invites.new_link ? window.location.origin + invites.new_link : "";
  if (link.value !== value) {
    link.value = value;
    byId("copy-state").textContent = "";
  }
  byId("new-invite").hidden = !value;

  const { list, loading } = invites;
  let state = "";
  if (!list) state = text(loading ? "admin-invites-loading" : "admin-invites-unknown");
  else if (list.length === 0) state = text("admin-invites-none");
  put(byId("invites-state"), state);
  drawList(list ?? [], invites.cancelling);
}
