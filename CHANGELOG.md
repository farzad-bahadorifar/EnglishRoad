# Changelog

## 0.1.0-alpha.3 (Windows x64 pre-release)

- Portable now shows recovery instructions if the local Data folder cannot be created. Preserve your existing Data folder before moving or updating.
- Added checks for version drift, MSI upgrade bounds, the Start shortcut, WebView2 prerequisites and package integrity. Verification no longer replaces checksums by default.
- MSI version 0.0.103 has a new ProductCode and retains the existing UpgradeCode. The database remains at schema 4.
- Both editions are unsigned. Clean installation, in-place upgrade, microphone quality and real Anki import still need user trials.

## 0.1.0-alpha.2 (internal candidate)

- Added a per-user Windows x64 MSI and a portable ZIP with an independent Data folder.
- Added package inventory, extracted payload, signature and checksum checks. Real installation and signed distribution remain pending.

- Save an audio-first Anki card with S, preview it offline, export CSV and WAV files, mark it imported or return it to the queue.
- Schema 4 adds independent native audio snapshots and retry-safe listening checkpoints. Earlier builds cannot open this schema.
- Added local release metadata verification and optimized Windows CI checks. Distribution and signing remain open.

- Added Windows sentence recording, local replay, Native → Me comparison and confirmed removal. Schema 3 keeps the latest valid recording per sentence. Hardware acceptance remains open.

- Open a Windows MP3 or WAV episode and replay individual clips from subtitles or detected pauses.
- Added keyboard navigation, looping, transcript visibility and per-episode resume. Schema 2 retains the active position from schema 1. Older builds reject the upgraded database.

## 0.1.0-alpha.1

- Added the Windows practice shell, local state migrations, logging and Windows CI.
- Documented offline practice, transcript and card design decisions.
