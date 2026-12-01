// Drawing the app shell: icons, layout, navigation, appearance and texts.
// State comes from the core; the only state kept here belongs to the
// component examples. Every text comes from the core's catalogs.

import { Texts, languageName, languages } from "./pkg/ffi_web.js";
import { icons, size } from "./generated/tokens";
import type { Destination, Event, Language, ViewModel } from "./types";

// Catalog keys of the screen titles.
const titles: Record<Destination, string> = {
  today: "area-today",
  kitchen: "area-kitchen",
  money: "area-money",
  home: "area-home",
  settings: "screen-settings",
  components: "screen-components",
  admin: "screen-admin",
};

// The first day of the example week strip.
const exampleWeek = { year: 2026, month: 11, day: 30 };

let texts: Texts | undefined;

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

function exampleControls() {
  for (const group of all("[data-single]")) {
    group.addEventListener("click", (event) => {
      const chosen = (event.target as Element).closest("button");
      if (!chosen) return;
      for (const button of group.querySelectorAll("button")) {
        button.setAttribute("aria-pressed", String(button === chosen));
      }
    });
  }
  for (const row of all(".check")) {
    row.addEventListener("click", () => {
      row.setAttribute("aria-checked", String(row.getAttribute("aria-checked") !== "true"));
    });
  }
  const hint = document.getElementById("hint");
  document.getElementById("hint-dismiss")?.addEventListener("click", () => {
    if (hint) hint.hidden = true;
    document.getElementById("heading")?.focus();
  });
}

// The language picker: following the device, then each language in its own
// name and marked as that language, so that screen readers pronounce it.
function languageChoices(send: (event: Event) => void) {
  const group = document.getElementById("languages")!;
  const choices: [Language | null, string | null][] = [[null, null]];
  for (const code of languages()) choices.push([code as Language, languageName(code)]);
  for (const [language, name] of choices) {
    const button = document.createElement("button");
    button.type = "button";
    button.dataset.language = language ?? "system";
    if (language && name) {
      button.lang = language;
      button.textContent = name;
    } else {
      button.dataset.i18n = "language-device";
    }
    button.addEventListener("click", () => send({ type: "choose_language", language }));
    group.append(button);
  }
}

// Labels of the component examples that hold numbers, amounts or dates.
function drawExamples(t: Texts) {
  const put = (id: string, value: string) => {
    document.getElementById(id)!.textContent = value;
  };
  put("oat-milk-amount", t.format("quantity-litres", JSON.stringify({ amount: 2 })));
  put("lemons-amount", t.number(4));
  const spent = t.format(
    "meter-spent",
    JSON.stringify({ spent: t.amount(28600, "EUR"), budget: t.amount(45000, "EUR") }),
  );
  put("meter-text", spent);
  document.getElementById("meter")!.setAttribute("aria-valuetext", spent);
  put("amount-error-text", t.format("error-not-a-number", JSON.stringify({ example: t.number(12.5, 2) })));
  put("token-count", t.number(6));
  put("token-unit", t.format("token-weeks", JSON.stringify({ count: 6 })));
  (document.getElementById("recipe-name") as HTMLInputElement).value = t.get("example-recipe");

  const week = document.getElementById("week")!;
  const chosen = Math.max(0, Array.from(week.children).findIndex((b) => b.getAttribute("aria-pressed") === "true"));
  const days = JSON.parse(t.week(exampleWeek.year, exampleWeek.month, exampleWeek.day)) as {
    weekday: string;
    number: string;
    name: string;
  }[];
  week.replaceChildren(
    ...days.map((day, index) => {
      const button = document.createElement("button");
      button.type = "button";
      button.setAttribute("aria-pressed", String(index === chosen));
      button.setAttribute("aria-label", day.name);
      const weekday = document.createElement("span");
      weekday.textContent = day.weekday;
      const number = document.createElement("b");
      number.textContent = day.number;
      button.append(weekday, number);
      return button;
    }),
  );
}

// Puts every text of the page into the view model's language.
function drawTexts(language: Language) {
  texts?.free();
  const t = new Texts(language);
  texts = t;
  document.documentElement.lang = language;
  for (const element of all("[data-i18n]")) element.textContent = t.get(element.dataset.i18n!);
  for (const element of all("[data-i18n-label]")) {
    element.setAttribute("aria-label", t.get(element.dataset.i18nLabel!));
  }
  drawExamples(t);
}

/** A text of the current language, for the shell's own labels. */
export function text(key: string): string {
  return texts?.get(key) ?? "";
}

export function setUpShell(send: (event: Event) => void) {
  drawIcons();
  followWidth();
  exampleControls();
  languageChoices(send);
  for (const button of all("[data-to]")) {
    button.addEventListener("click", () =>
      send({ type: "navigate", to: button.dataset.to as Destination }),
    );
  }
  for (const button of all("[data-appearance]")) {
    button.addEventListener("click", () => {
      const appearance = button.dataset.appearance as ViewModel["appearance"];
      send({ type: "set_appearance", appearance });
    });
  }
}

export function drawShell(vm: ViewModel, previous: ViewModel | undefined) {
  if (vm.language !== texts?.language()) drawTexts(vm.language);
  for (const button of all("[data-language]")) {
    const chosen = vm.chosen_language ?? "system";
    button.setAttribute("aria-pressed", String(button.dataset.language === chosen));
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
  for (const button of all("#sidebar [data-to], #tabbar [data-to]")) {
    if (button.dataset.to === vm.destination) button.setAttribute("aria-current", "page");
    else button.removeAttribute("aria-current");
  }

  const heading = document.getElementById("heading")!;
  heading.textContent = text(titles[vm.destination]);
  const phone = document.body.dataset.layout === "phone";
  heading.className = areas.includes(vm.destination)
    ? phone
      ? "text-display-phone"
      : "text-display"
    : "text-title";
  document.getElementById("back")!.hidden = vm.destination !== "components";

  // A control that opened this screen may be gone now; keep the keyboard here.
  if (previous && previous.destination !== vm.destination) {
    const active = document.activeElement as HTMLElement | null;
    if (!active || active === document.body || active.offsetParent === null) heading.focus();
  }
}
