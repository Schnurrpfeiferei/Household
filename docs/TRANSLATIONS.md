# Translations

Every client shows English, German, Spanish, French and Italian. The texts live
once, in `crates/i18n/locales/<code>.ftl`, written in
[Fluent](https://projectfluent.org/fluent/guide/) syntax and compiled into the
Rust core. The core uses them for the text it produces (connection status,
errors), and every shell looks its own labels up through the core, so no app
keeps a copy of any text.

```mermaid
flowchart LR
    ftl["crates/i18n/locales/*.ftl"] --> i18n["i18n crate<br/>Fluent + ICU4X"]
    i18n --> core["app-core<br/>status, errors"]
    i18n --> desktop["desktop<br/>(direct)"]
    i18n --> mobile["ffi-mobile Texts<br/>Swift, Kotlin"]
    i18n --> web["ffi-web Texts<br/>TypeScript"]
    core --> vm["view model<br/>language, format_locale"]
```

## How it behaves

- **Which language.** The shells tell the core the device's preferred
  languages (`SetDeviceLanguages`, before `Init`). The first one with a
  catalog wins, by its primary subtag (`de-AT` is German); with none, English.
  A language chosen in the profile (`SetRegion`) overrides that and is saved
  to the account; "Use device setting" goes back to following the device. The
  device keeps a copy until sign-out, so that the app starts in it. The view
  model carries `language` (in use) and `format_locale`, and shells pass both
  to `Texts`, so that numbers and dates are written for the chosen locale.
- **Changing it** redraws every text at once; nothing needs a restart. The
  desktop app reads the system's languages at start only.
- **Fallback.** A text missing or broken in a language shows in English. A key
  that no catalog has shows nothing and logs a warning; the check below fails
  on such keys before they ship.
- **Formats.** Numbers, amounts, durations and dates use Unicode's locale data
  (CLDR, through ICU4X): `Texts::number`, `amount` (smallest currency unit and
  ISO 4217 code), `duration` (minutes), `date` and `week`. Plural forms come
  from Fluent's select expressions, chosen by CLDR's plural rules.
- **Out of scope:** right-to-left languages, and translating what people typed.

## Using a text

| Where | How |
| --- | --- |
| Core | `Texts::new(language).get("key")` or `.format("key", &[("name", value)])`; `Texts::with_formats` for a format locale |
| Desktop | `self.t("key")`, or `self.texts` for formats |
| Web | `data-i18n="key"` (text) or `data-i18n-label="key"` (`aria-label`) in `index.html`; `text("key")` and the `Texts` class in TypeScript |
| Android | `t("key")`, `t("key", "name" to value)`, `LocalTexts.current` for formats |
| iOS | `store.t("key")`, `store.t("key", ["name": .number(number: 2)])`, `store.texts` for formats |

Keys are lowercase words joined by hyphens, grouped by screen. Pass numbers as
numbers, not as text, so that they are written for the language and choose
plural forms. Never join texts with `+` or string formatting: word order
differs between languages, so put the whole sentence in the catalog with
placeholders.

## Adding or changing a text

1. Add the key to `en.ftl`, then to every other catalog with the same
   placeholders. A comment above the English text helps translators.
2. Use it in the shells as above.
3. Run `cargo xtask i18n`.

## The check

`cargo xtask i18n`, also part of `cargo xtask ci`, fails when:

- a catalog has a syntax error, a key twice, or refers to a text that does not
  exist;
- a language lacks a key of `en.ftl`, has one it lacks, or lost or invented a
  placeholder;
- code looks up a key that `en.ftl` does not have (`t("…")`, `.get("…")`,
  `.format("…")`, `data-i18n="…"`), or a key is used nowhere;
- a UI file of a shell contains what looks like visible text: text or a label
  in `index.html`, or a string literal with a capitalised word or two words in
  a row. It reads source text, so text built at run time escapes it. A line
  that must keep a literal follows a comment that contains `i18n-exempt` and
  says why (today only the web page's message for a failed start, shown when
  the texts themselves could not load).

## Adding a language

1. Copy `crates/i18n/locales/en.ftl` to `<code>.ftl` (ISO 639-1) and translate
   it. Write `language-name` as the language's own name for itself.
2. Add the language to `Language` in `crates/i18n/src/lib.rs` (`ALL`, `code`,
   `source`) and to `number_formatter` in `crates/i18n/src/catalog.rs`. The
   compiler points at every match to extend.
3. Mirror it: `Language` in `crates/ffi-mobile/src/types.rs` (the conversions
   fail to compile until it is added) and in `apps/web/src/types.ts`.
4. Add the code to `CFBundleLocalizations` in `apps/ios/project.yml`.
5. Run `cargo xtask ci`, look at every screen in the new language (the
   Settings, Design components screen shows formats and plurals), and check
   that long words still fit.
