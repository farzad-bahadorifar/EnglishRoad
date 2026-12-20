# EnglishRoad - Project Hub

## Practice loop

Resume or start → listen or speak → record and compare → repeat the natural version → save a card.

| Stage | Status | Evidence or exit condition |
| --- | --- | --- |
| 0 Scope | Locked | Two practice modes and a local review queue |
| 1 Design | Recorded | Three decisions below and the migration contract |
| 2 Harness | Verified locally | Windows build, migration tests and shell tests |
| 3 Practice | Next | Read-only folder indexing and sentence boundaries |
| 4 Validation | Open | Offline restart, keyboard and failure recovery |
| 5 Release | Open | Review installer, privacy and changelog |
| 6 Handoff | Open | Publish a verified release and refresh these notes |

## Decisions

- [[ADR-001 Local-First SQLite Schema & Instant Resume in Tauri v2]]
- [[ADR-002 Progressive 3-Tier Transcript & Auditory Anki Card Strategy]]
- [[ADR-003 Offline AnkiConnect Queue & Async Batch Local AI Design]]

## Milestone 2

Index local MP3 and WAV files without altering originals. Test repeated scans, missing files, matching subtitles, malformed cues and silence boundaries. Preserve the selected source and sentence across rescans.
