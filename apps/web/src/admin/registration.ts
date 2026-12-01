// Who may create an account.

import { text } from "../shell";
import type { AdminView, Event, RegistrationMode } from "../types";

const choices = () => document.querySelectorAll<HTMLButtonElement>("[data-registration]");

export function setUpRegistration(send: (event: Event) => void) {
  for (const button of choices()) {
    button.addEventListener("click", () => {
      const registration = button.dataset.registration as RegistrationMode;
      send({ type: "set_registration", registration });
    });
  }
}

function state({ registration, loading, saving }: AdminView): string {
  if (saving) return text("admin-registration-saving");
  if (registration === "open") return text("admin-registration-now-open");
  if (registration === "invite") return text("admin-registration-now-invite");
  return text(loading ? "admin-registration-loading" : "admin-registration-unknown");
}

export function drawRegistration(admin: AdminView) {
  for (const button of choices()) {
    button.setAttribute("aria-pressed", String(button.dataset.registration === admin.registration));
    // Not `disabled`, which would drop the keyboard focus while saving.
    button.setAttribute("aria-disabled", String(admin.saving || !admin.registration));
  }
  const line = document.getElementById("registration-state")!;
  // Written only on a change, so that screen readers announce it once.
  const now = state(admin);
  if (line.textContent !== now) line.textContent = now;
}
