// Where the session token is kept: the device's secure store in the apps, and
// the browser's local storage on the web, which has no secure store. Local
// storage can be read by any script of the page, so the web app must not load
// code from other origins.

import * as SecureStore from 'expo-secure-store';
import { Platform } from 'react-native';

export async function readToken(key: string): Promise<string | null> {
  if (Platform.OS === 'web') return localStorage.getItem(key);
  return SecureStore.getItemAsync(key);
}

export async function saveToken(key: string, value: string): Promise<void> {
  if (Platform.OS === 'web') localStorage.setItem(key, value);
  else await SecureStore.setItemAsync(key, value);
}

export async function forgetToken(key: string): Promise<void> {
  if (Platform.OS === 'web') localStorage.removeItem(key);
  else await SecureStore.deleteItemAsync(key);
}
