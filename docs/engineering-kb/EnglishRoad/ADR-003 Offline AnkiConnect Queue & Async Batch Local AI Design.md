# ADR-003 Offline AnkiConnect Queue & Async Batch Local AI Design

## Decision

Persist each capture as pending before attempting delivery. A future worker will contact AnkiConnect only at http://127.0.0.1:8765. Keep pending cards when Anki is closed. Store the returned note ID and sync time on success. Reconcile ambiguous responses before retrying to avoid duplicate cards. Offer CSV plus audio for manual import.

## Optional speech review in v0.2

After recording ends, save the local clip. Run whisper.cpp, pass its text to a local 7B or 8B OpenAI-compatible or Ollama service, then use Piper to render the natural version. Keep corrections, natural text and audio associated with the voice session.

## Failure and privacy

Recording stays independent of review. Missing engines leave the recording available. Restrict services to loopback, reject external redirects and never download models. Log event names only. Before enabling background jobs, define durable job states, cancellation and retry tests.

[[EnglishRoad - Project Hub]]
