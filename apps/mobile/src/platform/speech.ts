// The platform's speech recognition (Android, iOS, and the browser's on web)
// and speech output, behind two small hooks. Audio goes to the platform's own
// recogniser, never to our server.

import { ExpoSpeechRecognitionModule, useSpeechRecognitionEvent } from 'expo-speech-recognition';
import * as Speech from 'expo-speech';
import { useEffect, useRef, useState } from 'react';

import { readToken, saveToken } from '../api/tokenStore';

export type Listening = 'off' | 'listening' | 'denied' | 'unsupported' | 'error';

const KEY = 'household.voice-commands';
export const readVoicePreference = async (): Promise<boolean> => (await readToken(KEY).catch(() => null)) === 'on';
export const saveVoicePreference = (on: boolean): Promise<void> => saveToken(KEY, on ? 'on' : 'off').catch(() => undefined);

const MAX_FAILURES = 3;

/** Listens while `enabled`, hands every finished phrase to `onPhrase`, restarts after silence. Asks for the microphone only when switched on. */
export function useListening(enabled: boolean, locale: string, onPhrase: (heard: string) => void): Listening {
  const [state, setState] = useState<Listening>('off');
  const active = useRef(false);
  const failures = useRef(0);
  const phrase = useRef(onPhrase);
  phrase.current = onPhrase;
  const localeRef = useRef(locale);
  localeRef.current = locale;

  const begin = () => {
    try {
      ExpoSpeechRecognitionModule.start({ lang: localeRef.current, interimResults: false, continuous: true });
    } catch {
      active.current = false;
      setState('error');
    }
  };

  useEffect(() => {
    if (!enabled) {
      setState('off');
      return;
    }
    let cancelled = false;
    (async () => {
      let available = false;
      try {
        available = ExpoSpeechRecognitionModule.isRecognitionAvailable();
      } catch {
        available = false;
      }
      if (!available) return !cancelled && setState('unsupported');
      let granted = false;
      try {
        granted = (await ExpoSpeechRecognitionModule.requestPermissionsAsync()).granted;
      } catch {
        granted = false;
      }
      if (cancelled) return;
      if (!granted) return setState('denied');
      active.current = true;
      failures.current = 0;
      setState('listening');
      begin();
    })();
    return () => {
      cancelled = true;
      active.current = false;
      try {
        ExpoSpeechRecognitionModule.abort();
      } catch {
        // Nothing was running.
      }
    };
    // `begin` only reads refs.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [enabled, locale]);

  useSpeechRecognitionEvent('result', (e) => {
    if (!e.isFinal) return;
    failures.current = 0;
    const heard = e.results[0]?.transcript;
    if (heard) phrase.current(heard);
  });
  // Recognition stops after a stretch of silence: start again while still on.
  useSpeechRecognitionEvent('end', () => {
    if (active.current) setTimeout(() => active.current && begin(), 300);
  });
  useSpeechRecognitionEvent('error', (e) => {
    if (e.error === 'not-allowed' || e.error === 'service-not-allowed') {
      active.current = false;
      setState('denied');
    } else if (e.error === 'language-not-supported') {
      active.current = false;
      setState('unsupported');
    } else if (e.error !== 'no-speech' && e.error !== 'aborted' && e.error !== 'speech-timeout') {
      failures.current += 1;
      if (failures.current >= MAX_FAILURES) {
        active.current = false;
        setState('error');
      }
    }
  });

  return state;
}

/** Reads a text aloud with the platform's voice. */
export function say(text: string, locale: string): void {
  Speech.stop();
  Speech.speak(text, { language: locale });
}
export const hush = (): void => void Speech.stop();
