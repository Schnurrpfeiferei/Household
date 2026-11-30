// Drawing the app shell: icons, layout, navigation and appearance. State comes
// from the core; the only state kept here belongs to the component examples.

import { icons, size } from "./generated/tokens";
import type { Destination, Event, ViewModel } from "./types";

const titles: Record<Destination, string> = {
  today: "Today",
  kitchen: "Kitchen",
  money: "Money",
  home: "Home",
  settings: "Settings",
  components: "Design components",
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

export function setUpShell(send: (event: Event) => void) {
  drawIcons();
  followWidth();
  exampleControls();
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
  heading.textContent = titles[vm.destination];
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
