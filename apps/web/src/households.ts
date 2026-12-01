// The space switcher, the household page and an opened household invite. The
// core decides what each shows; this draws it and forwards the buttons.

import { inviteCard } from "./invites";
import { playMascot } from "./mascot";
import { text } from "./shell";
import type { Event, HouseholdView, JoinView, MemberRow, SpacesView, ViewModel } from "./types";

const byId = <T extends HTMLElement = HTMLElement>(id: string) => document.getElementById(id) as T;

let send: (event: Event) => void;
let drawInvites: ReturnType<typeof inviteCard>;
// What was drawn last, so that the page is only touched on a change.
let drawnSpaces = "";
let drawnMembers = "";
let formRevision: number | undefined;
let asked: string | undefined;

function put(element: HTMLElement, value: string) {
  if (element.textContent !== value) element.textContent = value;
}

export function setUpHouseholds(dispatch: (event: Event) => void) {
  send = dispatch;
  drawInvites = inviteCard("household-", {
    create: (valid_days) => send({ type: "create_household_invite", valid_days }),
    cancel: (id) => send({ type: "cancel_household_invite", id }),
    dismiss: () => send({ type: "dismiss_household_invite_link" }),
  });
  const select = byId<HTMLSelectElement>("space");
  select.addEventListener("change", () => {
    send({ type: "select_space", household: select.value ? Number(select.value) : null });
  });
  byId("create-household").addEventListener("submit", (event) => {
    event.preventDefault();
    send({ type: "create_household", name: byId<HTMLInputElement>("household-new-name").value });
  });
  byId("paste-invite").addEventListener("submit", (event) => {
    event.preventDefault();
    send({ type: "open_invite_link", link: byId<HTMLInputElement>("pasted-link").value });
  });
  byId("leave-household").addEventListener("click", () => send({ type: "leave_household" }));
  byId("confirm-go").addEventListener("click", () => send({ type: "confirm_household" }));
  byId("confirm-cancel").addEventListener("click", () => send({ type: "dismiss_confirm" }));
  byId("space-notice")
    .querySelector("button")!
    .addEventListener("click", () => send({ type: "dismiss_error" }));
  byId("join-accept").addEventListener("click", () => send({ type: "accept_invite" }));
  for (const button of document.querySelectorAll("[data-join-dismiss]")) {
    button.addEventListener("click", () => send({ type: "dismiss_invite" }));
  }
}

function drawSwitcher(spaces: SpacesView) {
  const select = byId<HTMLSelectElement>("space");
  const wanted = JSON.stringify(spaces.spaces);
  if (wanted !== drawnSpaces) {
    drawnSpaces = wanted;
    select.replaceChildren(
      ...spaces.spaces.map(
        ({ id, name, selected }) => new Option(name, id === null ? "" : String(id), selected, selected),
      ),
    );
  }
  // A saved space that is not listed yet selects nothing.
  const chosen = spaces.spaces.find((space) => space.selected);
  if (!chosen) select.selectedIndex = -1;
  else select.value = chosen.id === null ? "" : String(chosen.id);
}

function memberRow(member: MemberRow, removing: number | null) {
  const row = document.createElement("li");
  const who = document.createElement("div");
  const name = document.createElement("strong");
  name.textContent = member.you ? `${member.name} (${text("household-member-you")})` : member.name;
  const role = document.createElement("span");
  role.textContent = member.role;
  who.append(name, role);
  row.append(who);
  if (member.can_remove) {
    const button = document.createElement("button");
    button.type = "button";
    button.className = "btn quiet small";
    button.dataset.member = String(member.id);
    const busy = removing === member.id;
    button.textContent = text(busy ? "household-removing" : "household-remove");
    if (!busy) button.setAttribute("aria-label", member.remove_label);
    // Not `disabled`, which would drop the keyboard focus.
    button.setAttribute("aria-disabled", String(removing !== null));
    button.addEventListener("click", () => send({ type: "remove_member", user: member.id }));
    row.append(button);
  }
  return row;
}

function drawMembers(household: HouseholdView) {
  const members = household.members ?? [];
  const wanted = JSON.stringify([members, household.removing, text("household-remove")]);
  if (wanted === drawnMembers) return;
  drawnMembers = wanted;
  const rows = byId("member-list");
  const active = document.activeElement as HTMLElement | null;
  const focused = rows.contains(active) ? active?.dataset.member : undefined;
  rows.replaceChildren(...members.map((member) => memberRow(member, household.removing)));
  if (focused) {
    const again = rows.querySelector<HTMLElement>(`[data-member="${focused}"]`);
    (again ?? byId("members-heading")).focus();
  }
}

// The question before leaving or removing someone.
function drawConfirm(household: HouseholdView) {
  const confirm = household.confirm;
  byId("confirm").hidden = !confirm;
  const wanted = confirm?.title;
  if (confirm) {
    put(byId("confirm-title"), confirm.title);
    put(byId("confirm-note"), confirm.note);
    put(byId("confirm-go"), confirm.action);
  }
  // The question takes the keyboard when it appears.
  if (wanted && wanted !== asked) byId("confirm-title").focus();
  asked = wanted;
}

function drawHousehold(household: HouseholdView) {
  put(byId("household-name"), household.name);
  put(byId("household-role"), household.role);
  put(byId("members-state"), household.members ? "" : text("household-members-loading"));
  drawMembers(household);
  const leave = byId("leave-household");
  const leaving = household.removing !== null && household.members?.some((m) => m.you && m.id === household.removing);
  put(leave, text(leaving ? "household-leaving" : "household-leave"));
  leave.hidden = !household.can_leave;
  leave.setAttribute("aria-disabled", String(household.removing !== null));
  put(byId("leave-note"), household.leave_note ?? "");
  drawConfirm(household);
  byId("household-invites").hidden = !household.invites;
  if (household.invites) {
    const path = household.invites.new_link;
    // The link points at this web app, wherever it is served from.
    drawInvites(household.invites, path ? window.location.origin + path : "");
  }
}

export function drawSpaces(vm: ViewModel) {
  const spaces = vm.spaces;
  if (!spaces) {
    // The next person on this device starts with empty fields.
    formRevision = undefined;
    byId<HTMLFormElement>("create-household").reset();
    byId<HTMLFormElement>("paste-invite").reset();
    return;
  }
  drawSwitcher(spaces);
  byId("space-bar").hidden = vm.destination === "settings" || vm.destination === "profile";
  byId("manage-spaces").hidden = vm.destination === "household";
  const notice = byId("space-notice");
  notice.hidden = !spaces.notice;
  put(notice.querySelector("span")!, spaces.notice ?? "");
  if (spaces.form_revision !== formRevision) {
    formRevision = spaces.form_revision;
    byId<HTMLFormElement>("create-household").reset();
    byId<HTMLFormElement>("paste-invite").reset();
  }
  const create = byId("create-household-button");
  put(create, text(spaces.creating ? "household-creating" : "household-create"));
  create.setAttribute("aria-disabled", String(spaces.creating));
  const nameError = byId("household-name-error");
  nameError.hidden = !spaces.name_error;
  put(nameError.querySelector("span")!, spaces.name_error ?? "");
  byId("household-new-name").setAttribute("aria-invalid", String(Boolean(spaces.name_error)));

  byId("household-current").hidden = !spaces.household;
  if (spaces.household) drawHousehold(spaces.household);
  else asked = undefined;
}

// The invite shows either on its own or above the sign-in form.
let mascotShown: HTMLElement | undefined;

export function drawJoin(join: JoinView | null) {
  const own = byId("join");
  const banner = byId("join-banner");
  const asksSignIn = join?.step === "sign_in";
  banner.hidden = !asksSignIn;
  if (!join) {
    mascotShown = undefined;
    return;
  }
  const shown = asksSignIn ? banner : own;
  put(shown.querySelector<HTMLElement>("[data-join-title]")!, join.title);
  put(shown.querySelector<HTMLElement>("[data-join-note]")!, join.note);
  put(shown.querySelector<HTMLElement>("[data-join-dismiss]")!, join.dismiss_label);
  const accept = byId("join-accept");
  accept.hidden = join.step !== "offer" && join.step !== "joining";
  put(accept, text(join.step === "joining" ? "join-joining" : "join-accept"));
  accept.setAttribute("aria-disabled", String(join.step === "joining"));
  // Only phones and tablets have an app that such a link opens.
  const mobile = /Android|iPhone|iPad|iPod/.test(navigator.userAgent);
  const app = shown.querySelector<HTMLAnchorElement>("[data-join-app]")!;
  app.hidden = !mobile || !join.app_link;
  if (join.app_link) app.href = join.app_link;
  // One mascot, on whichever of the two shows.
  const stage = shown.querySelector<HTMLElement>("[data-mascot]")!;
  if (stage !== mascotShown) {
    mascotShown = stage;
    playMascot(stage, "hello");
  }
}
