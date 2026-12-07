import type { TFunction } from 'i18next';

import { ApiError } from './client';

/** The text key for each error code a screen shows on its own, rather than a generic line. */
const known: Record<string, string> = {
  invalid_credentials: 'error-sign-in-refused',
  registration_closed: 'error-registration-closed',
  email_taken: 'error-email-taken',
  invalid_email: 'error-invalid-email',
  weak_password: 'error-weak-password',
  version_mismatch: 'error-update-required',
  unauthorized: 'error-session-expired',
  handle_taken: 'error-handle-taken',
  invalid_handle: 'error-handle-rules',
  invalid_name: 'error-name-unusable',
  invalid_birthday: 'error-birthday-invalid',
  birthday_in_future: 'error-birthday-future',
  picture_too_large: 'error-picture-too-large',
  not_an_image: 'error-not-an-image',
  invite_unknown: 'error-invite-unknown',
  invite_used: 'error-invite-used',
  invite_expired: 'error-invite-expired',
  invite_cancelled: 'error-invite-cancelled',
  owner_must_stay: 'error-owner-must-stay',
  not_owner: 'error-not-owner',
  file_too_large: 'error-doc-too-large-server',
  file_type_not_allowed: 'error-doc-type',
  invalid_folder: 'error-doc-folder',
  invalid_list: 'error-shopping-list',
  invalid_meal: 'error-plan-recipe',
  invalid_range: 'plan-shopping-empty',
  secrets_key_missing: 'error-secrets-key-missing',
  ai_not_set_up: 'error-ai-not-set-up',
  ai_failed: 'error-ai-failed',
  message_too_long: 'recipes-complete-message-long',
};

/** Why a request failed, in words: the server could not be reached, or what it answered. */
export function reason(error: unknown, t: TFunction): string {
  if (error instanceof ApiError) {
    return error.status === 0 ? t('reason-unreachable') : t('reason-status', { status: error.status });
  }
  return t('reason-unreadable');
}

/** A message for a failed request: the specific one for its code, or `generic` with the reason. */
export function describe(error: unknown, t: TFunction, generic: string): string {
  if (error instanceof ApiError && known[error.code]) return t(known[error.code]);
  return t(generic, { reason: reason(error, t) });
}
