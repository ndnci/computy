# Languages and themes

The native interface embeds the JSON catalogs in the binary and resolves messages in Rust (`desktop/src/i18n.rs`), including `{{variable}}` interpolation and plural forms. Supported languages are French, English, Spanish, Brazilian Portuguese, German, Italian, Dutch, Polish, Russian, Ukrainian, Turkish, Arabic, Hindi, Bengali, Urdu, Indonesian, Vietnamese, Thai, Korean, Japanese, Simplified Chinese, Traditional Chinese, Persian, Hebrew and Swahili.

`system` chooses the first supported system language, falling back to English. Regional variants map to a supported language; Traditional and Simplified Chinese remain distinct. Arabic, Urdu, Persian and Hebrew text is shaped correctly, but since 0.3.0 the layout stays left-to-right (it is not mirrored). Dates, numbers, durations and quantities use per-locale tables generated from ICU by `scripts/generate-intl.mjs` (`desktop/src/intl.json`), including the Persian and Buddhist calendars and Indian digit grouping. Identifiers, hardware values and user-entered labels remain unchanged.

Preferences are persisted by the Rust engine and shared with the CLI. The theme follows the system appearance by default and reacts to system changes. Choosing light or dark overrides that behavior until system mode is restored.

## Catalogs

Each language has one file, `locales/<language>.json`, mapping semantic English keys to text, for example `"settings.save_preferences": "Save preferences"`. Keys are named `section.name`: the section is the page or module that uses the message (`overview`, `settings`, `common` for shared labels, `engine.<module>` for engine messages). The interface calls `t`/`tp`/`tx` with these keys; a missing translation falls back to English, then to the key itself.

`locales/fr.json` is the source catalog. The engine, its CLI, MCP and saved reports produce English text, so `tx` also translates engine messages: exact messages through a reverse lookup of `en.json`, and messages with `{name}` placeholders through templates built from the same file. Versions up to 0.4 wrote French text; `fr.json` is searched the same way, so reports they saved still display in the selected language.

To add a message, add the key and French text to `locales/fr.json`, use the key in `desktop/src`, then add the other languages by hand or generate them (below). A message written by the engine is used as is in `native/src`: its text there must be exactly its `en.json` text.

Translations start from local machine translation using open [Argos Translate](https://github.com/argosopentech/argos-translate) models, [CTranslate2](https://opennmt.net/CTranslate2/) and their tokenizers. Traditional Chinese is derived from Simplified Chinese with OpenCC. Model versions and hashes are recorded in `scripts/locales-models.lock.json`.

Navigation, action and result labels were reviewed for every language. Long technical text remains a translation baseline that needs linguistic review; canonical engine measurements and states are independent of wording. Automated checks detect repeated generation artifacts and lost placeholders. Exported reports retain their original observations.

**Using Computy requires no translation model, Python installation or translation service.** Only the small generated catalogs ship with the application. Project documentation is maintained in English independently of the UI's source language and selected locale.

## Generating missing translations

```bash
# Generate missing entries with local models and the documented Python environment
python scripts/generate-locales.py
npm test
```

The generator only fills keys that are missing from a language file: existing entries are treated as reviewed translations and kept. English is translated from French, other languages from English, and Traditional Chinese is converted from Simplified Chinese. Keys that no longer exist in `fr.json` are removed. `npm test` checks that every language has every key with the same placeholders.

Machine output is a draft, never a finished translation. The first catalogs were committed straight from the generator, and a full review later had to rewrite more than half of every language: wrong word senses ("motifs" as reasons instead of patterns, "barrette" as a bar instead of a memory module, "clé USB" as a key), nonsense, truncated sentences and lost placeholders. Before committing generated entries, read each one against the French and the English, in context:
- keep one term per concept across the catalog;
- keep upper-case `_eyebrow` labels upper case;
- keep raw field names such as `PartNumber` or `MaxCapacity` as they are in `fr.json`;
- check that keys joined around a value (for example `history.report_quote_open` and `history.deleted_computer_export_before_deleting`) still form one sentence.

The generator requires `ctranslate2`, `sentencepiece`, `sacremoses`, `subword-nmt` and `opencc-python-reimplemented`. Use an isolated development Python environment, such as a Python 3.12 container, with model caches in `/tmp/computy-models`. Generation calls no translation API and sends no user text or hardware information to third parties.
