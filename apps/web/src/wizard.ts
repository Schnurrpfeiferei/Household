// The wizard after the first sign-in. The core decides the step; this shows
// it and forwards the buttons.

import { playMascot } from "./mascot";
import { details } from "./profile";
import { format, text } from "./shell";
import type { Event, OnboardingStep, ViewModel } from "./types";

const steps = () => document.querySelectorAll<HTMLFormElement>("#wizard [data-step]");

// The steps whose Continue saves what was entered.
const SAVING: OnboardingStep[] = ["handle", "name", "birthday"];

export function setUpWizard(send: (event: Event) => void) {
  for (const form of steps()) {
    const step = form.dataset.step as OnboardingStep;
    form.addEventListener("submit", (event) => {
      event.preventDefault();
      send(SAVING.includes(step) ? details(form) : { type: "onboarding_next" });
    });
    form.querySelector("[data-back]")?.addEventListener("click", () => send({ type: "onboarding_back" }));
    form.querySelector("[data-skip]")?.addEventListener("click", () => send({ type: "onboarding_skip" }));
  }
}

let shown: OnboardingStep | undefined;

export function drawWizard(vm: ViewModel) {
  const onboarding = vm.onboarding;
  if (!onboarding) {
    shown = undefined;
    return;
  }
  const { step, number, total } = onboarding;
  for (const form of steps()) form.hidden = form.dataset.step !== step;

  const progress = document.getElementById("wizard-progress")!;
  progress.hidden = number === 0;
  const label = format("onboarding-progress", { number, total });
  progress.querySelector("span")!.textContent = label;
  const meter = progress.querySelector<HTMLElement>(".meter")!;
  meter.setAttribute("aria-valuemax", String(total));
  meter.setAttribute("aria-valuenow", String(number));
  meter.setAttribute("aria-valuetext", label);
  meter.querySelector<HTMLElement>("i")!.style.width = `${(number / total) * 100}%`;

  const current = document.querySelector<HTMLElement>(`#wizard [data-step="${step}"]`)!;
  const next = current.querySelector<HTMLElement>("[data-next]")!;
  const busy = Boolean(vm.profile?.saving || (step === "picture" && vm.profile?.uploading));
  next.textContent = text(busy ? "profile-saving" : next.dataset.next!);
  next.setAttribute("aria-disabled", String(busy));
  document.getElementById("done-note")!.textContent = format("onboarding-done-note", {
    handle: vm.profile?.handle ?? "",
  });

  if (step !== shown) {
    shown = step;
    const stage = current.querySelector<HTMLElement>("[data-mascot]");
    if (stage) playMascot(stage, stage.dataset.mascot as "hello" | "done");
    current.querySelector<HTMLElement>("h1")!.focus();
  }
}
