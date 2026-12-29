# EnglishRoad - Project Hub

Use the [phase prompts](prompts/README.md) to plan improvements. Begin the alpha 3 home trial with [step 04.01](prompts/04-release.md).

## Practice loop

Resume or start → listen or speak → record and compare → repeat the natural version → save a card.

| Stage | Status | Evidence or exit condition |
| --- | --- | --- |
| 0 Scope | Locked | Two practice modes and a local review queue |
| 1 Design | Recorded | Four decisions below and the migration contract |
| 2 Harness | Verified locally | Windows build, migration tests and shell tests |
| 3 Practice | In progress | Single-episode practice implemented locally. Folder scans remain open |
| 4 Validation | Open | Offline restart, keyboard and failure recovery |
| 5 Release | Open | Review installer, privacy and changelog |
| 6 Handoff | Open | Publish a verified release and refresh these notes |

## Decisions

- [[ADR-001 Local-First SQLite Schema & Instant Resume in Tauri v2]]
- [[ADR-002 Progressive 3-Tier Transcript & Auditory Anki Card Strategy]]
- [[ADR-003 Offline AnkiConnect Queue & Async Batch Local AI Design]]
- [[ADR-004 Offline practice and delivery roadmap]]

## Milestone 2

Index local MP3 and WAV files without altering originals. Test repeated scans, missing files, matching subtitles, malformed cues and silence boundaries. Preserve the selected source and sentence across rescans.

### First implementation check

Local checkout only. `cargo test --locked --offline` passed 10 Rust tests, including four in `src-tauri/src/subtitles.rs`. Synthetic cues and in-memory SQLite cover SRT preference, VTT fallback, invalid ranges, retry with the same path, resume preservation and rollback on a failed second insert.

The internal indexer accepts supplied text up to 4 MiB per track and a known duration. It requires ordered, non-overlapping cues. Changed tracks leave existing rows intact pending an explicit reconciliation design. Next connect a scoped picker, bounded sibling reads and duration probing. File identity across renames, silence detection, playback and real Windows restart tests remain open.

### Windows episode practice

The local build opens a single MP3 or WAV through the Windows picker. Rust reads bounded local files, decodes via Media Foundation and slices mono PCM by SRT/VTT or pause boundaries. Web Audio renders the current clip. Navigation invalidates pending audio requests. Migration 002 keeps one position per source.

- Local checks passed with 14 Rust tests and 5 Angular tests, Angular production build and offline Cargo build with custom-protocol.
- Isolated Windows desktop check with synthetic WAV and SRT verified import, sentence navigation, Play/Stop state, loop, text visibility, Space, arrows, Esc, T, F2 and reopening on sentence two. Synthetic MP3 decoding passed in Rust.
- Open checks include real speech alignment, audible output quality, silence thresholds on noisy material, folder indexing and release packaging. A renamed file is a new source. Replacement audio of equal duration can escape detection.

### Shadowing recording and comparison

Migration 003 stores a single 16 kHz mono take per segment. The default Windows input uses shared WASAPI capture. The collector stops after 30 seconds. A valid take replaces its predecessor in one SQLite statement. Cancellation, rejected samples and failed writes retain the prior row. Playback generation checks prevent a delayed comparison from continuing after navigation.

Local checkout verified with 18 Rust and 6 Angular tests and the embedded Windows development build. An isolated desktop build replaced the microphone implementation with synthetic PCM. R saved a 1.59 second take, C transitioned from Native to Me, the next sentence had no take and the first retained it across restart. The extra Rust window cancellation guard was added after the desktop check and covered by the Rust tests. Physical capture, audio quality and release approval remain open in [[Windows recording acceptance]].

### Offline cards and release evidence

Step 3 stores the last tab and per-episode position plus cumulative listening checkpoints. A repeated or out-of-order checkpoint adds only the positive difference. Queue capture commits the native clip and back fields together. Repeated S updates the existing card. Audio stays playable even after the source moves.

An isolated optimized Windows build upgraded the previous smoke profile. The 1.59 second take remained available. A two-second native clip added two seconds. Two saves produced one card, and export produced a two-column CSV with a sound-only front and one 32,044-byte WAV. After a restart, the Anki tab, six seconds of listening and manual imported status persisted. Returning the card to pending restored a count of one. No real Anki profile or microphone was used.

See [[Windows release readiness]] for the release decision and remaining gates.

### Windows x64 alpha 2 packaging

Local alpha candidate 0.1.0-alpha.2. The per-user MSI and portable ZIP are separate builds. The installed app uses the existing local profile. Portable stores practice.sqlite3, logs and WebView2 under Data beside the executable. No recording, source episode, test database or signing key is packaged.

The Angular suite passed 7 tests. Rust passed 23 tests in development and optimized portable configurations. Windows Installer administrative extraction, exact payload hashes, ZIP inventory, MSI scope, version and absence of custom actions were checked locally. A synthetic two-sentence episode in a portable folder containing Persian characters produced a saved position, two seconds of listening and one pending card. A clean ZIP launch showed an empty library. Restoring the closed test database to the extracted copy restored all three values.

Windows reports NotSigned for the MSI and both executables. Strict verification correctly rejects the unsigned package. This is a local release candidate for testing only. See [[Windows packaging]] for the signing sequence, build inputs and remaining install tests. Neither actual product registration nor uninstallation has been exercised here.

## Alpha 3 home trial

[Checks 04.01 to 04.03](Windows%20packaging.md) support a private trial on a writable local drive. Clean installation and real playback remain pending. Alpha 3 includes portable startup guidance. Stable release remains on hold. Follow the [trial checklist](Home%20trial.md).
