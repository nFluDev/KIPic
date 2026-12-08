# Translations

Every word KIPic shows — the panel, settings, tray menu, error messages and logs — comes from
the JSON files in this folder. Both the interface (TypeScript) and the app core (Rust) read them,
so one file is all a language needs.

`en.json` is the reference: it always has every key. On first launch KIPic picks the first system
language that has a file here, and falls back to English.

## Adding a language

1. Copy `en.json` to `<code>.json`, where `<code>` is the two-letter ISO 639-1 code
   (`fr.json`, `pt.json`, `ko.json` …).
2. Fill in the three `meta.*` keys:
   - `meta.name`: the language's name in itself (`Français`)
   - `meta.english`: its name in English (`French`); the prompt translator uses it
   - `meta.dir`: `ltr`, or `rtl` for right-to-left scripts
3. Translate the values. Keep the keys as they are, and keep every `{placeholder}`
   (you may move it within the sentence).
4. Check it:

   ```sh
   cd src-tauri && cargo test i18n
   ```

   The test fails if a key or placeholder is missing, extra or misspelled.
5. Open a pull request. Nothing else needs to change: the file is picked up automatically.

## Style

- Short. The panel is 520 px wide and most rows hold a single line.
- `·` separates two parts of a message (`Key added · testing next`).
- Brand names (Cloudflare, Gemini, OpenAI, Hugging Face, KIPic) stay as they are.
- Where macOS and Windows use different words, follow the system's own wording
  (e.g. "Accessibility", "Downloads").
- A missing or empty value falls back to English, so a partial file still works while you finish it.
