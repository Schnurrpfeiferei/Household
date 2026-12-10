// Where the recipe being written waits on the device while the app is closed.
import AsyncStorage from '@react-native-async-storage/async-storage';

import { readKept, type Kept } from './draft';

const KEY = 'recipe-draft';

export async function loadKept(): Promise<Kept | null> {
  try {
    return readKept(await AsyncStorage.getItem(KEY));
  } catch {
    return null;
  }
}

export function keep(kept: Kept): void {
  void AsyncStorage.setItem(KEY, JSON.stringify(kept)).catch(() => undefined);
}

export function forget(): void {
  void AsyncStorage.removeItem(KEY).catch(() => undefined);
}
