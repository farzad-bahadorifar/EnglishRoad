# EnglishRoad

[Browse the ten phase guides and 100 improvement prompts](docs/engineering-kb/EnglishRoad/prompts/README.md)

Offline English practice for Windows. The current checkout adds local episode practice. Shadowing includes recording and comparison. Offline Anki export is available. Automatic AnkiConnect delivery and AI speech review remain planned.

## Windows x64 alpha 3

[Download the unsigned pre-release](https://github.com/farzad-bahadorifar/EnglishRoad/releases/tag/v0.1.0-alpha.3) · [Home trial checklist](docs/engineering-kb/EnglishRoad/Home%20trial.md)

Choose one distribution. Both need Windows Media Foundation and [Microsoft Edge WebView2 Evergreen Runtime](https://developer.microsoft.com/en-us/microsoft-edge/webview2/). On a machine without WebView2, obtain the x64 Evergreen Standalone Installer from Microsoft before going offline. No developer tools or AI downloads are needed for practice.

- **Installer**. Open the MSI under the intended user account. Launch EnglishRoad from Start. The app installs under LocalAppData/EnglishRoad. Practice data stays under LocalAppData/app.englishroad.desktop. Uninstall through Windows Installed apps. This MSI has no action to remove the practice profile.
- **Portable**. Extract the entire ZIP into a private writable local folder and open EnglishRoad.exe. The window title includes Portable. Practice data, WebView2 profile and logs go under Data beside the executable. Do not run inside the ZIP, a network share or a linked folder. Avoid syncing used folders. Keep the original ZIP for transfer.

These profiles are separate. Close the app before copying or backing up its data. Original audio is referenced by absolute path. Moving a profile does not relocate the source files. A clean archive carries no personal recordings. This pre-release is unsigned. Use only a verified copy from an approved source and do not bypass Windows or company restrictions.

## Practice an episode

1. Open **Shadowing → Open episode** in the Windows desktop app. Choose one ordinary local MP3 or WAV (up to 128 MiB and 30 minutes, mono or stereo, 8–48 kHz). Requires WebView2 and Windows Media Foundation.
2. Keep a matching UTF-8 subtitle file beside the audio, for example Episode.mp3 and Episode.srt. The app tries SRT, then VTT (up to 4 MiB each). Use ordered, non-overlapping cues. Without a usable track, the app estimates boundaries from pauses and caps continuous speech at about 12 seconds. Clips may span or split sentences.
3. Press Space to play from the beginning of the current sentence, Esc to stop, Left or Right to select a sentence and T or F2 to reveal or hide text. Loop repeats the clip until stopped. Use Enter to activate focused buttons.
4. Choose another episode from Library. Each episode remembers its last sentence. Keep the original file in place. If it goes missing, restore it at the same path. Import edited tracks under a different filename to preserve the old entry.

The app keeps paths, titles, cues and positions in local SQLite. The Windows picker grants access to the chosen episode and matching subtitles. Network paths and reparse points are excluded. Rust decodes to mono in memory and sends only the selected clip to the Web Audio output. Listening works without AI, a microphone or a network service.

## Record and compare on Windows

1. In Shadowing, press Space to listen. Use headphones and select the intended default Windows recording device before practice.
2. Press R or Record. Wait for the recording timer, then speak. Press R again or Stop & save. Capture ends automatically after 30 seconds. Esc or leaving the window cancels an active take.
3. Press C for Native → Me once, even when Native loop is enabled. Me plays just the saved take. Esc stops playback. Changing sentences stops pending playback.
4. Each sentence retains its latest valid take. A new successful recording replaces it. Cancelled, near-silent and very short attempts leave the old take intact. Delete take requires confirmation.

Audio is stored as unencrypted 16 kHz mono PCM inside the local SQLite database. Treat the database and backups as private. Deletion removes the active row and does not erase any backups. Record only where permitted. This build upgrades the local database to schema 4. Close the app and back up your practice data before upgrading. Earlier builds reject newer schemas.

## Save an audio card

Press S in Shadowing or use Save to Anki. Type an optional note (up to 240 characters) and press Enter to save it. Each sentence has one queued card. Saving it again updates its note. The queue keeps its own copy of the native audio so the source can go offline. A draft note is temporary until saved.

1. Open Anki in EnglishRoad. Preview Listen & repeat and choose Show back to check the transcript and note.
2. Select Export CSV + WAV and choose a private local folder. Each export creates an EnglishRoad subfolder. Copy the WAV files from media directly into the target Anki profile's collection.media folder.
3. Import cards.csv in Anki as Basic with HTML enabled, mapping Front and Back. Match the first field for updates. Check audio and card count in a disposable profile first. See the [Anki manual](https://docs.ankiweb.net/importing/text-files.html#importing-media).
4. After confirming import, choose Mark imported in EnglishRoad. Use Imported → Return to pending to export again. This is a manual acknowledgement. Export never clears the queue. Earlier rows without embedded audio stay visible and are excluded from export.

Listening today counts Shadowing playback, including Me and repeats. It excludes idle time, recording and queue previews. Progress checkpoints are sent about once a second and at stop. An abrupt exit may lose the last uncommitted interval. The local day is evaluated on write and reload. Audio snapshots, notes and exports are private. Only share material you have permission to distribute.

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
cargo test --release --locked --features custom-protocol
cargo build --release --locked --features custom-protocol
cd ..
./scripts/Test-Release.ps1
```

For distributable local builds use the path-remapped [Windows packaging procedure](docs/engineering-kb/EnglishRoad/Windows%20packaging.md). See [engineering rules](AGENTS.md) and [decision notes](docs/engineering-kb/EnglishRoad/).
