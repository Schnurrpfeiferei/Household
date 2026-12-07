// The phone's share sheet: another app shares a link or text to this one, and
// the link waits for the recipe import (`features/sharedLink`).

import { useShareIntent } from 'expo-share-intent';
import { useEffect } from 'react';

import { offerLink } from '../features/sharedLink';

export function useShareToApp(): void {
  const { hasShareIntent, shareIntent, resetShareIntent } = useShareIntent();
  useEffect(() => {
    if (!hasShareIntent) return;
    offerLink(shareIntent.webUrl ?? shareIntent.text);
    resetShareIntent();
  }, [hasShareIntent, shareIntent, resetShareIntent]);
}
