// The 3D avatar preview lives at /avatar-preview on the web, outside the app: no
// sign-in and no server. It is loaded only when asked for, so the app's own
// bundle does not carry three.js.

import { createElement, lazy, Suspense, type ComponentType } from 'react';

const PATH = '/avatar-preview';

/** What to start instead of the app, or null to start the app. */
export function previewRoot(): ComponentType | null {
  if (typeof window === 'undefined' || window.location.pathname.replace(/\/$/, '') !== PATH) return null;
  const Preview = lazy(() => import('./AvatarPreview'));
  return function PreviewRoot() {
    return createElement(Suspense, { fallback: null }, createElement(Preview));
  };
}
