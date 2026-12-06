// Spoken commands for cooking mode. Only a short whole phrase counts, so
// "pass me the next bowl" does nothing while "next" moves on.

export type Command = 'next' | 'back' | 'repeat' | 'start-timer' | 'stop-timer';
type Language = 'en' | 'de' | 'es' | 'fr' | 'it';

const PHRASES: Record<Language, Record<Command, string[]>> = {
  en: {
    next: ['next', 'next step', 'go next', 'forward'],
    back: ['back', 'go back', 'previous', 'previous step'],
    repeat: ['repeat', 'repeat that', 'again', 'say again'],
    'start-timer': ['start timer', 'start the timer', 'timer start', 'set timer'],
    'stop-timer': ['stop timer', 'stop the timer', 'timer stop', 'cancel timer'],
  },
  de: {
    next: ['weiter', 'nächster', 'nächster schritt', 'vor'],
    back: ['zurück', 'vorheriger', 'vorheriger schritt', 'schritt zurück'],
    repeat: ['wiederholen', 'wiederhole', 'nochmal', 'noch einmal'],
    'start-timer': ['timer starten', 'starte timer', 'starte den timer', 'timer start'],
    'stop-timer': ['timer stoppen', 'stoppe timer', 'stoppe den timer', 'timer stopp', 'timer beenden'],
  },
  es: {
    next: ['siguiente', 'paso siguiente', 'siguiente paso', 'adelante'],
    back: ['atrás', 'anterior', 'paso anterior', 'volver'],
    repeat: ['repetir', 'repite', 'otra vez', 'de nuevo'],
    'start-timer': ['iniciar temporizador', 'inicia temporizador', 'empezar temporizador', 'empieza temporizador'],
    'stop-timer': ['parar temporizador', 'para temporizador', 'detener temporizador', 'detén temporizador'],
  },
  fr: {
    next: ['suivant', 'étape suivante', 'prochain', 'continue'],
    back: ['retour', 'précédent', 'étape précédente', 'reviens'],
    repeat: ['répéter', 'répète', 'encore', 'répète ça'],
    'start-timer': ['lancer le minuteur', 'lance le minuteur', 'démarrer le minuteur', 'démarre le minuteur'],
    'stop-timer': ['arrêter le minuteur', 'arrête le minuteur', 'stop minuteur', 'arrêter minuteur'],
  },
  it: {
    next: ['avanti', 'successivo', 'passo successivo', 'prossimo'],
    back: ['indietro', 'precedente', 'passo precedente', 'torna indietro'],
    repeat: ['ripeti', 'ripeti ancora', 'ancora', 'di nuovo'],
    'start-timer': ['avvia timer', 'avvia il timer', 'fai partire il timer', 'parti timer'],
    'stop-timer': ['ferma timer', 'ferma il timer', 'stop timer', 'spegni il timer'],
  },
};

/** Lower case, no accents, no punctuation, single spaces. */
export function normalize(text: string): string {
  return text
    .toLowerCase()
    .normalize('NFD')
    .replace(/[̀-ͯ]/g, '')
    .replace(/[^\p{L}\p{N}]+/gu, ' ')
    .trim();
}

const TABLE = Object.fromEntries(
  (Object.keys(PHRASES) as Language[]).map((lang) => [
    lang,
    new Map(
      (Object.entries(PHRASES[lang]) as [Command, string[]][]).flatMap(([command, phrases]) => phrases.map((p) => [normalize(p), command] as const)),
    ),
  ]),
) as Record<Language, Map<string, Command>>;

/** The command a whole phrase says, or null. */
export function matchCommand(heard: string, language: string): Command | null {
  const table = TABLE[language as Language] ?? TABLE.en;
  return table.get(normalize(heard)) ?? null;
}

/** The recogniser's language tag for the app language. */
export const RECOGNITION_LOCALE: Record<string, string> = { en: 'en-US', de: 'de-DE', es: 'es-ES', fr: 'fr-FR', it: 'it-IT' };

/** The timer a "stop timer" ends: one that is ringing first, else the one started last (timers are kept in the order they started). */
export function timerToStop<T extends { id: string; endsAt: number }>(timers: T[], now: number): T | null {
  const ringing = timers.filter((x) => x.endsAt <= now);
  if (ringing.length) return ringing[0];
  return timers.length ? timers[timers.length - 1] : null;
}
