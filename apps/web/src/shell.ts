// Drawing the app shell: icons, layout, navigation, appearance and texts.
// State comes from the core. Every text comes from the core's catalogs.

import { Texts } from "./pkg/ffi_web.js";
import { icons, size } from "./generated/tokens";
import type { Destination, Event, HomeSection, Language, ViewModel } from "./types";

// Catalog keys of the screen titles.
const titles: Record<Destination, string> = {
  today: "area-today",
  kitchen: "area-kitchen",
  money: "area-money",
  home: "area-home",
  settings: "screen-settings",
  profile: "screen-profile",
  appearance: "screen-appearance",
  admin: "screen-admin",
  household: "screen-household",
  about: "screen-about",
};

// Catalog keys of what the settings menu says about each category.
const settingsNotes: Partial<Record<Destination, string>> = {
  profile: "settings-profile-note",
  appearance: "settings-appearance-note",
  household: "settings-households-note",
  admin: "settings-server-note",
  about: "settings-about-note",
};

let texts: Texts | undefined;

const sectionTitles: Record<HomeSection, string> = {
  tasks: "home-section-tasks",
  contacts: "home-section-contacts",
  inventory: "home-section-inventory",
  notes: "home-section-notes",
  routines: "home-section-routines",
  calendar: "home-section-calendar",
};

const areas: Destination[] = ["today", "kitchen", "money", "home"];

const all = <T extends Element = HTMLElement>(selector: string) =>
  Array.from(document.querySelectorAll<T & Element>(selector));

function drawIcons() {
  for (const svg of all<SVGSVGElement>("svg[data-icon]")) {
    const path = document.createElementNS("http://www.w3.org/2000/svg", "path");
    path.setAttribute("d", icons[svg.dataset.icon as keyof typeof icons]);
    svg.setAttribute("viewBox", "0 0 24 24");
    svg.setAttribute("aria-hidden", "true");
    svg.append(path);
  }
}

// The breakpoints are tokens, which CSS media queries cannot read.
function followWidth() {
  const tablet = window.matchMedia(`(min-width: ${size.tabletFrom}px)`);
  const desktop = window.matchMedia(`(min-width: ${size.desktopFrom}px)`);
  const apply = () => {
    document.body.dataset.layout = desktop.matches ? "desktop" : tablet.matches ? "tablet" : "phone";
  };
  tablet.addEventListener("change", apply);
  desktop.addEventListener("change", apply);
  apply();
}

// What the texts were drawn for.
let drawn = "";

// Puts every text of the page into the view model's language, and numbers and
// dates into its format.
function drawTexts(language: Language, formatLocale: string) {
  texts?.free();
  const t = new Texts(language, formatLocale);
  texts = t;
  document.documentElement.lang = language;
  for (const element of all("[data-i18n]")) element.textContent = t.get(element.dataset.i18n!);
  for (const element of all("[data-i18n-label]")) {
    element.setAttribute("aria-label", t.get(element.dataset.i18nLabel!));
  }
  for (const element of all("[data-i18n-optional]")) {
    const label = t.get(element.dataset.i18nOptional!);
    element.textContent = t.format("profile-optional", JSON.stringify({ label }));
  }
}

/** A text of the current language, for the shell's own labels. */
export function text(key: string): string {
  return texts?.get(key) ?? "";
}

/** A text with its placeholders filled in. */
export function format(key: string, args: Record<string, string | number>): string {
  return texts?.format(key, JSON.stringify(args)) ?? "";
}

export function setUpShell(send: (event: Event) => void) {
  drawIcons();
  followWidth();
  for (const button of all("[data-to]")) {
    button.addEventListener("click", () =>
      send({ type: "navigate", to: button.dataset.to as Destination }),
    );
  }
  document.getElementById("settings-menu")!.addEventListener("click", (event) => {
    const entry = (event.target as Element).closest<HTMLElement>("[data-to]");
    if (entry) send({ type: "navigate", to: entry.dataset.to as Destination });
  });
  document.getElementById("home-overview")!.addEventListener("click", (event) => {
    const entry = (event.target as Element).closest<HTMLElement>("[data-section]");
    if (entry) send({ type: "open_home_section", section: entry.dataset.section as HomeSection });
  });
  document.getElementById("back-home")!.addEventListener("click", () =>
    send({ type: "open_home_section", section: null }),
  );
  for (const button of all("[data-appearance]")) {
    button.addEventListener("click", () => {
      const appearance = button.dataset.appearance as ViewModel["appearance"];
      send({ type: "set_appearance", appearance });
    });
  }
}

// The Home area shows its overview, or the one page that is open.
function drawHome(vm: ViewModel, section: HomeSection | null) {
  document.getElementById("home-overview")!.hidden = section !== null;
  for (const part of all("[data-home-part]")) {
    part.hidden = part.dataset.homePart !== section;
  }
  if (section !== null) return;
  // Redrawing only on a change keeps the keyboard where it is.
  const key = `${drawn} ${JSON.stringify(vm.home_overview)}`;
  const list = document.getElementById("home-overview")!;
  if (list.dataset.drawn === key) return;
  list.dataset.drawn = key;
  list.replaceChildren(
    ...vm.home_overview.map((entry) => {
      const item = document.createElement("li");
      const button = document.createElement("button");
      button.type = "button";
      button.dataset.section = entry.section;
      const name = document.createElement("span");
      name.className = "text-item";
      name.textContent = text(sectionTitles[entry.section]);
      button.append(name);
      if (entry.count !== null) {
        const count = document.createElement("span");
        count.className = "text-meta";
        count.textContent = texts?.number(entry.count) ?? String(entry.count);
        button.append(count);
      }
      item.append(button);
      return item;
    }),
  );
}

// The settings menu lists one button per category the view model names.
function drawSettingsMenu(vm: ViewModel) {
  const list = document.getElementById("settings-menu")!;
  // Redrawing only on a change keeps the keyboard where it is.
  const key = `${drawn} ${vm.settings_menu.join(",")}`;
  if (list.dataset.drawn === key) return;
  list.dataset.drawn = key;
  list.replaceChildren(
    ...vm.settings_menu.map((to) => {
      const item = document.createElement("li");
      const button = document.createElement("button");
      button.type = "button";
      button.dataset.to = to;
      const name = document.createElement("span");
      name.className = "text-item";
      name.textContent = text(titles[to]);
      button.append(name);
      const note = settingsNotes[to];
      if (note) {
        const meta = document.createElement("span");
        meta.className = "text-meta";
        meta.textContent = text(note);
        button.append(meta);
      }
      item.append(button);
      return item;
    }),
  );
}

export function drawShell(vm: ViewModel, previous: ViewModel | undefined) {
  const wanted = `${vm.language} ${vm.format_locale}`;
  if (wanted !== drawn) {
    drawn = wanted;
    drawTexts(vm.language, vm.format_locale);
  }

  const root = document.documentElement;
  // No attribute means the stylesheet follows the device.
  if (vm.appearance === "system") delete root.dataset.theme;
  else root.dataset.theme = vm.appearance;
  for (const button of all("[data-appearance]")) {
    button.setAttribute("aria-pressed", String(button.dataset.appearance === vm.appearance));
  }

  for (const screen of all("[data-screen]")) {
    screen.hidden = screen.dataset.screen !== vm.destination;
  }
  for (const button of all("#sidebar [data-to], #dock-nav [data-to]")) {
    if (button.dataset.to === vm.destination) button.setAttribute("aria-current", "page");
    else button.removeAttribute("aria-current");
  }

  const section = vm.destination === "home" ? vm.home_section : null;
  drawHome(vm, section);

  const heading = document.getElementById("heading")!;
  heading.textContent = text(section ? sectionTitles[section] : titles[vm.destination]);
  const phone = document.body.dataset.layout === "phone";
  heading.className = areas.includes(vm.destination)
    ? phone
      ? "text-display-phone"
      : "text-display"
    : "text-title";
  // A settings category has a way back to the menu.
  document.getElementById("back")!.hidden = !vm.settings_menu.includes(vm.destination);
  drawSettingsMenu(vm);
  document.getElementById("back-home")!.hidden = section === null;

  // A control that opened this screen may be gone now; keep the keyboard here.
  if (previous && (previous.destination !== vm.destination || previous.home_section !== vm.home_section)) {
    const active = document.activeElement as HTMLElement | null;
    if (!active || active === document.body || active.offsetParent === null) heading.focus();
  }
}
