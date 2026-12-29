# Phase 01 · Listen and repeat

[All phases](README.md) · [Next](02-recording.md)

Implemented locally. Real episode timing and folder indexing remain open.

## Master prompt

```text
Work on EnglishRoad phase 01, Listen and repeat. Read AGENTS.md, ADR-004, the project hub and this file at docs/engineering-kb/EnglishRoad/prompts/01-practice.md. Follow the shared rules in the prompt index.

Make it possible to open one episode, understand what will play, repeat a sentence without a mouse and resume after an interruption. Trace app.html, app.ts, practice.rs, subtitles.rs and db.rs. Preserve stable segment IDs and notes when media changes.

Inspect the checkout and relevant tests first. Identify the first unmet step below, state the expected learner benefit and one failure to prevent, then implement that step in a reviewable change. If a capability already works, verify it and focus on the next unmet criterion. Do not claim human acceptance from automated results. Finish with evidence, limitations and the next step ID.

Phase acceptance — A first-time learner can reach sentence two, replay it and reopen the same position while offline. Verify one subtitled and one unsubtitled file.
```

## Step prompts

### 01.01 · First play

```text
EnglishRoad 01.01 — Listen and repeat. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/01-practice.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Walk through Start with an empty database. Give Open episode a clear primary action and show one short filename example. Cancel the picker and verify the screen still offers a way forward.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 01.02 · Library

```text
EnglishRoad 01.02 — Listen and repeat. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/01-practice.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Add a scoped folder picker and read-only MP3/WAV scan in Rust. Show counts and skipped files. Scan twice with a locked file and a junction and verify no duplicates or traversal.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 01.03 · Subtitle choice

```text
EnglishRoad 01.03 — Listen and repeat. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/01-practice.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Show which of SRT, VTT or pauses supplied the boundaries. Test matching stems, invalid UTF-8 and overlapping cues. Explain fallback without exposing a path.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 01.04 · Pause quality

```text
EnglishRoad 01.04 — Listen and repeat. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/01-practice.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Evaluate quiet speech, long pauses and continuous speech using synthetic fixtures. Adjust the boundary rule only if it reduces cut words. Show before and after offsets and keep stored clips unchanged.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 01.05 · Controls

```text
EnglishRoad 01.05 — Listen and repeat. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/01-practice.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Make the play and stop state obvious at a glance. Test rapid Space presses, a late decode and switching sources before playback begins. Only the current request may play.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 01.06 · Keyboard

```text
EnglishRoad 01.06 — Listen and repeat. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/01-practice.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Check Tab order, Enter, arrows, Space and Escape. Keep typing inside notes independent from shortcuts. Test a held key, both keyboard layouts and visible focus.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 01.07 · Listen first

```text
EnglishRoad 01.07 — Listen and repeat. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/01-practice.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Keep transcript visibility under learner control across sentence changes. With text hidden, check that the answer is absent from the accessibility tree and that T and F2 restore it.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 01.08 · Progress display

```text
EnglishRoad 01.08 — Listen and repeat. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/01-practice.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Show position and elapsed clip time clearly at narrow width and 150% scaling. Verify first and final boundaries, a long title and a clip shorter than one second.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 01.09 · Recovery

```text
EnglishRoad 01.09 — Listen and repeat. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/01-practice.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Offer a safe way to locate missing media. Validate identity before relinking and keep the original position, cards and notes when the chosen audio differs. Test cancel and retry.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 01.10 · Offline trial

```text
EnglishRoad 01.10 — Listen and repeat. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/01-practice.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Run a cold start through import, repeat, next and restart with networking unavailable. Record actions to first playback, keyboard failures and untested real-audio cases.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```
