# Phase 09 · Transfer progress

[All phases](README.md) · [Previous](08-piper.md) · [Next](10-practice-modes.md)

Planned after the local practice loop. No cloud synchronization.

## Master prompt

```text
Work on EnglishRoad phase 09, Transfer progress. Read AGENTS.md, ADR-004, the project hub and this file at docs/engineering-kb/EnglishRoad/prompts/09-transfer.md. Follow the shared rules in the prompt index.

Design an explicit offline transfer between two independent installations. Review db.rs, migrations, cards.rs and portable profile boundaries. Use synthetic profiles. Default to minimal progress data with no recordings, machine paths or unrelated files.

Inspect the checkout and relevant tests first. Identify the first unmet step below, state the expected learner benefit and one failure to prevent, then implement that step in a reviewable change. If a capability already works, verify it and focus on the next unmet criterion. Do not claim human acceptance from automated results. Finish with evidence, limitations and the next step ID.

Phase acceptance — Importing an identical package twice changes nothing on the second pass. Conflicts are visible, both devices retain their work and rollback is demonstrated.
```

## Step prompts

### 09.01 · Data map

```text
EnglishRoad 09.01 — Transfer progress. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/09-transfer.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

List fields needed for position, notes, queue status and history. Classify recordings, native clips and paths separately. Show a default preview that excludes private media and warns about free-text notes.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 09.02 · Stable identity

```text
EnglishRoad 09.02 — Transfer progress. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/09-transfer.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Design device-independent IDs without relying on local row numbers or absolute paths. Test identical filenames with different audio and one episode stored in two places.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 09.03 · Format

```text
EnglishRoad 09.03 — Transfer progress. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/09-transfer.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Define a versioned manifest with explicit limits and compatibility checks. Validate count, size and integrity before database writes. Reject unknown newer formats with recovery guidance.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 09.04 · Export preview

```text
EnglishRoad 09.04 — Transfer progress. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/09-transfer.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Offer a concise summary of included and excluded fields. Require explicit selection for optional recordings. Cancel at the picker and verify no partial package or changed status.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 09.05 · Safe unpacking

```text
EnglishRoad 09.05 — Transfer progress. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/09-transfer.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Validate all entries before extraction. Reject traversal, links, duplicate names and excessive expansion. Use isolated synthetic fixtures and show a useful error without logging filenames.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 09.06 · Match sources

```text
EnglishRoad 09.06 — Transfer progress. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/09-transfer.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Let the learner locate equivalent media locally. Show unresolved episodes separately. Reject a mismatched duration or identity and preserve existing mappings.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 09.07 · Resolve conflicts

```text
EnglishRoad 09.07 — Transfer progress. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/09-transfer.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Preview differences when a note changed on both machines or a card was imported on only one. Offer keep, replace or preserve both where appropriate. Avoid silently choosing the largest sentence number.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 09.08 · Merge

```text
EnglishRoad 09.08 — Transfer progress. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/09-transfer.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Create and verify a recovery copy before a transactional merge. Inject a failure halfway through and prove the prior profile remains usable with foreign keys enabled.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 09.09 · Retry

```text
EnglishRoad 09.09 — Transfer progress. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/09-transfer.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Import the same package twice and then an older package. Compare card IDs, listening totals, notes and recording counts. Verify old state cannot silently roll back newer practice.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 09.10 · Two-device trial

```text
EnglishRoad 09.10 — Transfer progress. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/09-transfer.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Use two disposable profiles to export, import, practice independently and merge back. Reopen offline. Record unresolved conflicts, restoration steps and exactly which private fields crossed the boundary.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```
