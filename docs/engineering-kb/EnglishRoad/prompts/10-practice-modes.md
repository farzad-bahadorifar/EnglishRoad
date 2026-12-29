# Phase 10 · Applied English practice

[All phases](README.md) · [Previous](09-transfer.md)

Exploratory after core reliability. Keep each exercise optional.

## Master prompt

```text
Work on EnglishRoad phase 10, Applied English practice. Read AGENTS.md, ADR-004, the project hub and this file at docs/engineering-kb/EnglishRoad/prompts/10-practice-modes.md. Follow the shared rules in the prompt index.

Turn the existing listening and speaking loop into short English exercises for sentence formation and technical interviews. Use fictional examples and plain English. Reuse playback, saved attempts and local review. Avoid punitive streaks, accounts, planners and a new spaced repetition system.

Inspect the checkout and relevant tests first. Identify the first unmet step below, state the expected learner benefit and one failure to prevent, then implement that step in a reviewable change. If a capability already works, verify it and focus on the next unmet criterion. Do not claim human acceptance from automated results. Finish with evidence, limitations and the next step ID.

Phase acceptance — A learner can finish a short exercise with one useful correction and a retry. Demonstrate a complete session offline with optional AI disabled.
```

## Step prompts

### 10.01 · Choose a goal

```text
EnglishRoad 10.01 — Applied English practice. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/10-practice-modes.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Prototype a small choice among grammar, retelling and interview practice. Keep Resume prominent. Verify a returning learner reaches the saved sentence without choosing a new task.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 10.02 · Short session

```text
EnglishRoad 10.02 — Applied English practice. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/10-practice-modes.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Create a five-minute path with three sentences, one spoken answer and one correction. Let the learner stop early without penalty. Verify reopening preserves the last completed action.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 10.03 · Grammar contrast

```text
EnglishRoad 10.03 — Applied English practice. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/10-practice-modes.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Use original examples contrasting a finished past event with experience up to now. Ask for a personal sentence and accept multiple valid answers. Include a manual self-check when AI is absent.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 10.04 · Retelling

```text
EnglishRoad 10.04 — Applied English practice. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/10-practice-modes.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Let the learner hear one local clip, hide the transcript and retell the idea. Offer a reveal and retry. Verify the source position survives returning from the recording.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 10.05 · Vocabulary in context

```text
EnglishRoad 10.05 — Applied English practice. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/10-practice-modes.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Let the learner select a short phrase and use it in a new sentence. Preserve their example separately from the native transcript. Test saving twice and editing the note.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 10.06 · Technical interview

```text
EnglishRoad 10.06 — Applied English practice. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/10-practice-modes.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Present one fictional debugging question at a time. Offer a short structure for context, action and result. Test a retry without revealing a model answer prematurely or collecting company details.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 10.07 · Feedback depth

```text
EnglishRoad 10.07 — Applied English practice. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/10-practice-modes.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Default to plain English and one actionable correction. Make a more advanced alternative optional. Test an already-correct answer and avoid assigning unsupported proficiency scores.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 10.08 · Recurring mistakes

```text
EnglishRoad 10.08 — Applied English practice. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/10-practice-modes.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Group only learner-confirmed examples by topic. Allow dismissing a mistaken label. Verify duplicate retries do not inflate counts and sparse data produces no misleading trend.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 10.09 · Weekly review

```text
EnglishRoad 10.09 — Applied English practice. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/10-practice-modes.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Show a compact local summary of listening time, saved phrases and retried topics. Let the learner reopen one example. Test an empty week and avoid streak penalties or guilt messaging.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 10.10 · Usability trial

```text
EnglishRoad 10.10 — Applied English practice. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/10-practice-modes.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Plan a first-use and returning-user trial with short and extended sessions. Measure successful completion, help needed and one learner-reported improvement. Separate observed results from hypotheses and prioritize the next fix.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```
