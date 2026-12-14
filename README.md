<p align="center"><img src="src/logo.svg" width="96" alt="KIPic"></p>

# KIPic

A tiny panel that opens with a shortcut: type a few words in any language, get 1–4 images,
click one and it is pasted into the chat box you were typing in, as a photo. Enter is never pressed.

- **Shortcut** `Cmd+Shift+P` (macOS) / `Win+Shift+P` (Windows), changeable in settings.
- **Click** pastes, **drag** drops the image anywhere (Finder, a chat, a document), card buttons copy,
  download, pin, or make more like it.
- **Your keys, your choice:** Gemini, OpenAI, Hugging Face, Cloudflare (free daily tier) or a fully
  local model. Sources are tried in the order you set; when one runs out of quota the next one takes over.
  No key is built in and nothing is paid to KIPic.
- **Any language:** the prompt is detected on your computer and translated to English (local
  opus-mt models per language, DeepL, the provider's own text model or the free MyMemory service).
- Interface in English, Türkçe, Deutsch, Español, Русский, 日本語, 中文, العربية. Light, dark and automatic theme.
- Updates itself from GitHub Releases (signed), only when you click "Update available" in the menu.

## Install

Download from **https://kipic.gamehost.dev** or the [Releases page](https://github.com/nFluDev/KIPic/releases/latest).

**macOS 12+** (Intel or Apple Silicon `.dmg`)
1. Open the `.dmg`, drag KIPic into Applications, open it.
2. KIPic is not notarized by Apple, so macOS says it cannot verify it. Click *Done*, then go to
   *System Settings › Privacy & Security* and click *Open Anyway* at the bottom. This is needed once.
3. The first paste asks for *Accessibility* permission (KIPic presses Cmd+V for you). Updates keep it.

**Windows 10/11** (`*-setup.exe`, installs for the current user, no admin rights)
- SmartScreen may say "Windows protected your PC": *More info › Run anyway*.

## Privacy
Keys are stored in the system keychain (macOS Keychain / Windows Credential Manager) and only sent to
the provider they belong to. Prompts go to the source that makes the image; with a local model
nothing leaves your computer. KIPic has no server, account or telemetry.

## Build
Requirements: Node 22, Rust (rustup), Xcode command line tools on macOS.
```sh
npm ci
npm run app      # development
npm run dagit    # macOS release package (.app + .dmg)
```
Windows: `npx tauri build` on Windows, or the *Release* workflow on GitHub.
Project notes are in Turkish: [docs/PLAN.md](docs/PLAN.md), [docs/DAGITIM.md](docs/DAGITIM.md),
[docs/MODELLER.md](docs/MODELLER.md). Translating the interface: [locales/README.md](locales/README.md).

## License
[MIT](LICENSE). Bundled and downloadable third-party parts: [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).
