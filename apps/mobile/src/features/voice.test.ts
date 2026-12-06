import { describe, expect, it } from 'vitest';

import { matchCommand, normalize, timerToStop } from './voice';

describe('commands', () => {
  it('moves on with "next" and ignores a sentence that contains it', () => {
    expect(matchCommand('next', 'en')).toBe('next');
    expect(matchCommand('Next.', 'en')).toBe('next');
    expect(matchCommand('pass me the next bowl', 'en')).toBeNull();
    expect(matchCommand('next bowl', 'en')).toBeNull();
  });
  it('knows every command in English', () => {
    expect(matchCommand('go back', 'en')).toBe('back');
    expect(matchCommand('repeat', 'en')).toBe('repeat');
    expect(matchCommand('start timer', 'en')).toBe('start-timer');
    expect(matchCommand('stop timer', 'en')).toBe('stop-timer');
  });
  it('knows the commands in all five languages', () => {
    expect(matchCommand('weiter', 'de')).toBe('next');
    expect(matchCommand('Zurück', 'de')).toBe('back');
    expect(matchCommand('Timer starten', 'de')).toBe('start-timer');
    expect(matchCommand('siguiente', 'es')).toBe('next');
    expect(matchCommand('atras', 'es')).toBe('back');
    expect(matchCommand('detener temporizador', 'es')).toBe('stop-timer');
    expect(matchCommand('Étape suivante', 'fr')).toBe('next');
    expect(matchCommand('répète', 'fr')).toBe('repeat');
    expect(matchCommand('lance le minuteur', 'fr')).toBe('start-timer');
    expect(matchCommand('avanti', 'it')).toBe('next');
    expect(matchCommand('ferma il timer', 'it')).toBe('stop-timer');
  });
  it('uses the language of the app', () => {
    expect(matchCommand('weiter', 'en')).toBeNull();
    expect(matchCommand('next', 'de')).toBeNull();
  });
  it('falls back to English for an unknown language and ignores empty speech', () => {
    expect(matchCommand('next', 'xx')).toBe('next');
    expect(matchCommand('', 'en')).toBeNull();
    expect(matchCommand('   ', 'en')).toBeNull();
  });
  it('normalizes accents and punctuation', () => expect(normalize('  Étape, SUIVANTE! ')).toBe('etape suivante'));
});

describe('stopping a timer', () => {
  const a = { id: 'a', endsAt: 1000 };
  const b = { id: 'b', endsAt: 9000 };
  it('stops a ringing one first', () => expect(timerToStop([b, a], 2000)?.id).toBe('a'));
  it('else the one started last', () => expect(timerToStop([a, b], 500)?.id).toBe('b'));
  it('does nothing without timers', () => expect(timerToStop([], 0)).toBeNull());
});
