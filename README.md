# EnglishRoad

Offline English practice for Windows. The 0.1.0-alpha.1 shell restores local practice state and displays the library, speech, Anki and settings views. Import, playback, recording, card delivery and speech review are planned.

## Development

Use Node 24, npm, stable Rust MSVC, Visual Studio C++ Build Tools, a Windows SDK and WebView2. Dependency installation requires network access. The desktop app uses bundled assets and local storage.

```powershell
. .\scripts\Enter-DevShell.ps1
npm ci
npm run tauri -- dev
```

The browser preview uses empty data. Use the desktop build to verify persistence.

## Verification

```powershell
npm test -- --watch=false
npm run build
cd src-tauri
cargo test --locked
cargo check --locked
```

See [engineering rules](AGENTS.md) and [decision notes](docs/engineering-kb/EnglishRoad/).
