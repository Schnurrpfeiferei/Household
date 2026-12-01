// The space switcher, the household page and an opened household invite. The
// core decides what each shows; this draws it and forwards the buttons.

import { inviteCard } from "./invites";
import { playMascot } from "./mascot";
import { icons } from "./generated/tokens";
import { format, text } from "./shell";
import type { Event, HouseholdView, JoinView, MemberRow, SpaceChoice, SpacesView, ViewModel } from "./types";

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
  setUpSwitcher();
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

// The people of a space as overlapping circles with their initials. It is
// decoration: the name of the space is the label of whatever holds it.
function avatars(space: SpaceChoice) {
  const stack = document.createElement("span");
  stack.className = "avatars";
  stack.setAttribute("aria-hidden", "true");
  for (const avatar of space.avatars) {
    const chip = document.createElement("span");
    chip.className = `avatar-chip tone-${avatar.tone}`;
    chip.textContent = avatar.initials;
    stack.append(chip);
  }
  if (space.more > 0) {
    const more = document.createElement("span");
    more.className = "avatar-chip more";
    more.textContent = `+${space.more}`;
    stack.append(more);
  }
  return stack;
}

const menu = () => byId("space-list");
const trigger = () => byId<HTMLButtonElement>("space-trigger");
const items = () => [...menu().querySelectorAll<HTMLButtonElement>("button")];

function closeMenu(focus: boolean) {
  menu().hidden = true;
  trigger().setAttribute("aria-expanded", "false");
  if (focus) trigger().focus();
}

function openMenu() {
  menu().hidden = false;
  trigger().setAttribute("aria-expanded", "true");
  // The keyboard goes to the space in use.
  const current = items().find((item) => item.getAttribute("aria-checked") === "true");
  (current ?? items()[0])?.focus();
}

function setUpSwitcher() {
  trigger().addEventListener("click", () => (menu().hidden ? openMenu() : closeMenu(true)));
  // A click elsewhere closes it, and so does leaving it with Tab.
  document.addEventListener("click", (event) => {
    if (!menu().hidden && !byId("space-menu").contains(event.target as Node)) closeMenu(false);
  });
  byId("space-menu").addEventListener("focusout", (event) => {
    const next = event.relatedTarget as Node | null;
    if (!menu().hidden && next && !byId("space-menu").contains(next)) closeMenu(false);
  });
  byId("space-menu").addEventListener("keydown", (event) => {
    if (event.key === "Escape" && !menu().hidden) {
      event.preventDefault();
      closeMenu(true);
    }
    const open = !menu().hidden;
    const list = items();
    const at = list.indexOf(document.activeElement as HTMLButtonElement);
    const move = (to: number) => {
      event.preventDefault();
      list[(to + list.length) % list.length]?.focus();
    };
    if (event.key === "ArrowDown") {
      if (!open) openMenu();
      else move(at + 1);
    } else if (event.key === "ArrowUp" && open) {
      move(at - 1);
    } else if (event.key === "Home" && open) {
      move(0);
    } else if (event.key === "End" && open) {
      move(-1);
    }
  });
}

function drawSwitcher(spaces: SpacesView) {
  byId("space-menu").hidden = false;
  const current = spaces.spaces.find((space) => space.selected);
  const wanted = JSON.stringify([spaces.spaces, spaces.current, text("space-new")]);
  if (wanted === drawnSpaces) return;
  drawnSpaces = wanted;

  // The name is only for assistive technology and a hover.
  const name = format("space-current", { name: spaces.current });
  trigger().setAttribute("aria-label", name);
  trigger().title = name;
  trigger().replaceChildren(current ? avatars(current) : document.createTextNode("…"));

  const entry = (content: Node[], checked: boolean | undefined, run: () => void) => {
    const item = document.createElement("li");
    item.setAttribute("role", "none");
    const button = document.createElement("button");
    button.type = "button";
    button.setAttribute("role", checked === undefined ? "menuitem" : "menuitemradio");
    if (checked !== undefined) button.setAttribute("aria-checked", String(checked));
    button.tabIndex = -1;
    button.append(...content);
    button.addEventListener("click", () => {
      run();
      closeMenu(true);
    });
    item.append(button);
    return item;
  };
  const rows = spaces.spaces.map((space) => {
    const label = document.createElement("span");
    label.className = "name";
    label.textContent = space.name;
    return entry([label, avatars(space)], space.selected, () =>
      send({ type: "select_space", household: space.id }),
    );
  });
  const divider = document.createElement("li");
  divider.setAttribute("role", "separator");
  divider.className = "divider";
  const plus = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  plus.setAttribute("data-icon", "plus");
  plus.setAttribute("viewBox", "0 0 24 24");
  plus.setAttribute("aria-hidden", "true");
  const path = document.createElementNS("http://www.w3.org/2000/svg", "path");
  path.setAttribute("d", icons.plus);
  plus.append(path);
  const label = document.createElement("span");
  label.className = "name";
  label.textContent = text("space-new");
  const create = entry([plus, label], undefined, () => send({ type: "navigate", to: "household" }));
  create.classList.add("new");
  menu().replaceChildren(...rows, divider, create);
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
    byId("space-menu").hidden = true;
    byId<HTMLFormElement>("create-household").reset();
    byId<HTMLFormElement>("paste-invite").reset();
    return;
  }
  drawSwitcher(spaces);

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
