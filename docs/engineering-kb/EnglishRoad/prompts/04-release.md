# Phase 04 · Windows packaging and release

[All phases](README.md) · [Previous](03-anki.md) · [Next](05-asr.md)

Alpha 2 packages built locally. Clean-machine acceptance and trusted signing remain open.

## Master prompt

```text
Work on EnglishRoad phase 04, Windows packaging and release. Read AGENTS.md, ADR-004, the project hub and this file at docs/engineering-kb/EnglishRoad/prompts/04-release.md. Follow the shared rules in the prompt index.

Prepare EnglishRoad for a private Windows trial and a later public release. Review Windows packaging.md, Windows release readiness.md, scripts and the WiX source. Distinguish built, installed, accepted and published. Use disposable profiles and preserve all existing practice data.

Inspect the checkout and relevant tests first. Identify the first unmet step below, state the expected learner benefit and one failure to prevent, then implement that step in a reviewable change. If a capability already works, verify it and focus on the next unmet criterion. Do not claim human acceptance from automated results. Finish with evidence, limitations and the next step ID.

Phase acceptance — Report go or hold separately for a private trial and public distribution. Supply evidence for installation, recovery, privacy, signature and user acceptance. Never publish from this prompt.
```

## Step prompts

### 04.01 · Release inventory

```text
EnglishRoad 04.01 — Windows packaging and release. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/04-release.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Compare npm, Cargo, Tauri, lockfiles, EXE metadata and numeric MSI upgrade ordering. Check the two payload hashes differ. Report mismatches without overwriting existing packages.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 04.02 · First installation

```text
EnglishRoad 04.02 — Windows packaging and release. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/04-release.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

On an authorized clean standard-user Windows x64 test machine, install the MSI offline. Verify Start launch and missing-runtime guidance. Distinguish administrative extraction from actual registration.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 04.03 · Portable isolation

```text
EnglishRoad 04.03 — Windows packaging and release. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/04-release.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Extract a clean ZIP to a writable path containing spaces and non-ASCII characters. Create synthetic progress and reopen. Prove the installed profile stayed unchanged. Test a read-only folder with actionable feedback.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 04.04 · Backup and restore

```text
EnglishRoad 04.04 — Windows packaging and release. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/04-release.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Design and test a consistent local SQLite backup with validation, safe cancellation and a rollback copy before restore. Use disposable data. Verify notes, recordings, cards and positions after interruption.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 04.05 · Upgrade

```text
EnglishRoad 04.05 — Windows packaging and release. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/04-release.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Upgrade a populated disposable older profile. Verify schema replay, stable IDs and preserved queue audio. Test refusing a newer schema and recover from the pre-upgrade backup.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 04.06 · Removal

```text
EnglishRoad 04.06 — Windows packaging and release. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/04-release.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Uninstall only the disposable test installation. Check Start entries, app binaries and retained data. Reinstall and confirm the same position returns. Document how to remove private data separately.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 04.07 · Usability acceptance

```text
EnglishRoad 04.07 — Windows packaging and release. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/04-release.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Run a complete keyboard session at 125% and 150% scaling. Check contrast, focus, long filenames, microphone feedback and Anki import. Log exact failures without personal content.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 04.08 · Privacy review

```text
EnglishRoad 04.08 — Windows packaging and release. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/04-release.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Inspect dependencies, build hooks, Git history, EXE paths, MSI actions and ZIP entries. Check for logs, databases, secrets and test media. Scan artifacts and report scanner limitations.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 04.09 · Signing rehearsal

```text
EnglishRoad 04.09 — Windows packaging and release. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/04-release.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Run signature verification in strict mode on internal packages. Confirm unsigned ones fail. Describe trusted publisher, timestamp and EXE-before-MSI order. Never create trust roots or use private credentials without authorization.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 04.10 · Release decision

```text
EnglishRoad 04.10 — Windows packaging and release. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/04-release.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Prepare a release report with checksums, verified versions, rollback steps, known limitations and remaining blockers. Compare the clean-machine results with acceptance criteria. Leave publication to an explicit release request.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```
