# Phase 02 · Record and compare

[All phases](README.md) · [Previous](01-practice.md) · [Next](03-anki.md)

Implemented with synthetic capture tests. On-site microphone acceptance is pending.

## Master prompt

```text
Work on EnglishRoad phase 02, Record and compare. Read AGENTS.md, ADR-004, the project hub and this file at docs/engineering-kb/EnglishRoad/prompts/02-recording.md. Follow the shared rules in the prompt index.

Help a learner hear the difference between the native clip and their own take. Review recorder.rs, app.ts and Windows recording acceptance.md. Make microphone use explicit, bounded and reversible. Only use simulated input unless the operator has expressly authorized real capture.

Inspect the checkout and relevant tests first. Identify the first unmet step below, state the expected learner benefit and one failure to prevent, then implement that step in a reviewable change. If a capability already works, verify it and focus on the next unmet criterion. Do not claim human acceptance from automated results. Finish with evidence, limitations and the next step ID.

Phase acceptance — A cancelled or failed retry leaves the previous take playable. Comparison plays Native then Me once. Record hardware acceptance separately.
```

## Step prompts

### 02.01 · Consent and readiness

```text
EnglishRoad 02.01 — Record and compare. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/02-recording.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Show which input will be used before Record. Verify startup, focus changes and native playback never activate the microphone. Keep the action disabled when there is no sentence.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 02.02 · Capture state

```text
EnglishRoad 02.02 — Record and compare. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/02-recording.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Distinguish opening, live recording and saving with text plus a timer. Simulate delayed readiness followed by Escape. Confirm the capture ends and no late timer starts.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 02.03 · Input feedback

```text
EnglishRoad 02.03 — Record and compare. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/02-recording.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Add a local level indicator based on bounded amplitude samples. Expose a text equivalent for quiet and clipped input. Feed silence and peaks and verify no samples enter logs.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 02.04 · Device failure

```text
EnglishRoad 02.04 — Record and compare. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/02-recording.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Simulate a missing device, denied access and a disconnect halfway through. Show a short recovery action for each and verify a fresh attempt succeeds without reopening the app.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 02.05 · Take quality

```text
EnglishRoad 02.05 — Record and compare. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/02-recording.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Test short clicks, quiet speech and long silence against the rejection rule. Explain rejected attempts in plain English. Preserve the previous take after all rejected inputs.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 02.06 · End conditions

```text
EnglishRoad 02.06 — Record and compare. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/02-recording.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Test the 30-second limit, R twice, Escape, blur and close during capture. Ensure Rust releases the stream even if a UI callback never arrives and only one take can commit.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 02.07 · Comparison

```text
EnglishRoad 02.07 — Record and compare. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/02-recording.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Make the current speaker clear to screen readers and sighted learners. With Loop enabled, assert Native then Me exactly once. Stop during either half and confirm no delayed restart.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 02.08 · Replacement

```text
EnglishRoad 02.08 — Record and compare. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/02-recording.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Clarify that a valid retry replaces the saved take. Inject a failed SQLite write after a good recording. Reopen the database and compare the old bytes with the original fixture.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 02.09 · Deletion

```text
EnglishRoad 02.09 — Record and compare. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/02-recording.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Make Keep the safe choice in the confirmation. Test dismissal, confirmed deletion and restart. Verify a different sentence and its queued native card are unaffected.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 02.10 · Hardware trial

```text
EnglishRoad 02.10 — Record and compare. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/02-recording.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Run the synthetic suite and prepare an authorized headphone trial for clipping, delay, device release and intelligibility. Record observations in the acceptance checklist and leave unperformed checks open.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```
