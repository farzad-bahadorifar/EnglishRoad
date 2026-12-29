# ADR-003 Offline AnkiConnect Queue & Async Batch Local AI Design

## Decision

Persist each capture as pending before attempting delivery. A future worker will contact AnkiConnect only at http://127.0.0.1:8765. Keep pending cards when Anki is closed. Store the returned note ID and sync time on success. Reconcile ambiguous responses before retrying to avoid duplicate cards. Offer CSV plus audio for manual import.

## Schema 4 offline path

Store the native PCM snapshot and a stable export filename together with the pending row. Enforce one card per segment. On retry, change only its note. Keep the answer and note off the front. Reject malformed filenames and escape text before HTML import. Export into a fresh staging directory, then rename it after writing all files. If interrupted, a .partial directory can contain private media. Ignore incomplete folders and retry with a fresh export. Do not mark the queue delivered automatically. Manual confirmation uses imported, distinct from a future verified AnkiConnect sync with a note ID.

## Optional speech review in v0.2

After recording ends, save the local clip. Run TinyASR or whisper.cpp, pass its text to local Ollama with qwen3:4b-instruct, then use Piper to render the natural version. Keep corrections, natural text and audio associated with the voice session.

## Failure and privacy

Recording stays independent of review. Missing engines leave the recording available. Restrict services to loopback, reject external redirects and never download models. Log event names only. Before enabling background jobs, define durable job states, cancellation and retry tests.

[[ADR-004 Offline practice and delivery roadmap]] · [[EnglishRoad - Project Hub]]
