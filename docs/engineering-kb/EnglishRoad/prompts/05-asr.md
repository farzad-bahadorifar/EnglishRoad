# Phase 05 · Offline transcription

[All phases](README.md) · [Previous](04-release.md) · [Next](06-ollama.md)

Planned experiment. No engine has passed learner-specific acceptance.

## Master prompt

```text
Work on EnglishRoad phase 05, Offline transcription. Read AGENTS.md, ADR-004, the project hub and this file at docs/engineering-kb/EnglishRoad/prompts/05-asr.md. Follow the shared rules in the prompt index.

Evaluate TinyASR en-fa and whisper.cpp base.en for optional offline enrichment. Start with ADR-002 and ADR-004, subtitles.rs and practice.rs. Protect deliberate learner errors, curated text and stable boundaries. Use only authorized local assets and clearly label automatic text.

Inspect the checkout and relevant tests first. Identify the first unmet step below, state the expected learner benefit and one failure to prevent, then implement that step in a reviewable change. If a capability already works, verify it and focus on the next unmet criterion. Do not claim human acceptance from automated results. Finish with evidence, limitations and the next step ID.

Phase acceptance — A measured comparison explains the choice or leaves it open. Missing engines still permit listening, recording and manual notes.
```

## Step prompts

### 05.01 · Input contract

```text
EnglishRoad 05.01 — Offline transcription. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/05-asr.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Define a Rust recognizer interface for bounded mono samples, language, cancellation and timestamped results. Test with a fake returning malformed offsets and preserve the original segment.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 05.02 · Evaluation set

```text
EnglishRoad 05.02 — Offline transcription. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/05-asr.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Specify twenty consented clips including pauses, accents and deliberate errors. Keep raw media and reference text outside Git. Test the scoring code with synthetic examples before measuring engines.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 05.03 · Model setup

```text
EnglishRoad 05.03 — Offline transcription. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/05-asr.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Show local availability, supported formats and actionable missing-model guidance. Inspect runtime and model licenses and hashes independently. Verify startup makes no downloads or outbound requests.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 05.04 · TinyASR adapter

```text
EnglishRoad 05.04 — Offline transcription. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/05-asr.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Implement a narrowly scoped local adapter if the reviewed runtime is available. Bound inputs and execution time. Check empty output, mixed-language speech and cancellation. Label synthetic evidence explicitly.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 05.05 · Whisper adapter

```text
EnglishRoad 05.05 — Offline transcription. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/05-asr.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Implement the same contract for reviewed whisper.cpp base.en assets. Use explicit arguments and a bounded process lifetime. Test a filename containing spaces and a stalled process.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 05.06 · Accuracy

```text
EnglishRoad 05.06 — Offline transcription. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/05-asr.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Compute word error rate and separately count deliberate grammar errors preserved. Include examples where transcription silently fixes an error. Never turn transcript mismatch into a pronunciation score.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 05.07 · Performance

```text
EnglishRoad 05.07 — Offline transcription. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/05-asr.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Measure cold and warm latency, peak memory and UI responsiveness on each available CPU. Use the same clips and report model version and settings. Mark missing devices unmeasured.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 05.08 · Transcript review

```text
EnglishRoad 05.08 — Offline transcription. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/05-asr.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Offer an optional editable draft with Accept and Discard. Keep SRT/VTT and manual notes intact. Navigate away before completion and confirm the draft stays attached to its original segment.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 05.09 · Safe enrichment

```text
EnglishRoad 05.09 — Offline transcription. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/05-asr.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Commit accepted text in one transaction without changing IDs, offsets, saved position or queued card snapshots. Inject a failed write and retry. Compare stored data before and after.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 05.10 · Selection

```text
EnglishRoad 05.10 — Offline transcription. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/05-asr.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Summarize measured accuracy, preserved mistakes, speed, licensing and memory. Recommend a default only if evidence supports it. Re-run the practice loop with no recognizer installed.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```
