# ADR-002 Progressive 3-Tier Transcript & Auditory Anki Card Strategy

## Decision

1. Match a sibling SRT or VTT by filename. Validate time ranges before indexing.
2. When usable cues are absent, split on silence locally in Rust. Let learners practice with no text and optionally add a short note.
3. In v0.2, offer one-click offline TinyASR or whisper.cpp enrichment. Update text in place while preserving segment identity, boundaries, notes and progress.

## Review

Queue a local clip with the prompt “Listen & repeat”. Keep the transcript and short note on the reverse only. A transcript is optional. Reject a missing clip path or an answer placed on the front.

## Consequences

Silence can split a phrase incorrectly. Retain the original recording and store offsets separately. Before enabling editable segment notes, add durable note storage through an additive migration. The initial queue stores the note captured with a card.

[[ADR-004 Offline practice and delivery roadmap]] · [[EnglishRoad - Project Hub]]
