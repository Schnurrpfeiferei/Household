import { getLocales } from 'expo-localization';
import i18next from 'i18next';
import { initReactI18next } from 'react-i18next';

import de from './locales/de.json';
import en from './locales/en.json';
import es from './locales/es.json';
import fr from './locales/fr.json';
import it from './locales/it.json';

export const languages = ['en', 'de', 'es', 'fr', 'it'] as const;

/** The first device language we have a catalog for; English otherwise. */
export function deviceLanguage(): (typeof languages)[number] {
  for (const locale of getLocales()) {
    const code = locale.languageCode as (typeof languages)[number] | null;
    if (code && languages.includes(code)) return code;
  }
  return 'en';
}

void i18next.use(initReactI18next).init({
  resources: {
    en: { translation: en },
    de: { translation: de },
    es: { translation: es },
    fr: { translation: fr },
    it: { translation: it },
  },
  lng: deviceLanguage(),
  fallbackLng: 'en',
  interpolation: { escapeValue: false },
});

export default i18next;
