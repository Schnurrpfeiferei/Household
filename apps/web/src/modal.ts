// Dialogs for creating, editing and confirming. They use the browser's modal
// dialog, which keeps the keyboard focus inside, closes on Escape and gives
// the focus back to the control that opened it.

const byId = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;

export function openModal(dialog: HTMLDialogElement) {
  if (!dialog.open) dialog.showModal();
}

export function closeModal(dialog: HTMLDialogElement) {
  if (dialog.open) dialog.close();
}

// `onClose` runs however the dialog closes: Escape, Cancel or `closeModal`.
export function setUpModal(dialog: HTMLDialogElement, onClose: () => void = () => {}) {
  dialog.addEventListener("close", onClose);
  dialog.addEventListener("click", (event) => {
    if ((event.target as Element).closest("[data-close]")) closeModal(dialog);
  });
}

// The core's message about a refused change is shown in the open dialog too,
// because everything behind it is out of reach.
export function drawModalErrors(message: string | null) {
  for (const line of document.querySelectorAll<HTMLElement>("[data-modal-error]")) {
    line.hidden = !message;
    const span = line.querySelector("span");
    if (span && span.textContent !== (message ?? "")) span.textContent = message ?? "";
  }
}

// Asks before something is deleted. Nothing happens until it is confirmed.
export function confirmModal(title: string, onConfirm: () => void) {
  const dialog = byId<HTMLDialogElement>("confirm-dialog");
  byId("confirm-title").textContent = title;
  const yes = byId<HTMLButtonElement>("confirm-yes");
  yes.onclick = () => {
    closeModal(dialog);
    onConfirm();
  };
  openModal(dialog);
}

export function setUpConfirm() {
  setUpModal(byId<HTMLDialogElement>("confirm-dialog"));
}
