// REST client for the Rust server. Types mirror crates/protocol/src/rest.rs.

import { Platform } from 'react-native';

import type { CreateItem, Item, ItemFields, ItemsResponse } from '../inventory/store';

export const PROTOCOL_VERSION = 2;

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

/** Machine-readable codes of REST error bodies (`ErrorCode` in the protocol). */
export type ErrorCode =
  | 'unauthorized'
  | 'version_mismatch'
  | 'invalid_credentials'
  | 'registration_closed'
  | 'email_taken'
  | 'invalid_email'
  | 'weak_password'
  | 'rate_limited'
  | 'internal'
  | 'unknown';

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
const defaultUrl =
  Platform.OS === 'android' ? 'http://10.0.2.2:8080' : 'http://localhost:8080';

export const baseUrl: string = process.env.EXPO_PUBLIC_API_URL ?? defaultUrl;

async function request<T>(
  method: string,
  path: string,
  body?: unknown,
  token?: string,
): Promise<T> {
  let response: Response;
  try {
    response = await fetch(`${baseUrl}${path}`, {
      method,
      headers: {
        ...(body === undefined ? {} : { 'content-type': 'application/json' }),
        ...(token ? { authorization: `Bearer ${token}` } : {}),
      },
      body: body === undefined ? undefined : JSON.stringify(body),
    });
  } catch {
    throw new ApiError(0, 'unknown', 'network');
  }
  if (!response.ok) {
    let code: ErrorCode = 'unknown';
    let message = response.statusText;
    try {
      const error = (await response.json()) as { code?: ErrorCode; message?: string };
      code = error.code ?? code;
      message = error.message ?? message;
    } catch {
      // The body was not an error body; keep the status text.
    }
    throw new ApiError(response.status, code, message);
  }
  return (await response.json()) as T;
}

export interface Household {
  id: number;
  name: string;
  role: 'owner' | 'member';
}

export const api = {
  login: (email: string, password: string) =>
    request<LoginResponse>('POST', '/api/login', { email, password }),
  register: (email: string, password: string, invite?: string) =>
    request<LoginResponse>('POST', '/api/register', { email, password, invite }),
  session: (token: string) =>
    request<SessionResponse>('GET', `/api/session?version=${PROTOCOL_VERSION}`, undefined, token),
  logout: (token: string) => request<unknown>('POST', '/api/logout', undefined, token),
  households: (token: string) =>
    request<{ households: Household[] }>('GET', '/api/households', undefined, token),
  items: (token: string, since: number) =>
    request<ItemsResponse>('GET', `/api/items?since=${since}`, undefined, token),
  createItem: (token: string, create: CreateItem) =>
    request<Item>('POST', '/api/items', create, token),
  updateItem: (token: string, id: number, fields: ItemFields) =>
    request<Item>('PUT', `/api/items/${id}`, fields, token),
  deleteItem: (token: string, id: number) =>
    request<Item>('DELETE', `/api/items/${id}`, undefined, token),
};
