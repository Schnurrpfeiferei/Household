// A card for invite links: creating them, and the ones still open. The admin
// page uses it for server invites and the household page for its own, each
// with its elements' ids behind a prefix.

import { text } from "./shell";
import type { InvitesView } from "./types";

export interface InviteActions {
  create: (validDays: number) => void;
  cancel: (id: number) => void;
  dismiss: () => void;
}

function put(element: HTMLElement, value: string) {
  if (element.textContent !== value) element.textContent = value;
}

/** Sets up the card once, and returns what draws it. */
export function inviteCard(prefix: string, actions: InviteActions) {
  const byId = <T extends HTMLElement = HTMLElement>(id: string) =>
    document.getElementById(prefix + id) as T;
  // What was drawn last, so that the page is only touched on a change: it keeps
  // the keyboard focus and the chosen time, and screen readers hear news once.
  let drawnList = "";
  let drawnChoices = "";

  const link = byId<HTMLInputElement>("new-invite-link");
  byId("invite-form").addEventListener("submit", (event) => {
    event.preventDefault();
    actions.create(Number(byId<HTMLSelectElement>("invite-days").value));
  });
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
    actions.dismiss();
    byId("invite-days").focus();
  });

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
    const active = document.activeElement as HTMLElement | null;
    const focused = rows.contains(active) ? active?.dataset.invite : undefined;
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
        button.addEventListener("click", () => actions.cancel(invite.id));
        row.append(when, button);
        return row;
      }),
    );
    if (focused) {
      const again = rows.querySelector<HTMLElement>(`[data-invite="${focused}"]`);
      (again ?? byId("open-invites")).focus();
    }
  }

  /** `url` is the whole address of the link just created, or empty. */
  return (invites: InvitesView, url: string) => {
    drawChoices(invites.validity);
    const create = byId("invite-create");
    put(create, text(invites.creating ? "admin-invite-creating" : "admin-invite-create"));
    create.setAttribute("aria-disabled", String(invites.creating));

    if (link.value !== url) {
      link.value = url;
      byId("copy-state").textContent = "";
    }
    byId("new-invite").hidden = !url;

    const { list, loading } = invites;
    let state = "";
    if (!list) state = text(loading ? "admin-invites-loading" : "admin-invites-unknown");
    else if (list.length === 0) state = text("admin-invites-none");
    put(byId("invites-state"), state);
    drawList(list ?? [], invites.cancelling);
  };
}
