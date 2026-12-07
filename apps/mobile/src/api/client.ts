// REST client for the Rust server. Types mirror apps/server/src/protocol.

import { Platform } from 'react-native';

import type { RecipeAddition } from '../features/recipeComplete';
import type { RecipeFields } from '../features/recipes';
import type { HttpRequest, Space } from '../offline/collection';

export const PROTOCOL_VERSION = 3;

export interface User {
  id: number;
  name: string;
}

export interface LoginResponse {
  token: string;
  user: User;
  is_admin: boolean;
}

export interface SessionResponse {
  user: User;
  is_admin: boolean;
}

export type Role = 'owner' | 'member';

export interface Member {
  id: number;
  name: string;
  role: Role;
  /** Absent before one is chosen, and from older servers. */
  first_name?: string | null;
  /** Changes with every new picture; absent without one. */
  picture?: number | null;
}

export interface Household {
  id: number;
  name: string;
  role: Role;
  members?: Member[];
}

export interface Invite {
  id: number;
  created_at_ms: number;
  expires_at_ms: number;
}

export interface HouseholdDetails {
  household: Household;
  members: Member[];
  invites: Invite[];
}

export interface InvitePreview {
  household: string;
  invited_by: string;
  registration_open: boolean;
}

export interface Profile {
  handle?: string | null;
  first_name?: string | null;
  middle_name?: string | null;
  surname?: string | null;
  birthday?: string | null;
  language?: string | null;
  format_locale?: string | null;
  currency?: string | null;
  first_weekday?: string | null;
  unit_system?: string | null;
  picture?: number | null;
}

export type ProfileUpdate = Omit<Profile, 'picture'>;

export interface ServerSettings {
  registration: 'open' | 'invite';
}

export type SecretStatus = 'not_set' | 'set' | 'unreadable';

/** What the server says about a secret setting. It never holds the value. */
export interface SecretState {
  name: string;
  status: SecretStatus;
}

export interface SecretsResponse {
  key_configured: boolean;
  secrets: SecretState[];
}

export type AiJob = 'parsing' | 'vision' | 'transcription';
/** Where an AI job's requests go. The server's list can grow; unknown values are shown as they are. */
export type AiProvider = 'none' | 'openrouter' | 'custom';

export interface AiJobSettings {
  provider: AiProvider;
  base_url?: string | null;
  model?: string | null;
}

export interface AiJobState {
  job: AiJob;
  settings: AiJobSettings;
  /** Whether the job's key is stored. The key itself is never sent. */
  key: SecretStatus;
  ready: boolean;
}

export interface AiPreset {
  provider: AiProvider;
  base_url?: string | null;
  model?: string | null;
  needs_key: boolean;
}

export interface AiSettingsResponse {
  key_configured: boolean;
  presets: AiPreset[];
  jobs: AiJobState[];
}

export type ImportStatus = 'queued' | 'running' | 'done' | 'failed';
export type ImportStep = 'queued' | 'fetching' | 'reading' | 'downloading' | 'transcribing' | 'asking_ai' | 'done';
export type ImportFailure =
  | 'invalid_url'
  | 'address_not_allowed'
  | 'fetch_failed'
  | 'blocked'
  | 'too_large'
  | 'timed_out'
  | 'not_a_page'
  | 'ai_not_set_up'
  | 'no_recipe'
  | 'ai_failed'
  | 'unsupported_video'
  | 'video_unavailable'
  | 'video_too_long'
  | 'video_failed'
  | 'video_tools_missing'
  | 'images_not_supported'
  | 'nothing_readable'
  | 'interrupted';

export interface ImportJob {
  id: number;
  kind: 'recipe_url' | 'recipe_text' | 'recipe_photo' | 'recipe_video';
  status: ImportStatus;
  step: ImportStep;
  failure?: ImportFailure | null;
  draft?: { recipe: RecipeFields; ai_used: boolean } | null;
}

/** Machine-readable codes of REST error bodies (`ErrorCode` in the protocol). */
export type ErrorCode = string;

export class ApiError extends Error {
  constructor(
    readonly status: number,
    readonly code: ErrorCode,
    message: string,
  ) {
    super(message);
  }
}

/** The Android emulator reaches the host machine at 10.0.2.2, not localhost. */
const defaultUrl = Platform.OS === 'android' ? 'http://10.0.2.2:8080' : 'http://localhost:8080';

// A web build served by the proxy of compose.yaml asks its own origin; the
// development server of the web app asks the local server.
const webUrl = __DEV__ || typeof window === 'undefined' ? defaultUrl : window.location.origin;

export const baseUrl: string = process.env.EXPO_PUBLIC_API_URL ?? (Platform.OS === 'web' ? webUrl : defaultUrl);

let token: string | null = null;

/** The token every later request carries; null signs the client out. */
export function setToken(value: string | null): void {
  token = value;
}

const authHeaders = (): Record<string, string> => (token ? { authorization: `Bearer ${token}` } : {});

/** The answer of a request that did not succeed, as an error. */
async function failure(response: Response): Promise<ApiError> {
  let code: ErrorCode = 'unknown';
  let message = response.statusText;
  try {
    const error = (await response.json()) as { code?: ErrorCode; message?: string };
    code = error.code ?? code;
    message = error.message ?? message;
  } catch {
    // The body was not an error body; keep the status text.
  }
  return new ApiError(response.status, code, message);
}

async function call(path: string, init: { method: string; headers?: Record<string, string>; body?: BodyInit }): Promise<Response> {
  let response: Response;
  try {
    response = await fetch(`${baseUrl}${path}`, {
      method: init.method,
      headers: { ...init.headers, ...authHeaders() },
      body: init.body,
    });
  } catch {
    throw new ApiError(0, 'unknown', 'network');
  }
  if (!response.ok) throw await failure(response);
  return response;
}

export async function request<T>(method: string, path: string, body?: unknown): Promise<T> {
  const response = await call(path, {
    method,
    headers: body === undefined ? {} : { 'content-type': 'application/json' },
    body: body === undefined ? undefined : JSON.stringify(body),
  });
  const text = await response.text();
  return (text ? JSON.parse(text) : undefined) as T;
}

/** Sends `file` as the body of a request, with its type as the content type. */
export async function upload<T>(path: string, file: Blob, contentType: string): Promise<T> {
  const response = await call(path, { method: 'POST', headers: { 'content-type': contentType }, body: file });
  return (await response.json()) as T;
}

/** The bytes of a file the server holds. */
export async function download(path: string): Promise<Blob> {
  return (await call(path, { method: 'GET' })).blob();
}

/** The address and headers with which a native download asks for a file. */
export const downloadTarget = (path: string) => ({ url: `${baseUrl}${path}`, headers: authHeaders() });

/** Sends a request a collection made. */
export const send = <T>(r: HttpRequest): Promise<T> => request<T>(r.method, r.path, r.body);

export const api = {
  login: (email: string, password: string) =>
    request<LoginResponse>('POST', '/api/login', { email, password }),
  register: (email: string, password: string, invite?: string) =>
    request<LoginResponse>('POST', '/api/register', { email, password, invite }),
  session: () => request<SessionResponse>('GET', `/api/session?version=${PROTOCOL_VERSION}`),
  logout: () => request<unknown>('POST', '/api/logout'),
  changePassword: (current_password: string, new_password: string) =>
    request<unknown>('POST', '/api/password', { current_password, new_password }),

  profile: () => request<Profile>('GET', '/api/profile'),
  updateProfile: (update: ProfileUpdate) => request<Profile>('POST', '/api/profile', update),
  picture: () => request<{ data: string }>('GET', '/api/profile/picture'),
  setPicture: (data: string) => request<Profile>('PUT', '/api/profile/picture', { data }),
  /** The picture of oneself or of someone who shares a household. */
  memberPicture: (user: number) => request<{ data: string }>('GET', `/api/users/${user}/picture`),
  removePicture: () => request<Profile>('DELETE', '/api/profile/picture'),

  households: () => request<{ households: Household[] }>('GET', '/api/households'),
  createHousehold: (name: string) => request<Household>('POST', '/api/households', { name }),
  household: (id: number) => request<HouseholdDetails>('GET', `/api/households/${id}`),
  removeMember: (household: number, user: number) =>
    request<unknown>('DELETE', `/api/households/${household}/members/${user}`),
  createHouseholdInvite: (household: number) =>
    request<{ token: string; invite: Invite }>('POST', `/api/households/${household}/invites`, {}),
  cancelHouseholdInvite: (household: number, invite: number) =>
    request<unknown>('DELETE', `/api/households/${household}/invites/${invite}`),
  previewHouseholdInvite: (inviteToken: string) =>
    request<InvitePreview>('POST', '/api/household-invite', { token: inviteToken }),
  acceptHouseholdInvite: (inviteToken: string) =>
    request<Household>('POST', '/api/household-invite/accept', { token: inviteToken }),

  settings: () => request<ServerSettings>('GET', '/api/admin/settings'),
  updateSettings: (settings: ServerSettings) =>
    request<ServerSettings>('PUT', '/api/admin/settings', settings),
  secrets: () => request<SecretsResponse>('GET', '/api/admin/secrets'),
  replaceSecret: (name: string, value: string) =>
    request<SecretState>('PUT', `/api/admin/secrets/${name}`, { action: 'replace', value }),
  clearSecret: (name: string) => request<SecretState>('PUT', `/api/admin/secrets/${name}`, { action: 'clear' }),
  aiSettings: () => request<AiSettingsResponse>('GET', '/api/admin/ai'),
  updateAi: (job: AiJob, settings: AiJobSettings) => request<AiJobState>('PUT', `/api/admin/ai/${job}`, settings),
  startImport: (url: string, language: string) =>
    request<ImportJob>('POST', '/api/imports', { kind: 'recipe_url', url, language }),
  /** Saves the receipt of a photo (a document) and has an AI read it; the receipt arrives with the next sync. */
  readReceipt: (space: Space, photo: number, key: string, language: string) =>
    request<unknown>('POST', '/api/receipts/read', { key, space, photo, language }),
  completeRecipe: (recipe: RecipeFields, message: string, language: string) =>
    request<RecipeAddition>('POST', '/api/recipes/complete', { recipe, message, language }),
  startVideoImport: (url: string, language: string) =>
    request<ImportJob>('POST', '/api/imports', { kind: 'recipe_video', url, language }),
  startTextImport: (text: string, language: string) =>
    request<ImportJob>('POST', '/api/imports', { kind: 'recipe_text', text, language }),
  startPhotoImport: (photo: Blob, contentType: string, language: string) =>
    upload<ImportJob>(`/api/imports/photo?language=${encodeURIComponent(language)}`, photo, contentType),
  importJob: (id: number) => request<ImportJob>('GET', `/api/imports/${id}`),
  invites: () => request<{ invites: Invite[] }>('GET', '/api/admin/invites'),
  createInvite: (valid_days?: number) =>
    request<{ token: string; invite: Invite }>('POST', '/api/admin/invites', { valid_days }),
  cancelInvite: (id: number) => request<unknown>('DELETE', `/api/admin/invites/${id}`),
};
