# Windows release readiness

## Decision

Internal alpha. Version 0.1.0-alpha.2 is the first internal packaging candidate. The checkout contains unreleased changes. A local optimized executable is available for internal evaluation. There is no publication step in CI. The roadmap has ten product steps. Steps 1–3 are implemented locally. Step 4 is in progress. See [[Windows packaging]] for build steps and signing order. Steps 5–8 target v0.2 and steps 9–10 cover later improvements. The engineering scorecard tracks quality separately.

## Evidence and open gates

| Area | Local evidence | Before broader use |
| --- | --- | --- |
| Listening and recording | Synthetic WAV, MP3 and injected capture tests | Real EnglishPod alignment and [[Windows recording acceptance]] |
| Data | Schema 4, local-day counters, rollback, migration replay and per-source positions | Back up and restore a populated profile, test install over previous version |
| Cards | Windows export, stable filenames, queue replay and isolation from microphone takes | Import twice in a disposable real Anki profile and verify count, front, back and sound |
| Packaging | Per-user x64 MSI and standalone portable profile | Install, upgrade and remove under a standard account on clean offline Windows. Verify portable isolation on the second machine |
| Security | Local storage and scoped file picker. Exports contain cleartext study material | Review dependencies, licenses, privacy, Git history and artifact contents before transfer. Never bundle personal media or databases |
| Signing | Local Authenticode result NotSigned. No signing step in the workflow | Choose publisher and approved signing mechanism. Verify publisher, timestamp and trust for both EXE and installer before public distribution |
| Delivery | Local builds and tests. CI configuration checks optimized code | Confirm hosted CI, select distinct release version, finalize notes, verify artifact hash after signing and publish only after approval |

## Repeatable verification

Use the verification commands in README. Run scripts/Test-Release.ps1 to compare the embedded product version with Cargo, Tauri and npm and report the SHA-256 digest and Windows signature status. Use -RequireSignature for the signed candidate. A matching digest alone does not establish who built the file. The script does not check publisher identity against an expected organization. Keep signing keys outside this project.

[[EnglishRoad - Project Hub]]
