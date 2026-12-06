# Translations

The app shows English, German, Spanish, French and Italian. The texts live once,
in `apps/mobile/src/i18n/locales/<code>.json`, and are used through
[i18next](https://www.i18next.com/) (`useTranslation` in React Native).

## How it behaves

- **Which language.** The app starts in the device's first preferred language
  that has a catalog, by its primary subtag (`de-AT` is German); otherwise
  English. A language chosen in the profile overrides that and is saved to the
  account, so it follows the person to another device; "Use device setting"
  goes back to following the device.
- **Changing it** redraws every text at once.
- **Fallback.** A text missing in a language shows in English.
- **Formats.** Numbers, money and dates use `Intl` and date-fns with the chosen
  locale, not the catalogs. Plural forms are i18next's `key_one` / `key_other`
  (and `key_zero`) texts.
- **Out of scope:** right-to-left languages, and translating what people typed.

## Using a text

```tsx
const { t } = useTranslation();
<Text>{t('home-section-tasks')}</Text>
<Text>{t('space-current', { name })}</Text>
```

Keys are lowercase words joined by hyphens, grouped by screen. Placeholders are
`{{name}}`. Pass numbers as `count` so that the plural form is chosen. Never join
texts with `+`: word order differs between languages, so put the whole sentence
in the catalog.

## Adding or changing a text

1. Add the key to `en.json`, then to every other catalog with the same
   placeholders.
2. Use it with `t('key')`.
3. Run `npm --prefix apps/mobile run i18n:check`.

## The check

`npm --prefix apps/mobile run i18n:check` (part of `run check` and
`cargo xtask mobile`) fails when a language lacks a key of `en.json`, has one it
lacks, or has other placeholders than English, and when code asks for a key
English does not have.

## Adding a language

1. Copy `en.json` to `<code>.json` (ISO 639-1) and translate it. Write
   `language-name` as the language's own name for itself.
2. Register it in `apps/mobile/src/i18n/index.ts` and in the list in
   `scripts/check-translations.mjs`.
3. Run `npm --prefix apps/mobile run check`, look at every screen in the new
   language, and check that long words still fit.
