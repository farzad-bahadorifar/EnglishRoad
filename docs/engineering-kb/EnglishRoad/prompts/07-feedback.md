# Phase 07 · Speaking feedback

[All phases](README.md) · [Previous](06-ollama.md) · [Next](08-piper.md)

Planned after transcription and local model contracts.

## Master prompt

```text
Work on EnglishRoad phase 07, Speaking feedback. Read AGENTS.md, ADR-004, the project hub and this file at docs/engineering-kb/EnglishRoad/prompts/07-feedback.md. Follow the shared rules in the prompt index.

Build a short Speak & Fix session that saves audio before review. Start with voice_sessions, recorder.rs and the phase 5–6 contracts. Preserve what the learner actually said, correct at most two meaningful errors and encourage one retry.

Inspect the checkout and relevant tests first. Identify the first unmet step below, state the expected learner benefit and one failure to prevent, then implement that step in a reviewable change. If a capability already works, verify it and focus on the next unmet criterion. Do not claim human acceptance from automated results. Finish with evidence, limitations and the next step ID.

Phase acceptance — A two-minute session survives restart, service loss and retry. The learner can distinguish their words, suggested corrections and a natural alternative.
```

## Step prompts

### 07.01 · Start speaking

```text
EnglishRoad 07.01 — Speaking feedback. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/07-feedback.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Give one simple topic, a clear start action and a skip option. Test entering from Start and returning with an existing library. Never request capture on page load.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 07.02 · Longer capture

```text
EnglishRoad 07.02 — Speaking feedback. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/07-feedback.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Add a separate one-to-two-minute speaking mode without changing the 30-second Shadowing cap. Test early stop, cancellation, maximum length and simulated device loss.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 07.03 · Save first

```text
EnglishRoad 07.03 — Speaking feedback. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/07-feedback.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Persist the session and clip before transcription. Test a crash after saving and a full disk before commit. Explain whether a recording is recoverable without exposing its path.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 07.04 · Background work

```text
EnglishRoad 07.04 — Speaking feedback. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/07-feedback.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Define durable queued, running, failed, cancelled and complete states. Resume interrupted jobs safely and deduplicate by session and revision. Test two simultaneous retry requests.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 07.05 · Review transcript

```text
EnglishRoad 07.05 — Speaking feedback. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/07-feedback.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Show the raw transcript and a separate user-edited version. Allow correction of misheard words before coaching. Invalidate outdated feedback without deleting the original recording.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 07.06 · Correction quality

```text
EnglishRoad 07.06 — Speaking feedback. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/07-feedback.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Prioritize one error that changes meaning. Use a short A2-friendly English explanation. Test correct input, ambiguous speech and a deliberate tense error. Permit a no-correction result.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 07.07 · Natural alternative

```text
EnglishRoad 07.07 — Speaking feedback. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/07-feedback.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Display a fluent version separately from the minimal fix. Preserve names, negation, dates and intended meaning. Test examples where a fluent rewrite would change a fact.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 07.08 · Retry practice

```text
EnglishRoad 07.08 — Speaking feedback. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/07-feedback.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Let the learner replay, speak again and compare two attempts. Associate feedback with the correct revision. Verify the original remains accessible after a failed second take.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 07.09 · Optional card

```text
EnglishRoad 07.09 — Speaking feedback. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/07-feedback.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Let the learner explicitly select one useful correction for review. Keep it separate from native Shadowing cards. Verify saving twice creates one local entry and exports no microphone clip by default.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 07.10 · Session recovery

```text
EnglishRoad 07.10 — Speaking feedback. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/07-feedback.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Exercise save, close, reopen, cancel, retry and retell with each engine missing in turn. Verify a late response never overwrites newer edits. Record unresolved learner-facing friction.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```
