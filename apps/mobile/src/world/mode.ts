// How the world is drawn (#253): full, battery saver (30 fps, fewer pixels) or calm (nothing moves on its own).
// Chosen in Settings > Appearance and kept on the device, so the world itself has no switch.
import AsyncStorage from '@react-native-async-storage/async-storage';
import { useEffect, useState } from 'react';

export type WorldMode = 'full' | 'saver' | 'calm';
const KEY = 'world-mode';

export const parseMode = (value: string | null): WorldMode => (value === 'saver' || value === 'calm' ? value : 'full');

/** The chosen drawing mode and a setter that keeps it on the device. */
export function useWorldMode(): [WorldMode, (mode: WorldMode) => void] {
  const [mode, setMode] = useState<WorldMode>('full');
  useEffect(() => {
    void AsyncStorage.getItem(KEY).then((m) => setMode(parseMode(m)));
  }, []);
  const choose = (m: WorldMode) => {
    setMode(m);
    void AsyncStorage.setItem(KEY, m);
  };
  return [mode, choose];
}
