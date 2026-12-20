# EnglishRoad engineering agreement

Windows first. Keep Tauri v2 portable and every practice feature usable offline.

## Five-step loop

1. Resume a source and sentence or begin a speech session.
2. Listen to one sentence or speak freely for one to two minutes.
3. Record and compare Native → Me or review optional corrections.
4. Repeat the sentence or practice the natural version.
5. Capture a card, queue it locally and resume where practice stopped.

## Scope

- v0.1 targets local MP3/WAV indexing, subtitle or silence boundaries, keyboard practice, recording, comparison, manual notes, durable resume, Anki queue and CSV plus audio export. Milestone 1 builds the shell and storage only.
- v0.2 adds optional offline whisper.cpp enrichment and background speech review with a local 7B/8B model and Piper.
- Exclude PDF readers, JSON study planners, spaced repetition engines, real-time chat, model downloads, punitive streaks, accounts and cloud sync.

## Invariants

- Show Start only when sources and voice sessions are both empty. Restore the last tab, source and sentence together. Never reset progress on shutdown.
- Shadowing cards play audio only on the front (Listen & repeat). Put optional transcript and short note on the back.
- Prefer matching SRT/VTT, otherwise split on silence in Rust and allow notes. Later transcription preserves notes, stable segment IDs and position.
- English only everywhere. Keep practice language plain. Keep personal data, secrets, recordings and machine paths out of Git and logs.
- Angular standalone components own presentation. Rust owns scoped file access, migrations, storage, audio, process execution and local service calls. Deny filesystem access by default. Allow only localhost or 127.0.0.1 for runtime services. Reject redirects outside this boundary.
- Enable foreign keys per connection. Append immutable numbered transactional migrations, reject newer schemas and test replay and data retention. Back up before destructive changes.
- Use structured file events and LoggerService with fixed event names. No raw prints, debug macros or component console logging.
- Inspect local and remote branches first. Never use a codex/ prefix. Use exact task IDs or established transfer names.

## Seven-stage scorecard

- [ ] 0. Confirm scope, exclusions, privacy and core loop.
- [ ] 1. Record contracts, schema, UX decisions and ADRs.
- [ ] 2. Establish reproducible builds, tests, CI and logging.
- [ ] 3. Deliver the smallest complete practice flow.
- [ ] 4. Verify offline behavior, keyboard access, recovery and upgrades.
- [ ] 5. Review privacy, packaging, version and release notes.
- [ ] 6. Publish verified artifacts and update the project hub.

Record evidence and open items in docs/engineering-kb/EnglishRoad.
