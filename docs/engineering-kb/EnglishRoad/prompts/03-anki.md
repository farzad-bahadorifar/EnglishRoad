# Phase 03 · Resume and offline Anki

[All phases](README.md) · [Previous](02-recording.md) · [Next](04-release.md)

Local queue and CSV/WAV export implemented. Real Anki import remains open.

## Master prompt

```text
Work on EnglishRoad phase 03, Resume and offline Anki. Read AGENTS.md, ADR-004, the project hub and this file at docs/engineering-kb/EnglishRoad/prompts/03-anki.md. Follow the shared rules in the prompt index.

Make saving a useful listening card a single reliable action. Trace the transition from app.ts through cards.rs, db.rs and the migrations. Keep the front audio-only and the reverse optional. Preserve each pending card until a deliberate acknowledgement.

Inspect the checkout and relevant tests first. Identify the first unmet step below, state the expected learner benefit and one failure to prevent, then implement that step in a reviewable change. If a capability already works, verify it and focus on the next unmet criterion. Do not claim human acceptance from automated results. Finish with evidence, limitations and the next step ID.

Phase acceptance — Saving twice, losing the original and restarting still yields one playable card. Demonstrate a compatible import in a disposable Anki profile or leave that gate open.
```

## Step prompts

### 03.01 · Resume contract

```text
EnglishRoad 03.01 — Resume and offline Anki. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/03-anki.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Open two episodes, switch tabs and restart. Verify tab, source and zero-based index restore together for each selection. Include empty sources with a voice session and test Start visibility.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 03.02 · Listening time

```text
EnglishRoad 03.02 — Resume and offline Anki. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/03-anki.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Replay cumulative checkpoints in reverse order, across midnight and after a retry. Show only elapsed Shadowing playback. Assert idle time, recording and queue previews add nothing.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 03.03 · Note editing

```text
EnglishRoad 03.03 — Resume and offline Anki. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/03-anki.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Make drafts and saved notes visually distinct. Preserve a draft on failure or sentence change. Test 240 characters, a long paste, Enter to save and S typed inside the field.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 03.04 · Capture

```text
EnglishRoad 03.04 — Resume and offline Anki. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/03-anki.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Give immediate accessible feedback for S. Double-submit during slow decoding. Confirm exactly one row and one native snapshot, with no microphone audio in the payload.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 03.05 · Card preview

```text
EnglishRoad 03.05 — Resume and offline Anki. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/03-anki.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Play the native snapshot without reading the original file. Keep the answer hidden until Show back. Test absent text, an empty note and literal HTML-like subtitle text.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 03.06 · Queue recovery

```text
EnglishRoad 03.06 — Resume and offline Anki. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/03-anki.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Simulate a closed database connection before commit, then restart and retry. Compare counts, snapshot bytes and the previous listening position. Keep older unsupported rows visible.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 03.07 · Export safety

```text
EnglishRoad 03.07 — Resume and offline Anki. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/03-anki.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Use a new private folder, escape HTML and CSV fields and validate generated media names. Simulate a full disk and picker cancellation. Verify pending rows remain unchanged.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 03.08 · Real import

```text
EnglishRoad 03.08 — Resume and offline Anki. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/03-anki.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Use a disposable Anki profile if available. Copy WAVs into collection.media and import the CSV twice with first-field matching. Verify count, autoplay and back content. Never modify a personal deck.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 03.09 · Acknowledgement

```text
EnglishRoad 03.09 — Resume and offline Anki. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/03-anki.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Separate export success from Mark imported. Restore an imported card to pending after restart. Check repeated clicks and ensure an archived note cannot be overwritten accidentally.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 03.10 · End-to-end review

```text
EnglishRoad 03.10 — Resume and offline Anki. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/03-anki.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

From a fresh test profile save, export, remove the source fixture, reopen and preview. Verify only the native WAV and expected CSV fields leave the app. Document any unverified importer behavior.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```
