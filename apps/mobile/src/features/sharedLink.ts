// A link another app shared to this one (#28): from the share sheet of a phone,
// as text. It waits here until the recipe import opens with it filled in.

import { useSyncExternalStore } from 'react';

import { isVideoLink, webAddress } from './recipeImport';

/** The first web address in shared text such as "Look at this https://… great", or null. */
export function linkIn(text: string | null | undefined): string | null {
  for (const word of (text ?? '').split(/\s+/)) {
    const url = webAddress(word.replace(/^[<(\[“"']+|[>)\]”"'.,;!?]+$/g, ''));
    if (url) return url;
  }
  return null;
}

/** What an imported link is: a short video of a platform, or an ordinary page. */
export const sourceOfLink = (url: string): 'video' | 'page' => (isVideoLink(url) ? 'video' : 'page');

let pending: string | null = null;
const listeners = new Set<() => void>();
const emit = () => listeners.forEach((l) => l());

/** Keeps the link in shared text, if there is one, for the import to pick up. */
export function offerLink(text: string | null | undefined): void {
  const url = linkIn(text);
  if (!url) return;
  pending = url;
  emit();
}

export const clearLink = (): void => {
  pending = null;
  emit();
};

/** The link that was shared and not yet used. */
export function useSharedLink(): string | null {
  return useSyncExternalStore(
    (listener) => {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    () => pending,
    () => null,
  );
}
