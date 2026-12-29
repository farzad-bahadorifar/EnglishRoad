# Phase 08 · Natural voice playback

[All phases](README.md) · [Previous](07-feedback.md) · [Next](09-transfer.md)

Planned for v0.2. Voice license review is still required.

## Master prompt

```text
Work on EnglishRoad phase 08, Natural voice playback. Read AGENTS.md, ADR-004, the project hub and this file at docs/engineering-kb/EnglishRoad/prompts/08-piper.md. Follow the shared rules in the prompt index.

Add optional Piper playback for a reviewed natural sentence. Use the session revision contract from phase 7, Rust-owned process execution and existing audio controls. Keep synthetic speech clearly labeled and distinct from a native source.

Inspect the checkout and relevant tests first. Identify the first unmet step below, state the expected learner benefit and one failure to prevent, then implement that step in a reviewable change. If a capability already works, verify it and focus on the next unmet criterion. Do not claim human acceptance from automated results. Finish with evidence, limitations and the next step ID.

Phase acceptance — A learner can listen, retry and recover when a voice is absent. No generated clip replaces an original recording or native card.
```

## Step prompts

### 08.01 · Voice setup

```text
EnglishRoad 08.01 — Natural voice playback. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/08-piper.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

List only reviewed, locally supplied English voices. Show voice and runtime license status separately. Test missing configuration, an unreadable model and an offline first launch.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 08.02 · Text selection

```text
EnglishRoad 08.02 — Natural voice playback. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/08-piper.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Send only the chosen natural sentence after an explicit action. Verify no hidden notes, raw transcript, unrelated context or audio are included. Reject empty and excessive text.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 08.03 · Process boundary

```text
EnglishRoad 08.03 — Natural voice playback. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/08-piper.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Invoke the approved Piper binary without a shell. Pass text as data. Bound output, time and memory. Test quotes, multiline input and cancellation using a harmless fake process.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 08.04 · Audio validation

```text
EnglishRoad 08.04 — Natural voice playback. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/08-piper.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Validate sample rate, channels, duration and nonempty output before playback. Reject truncated WAVs and preserve prior audio when generation fails.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 08.05 · Play controls

```text
EnglishRoad 08.05 — Natural voice playback. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/08-piper.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Offer Play natural version, Stop and Replay with keyboard access. Stop native playback first. Test rapid toggles and focus when synthesis completes.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 08.06 · Pacing

```text
EnglishRoad 08.06 — Natural voice playback. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/08-piper.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Evaluate a small set of speech rates with a short sample. Make normal speed easy to restore. Verify slow playback changes no saved text or native timestamps.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 08.07 · Cache ownership

```text
EnglishRoad 08.07 — Natural voice playback. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/08-piper.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Key generated clips by session revision, voice and rate. Reuse an identical request. Edit one word and prove stale audio cannot play for the revised sentence.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 08.08 · Retry loop

```text
EnglishRoad 08.08 — Natural voice playback. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/08-piper.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

After playback, offer another attempt with an explicit microphone action. Test interruption and ensure the synthetic voice cannot accidentally become the learner recording.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 08.09 · Cleanup

```text
EnglishRoad 08.09 — Natural voice playback. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/08-piper.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Separate disposable generated audio from original recordings. Test a cancelled write, low disk space and user-confirmed cache cleanup on fixtures. Preserve sessions and cards.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 08.10 · Acceptance

```text
EnglishRoad 08.10 — Natural voice playback. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/08-piper.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Check common contractions, numbers, technical vocabulary and punctuation with an authorized voice. Record actual intelligibility separately from automated WAV validity and verify text-only fallback.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```
