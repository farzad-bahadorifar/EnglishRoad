# ADR-004 Offline practice and delivery roadmap

Accepted direction. Hardware performance, model quality and redistribution remain unverified. This revises the engine choices in ADR-002 and ADR-003.

## Delivery order

1. **Listen and repeat.** In Rust, index user-selected MP3/WAV files read-only. Prefer matching SRT, then VTT, then silence boundaries. Keep stable IDs on rescan. Play one sentence, repeat and navigate by keyboard.
2. **Compare.** Record locally and play Native then Me. Keep the original if recording or review fails.
3. **Resume.** Verify tab, source and sentence together across restarts, missing media and retries. Capture audio-first cards, queue locally and export CSV with audio.
4. **Package v0.1.** Test portable and installed Windows builds offline, including upgrades and recovery without models.
5. **Evaluate ASR.** Compare TinyASR en-fa and whisper.cpp base.en on 20 consented clips including pauses, accents and deliberate grammar errors. Measure latency, memory, word errors and preservation of learner mistakes. Transcription cannot establish pronunciation quality.
6. **Connect Ollama locally.** Start with qwen3:4b-instruct on CPU. Test 4096 context, temperature 0.2 and 300 output tokens per request. Try 1.7B under pressure or 7B if quality requires it.
7. **Review after recording.** Save audio first. Queue cancellable, retryable work keyed by session. Keep raw text, one or two corrections and a natural English version separate.
8. **Finish v0.2.** Offer Piper playback and retry. Missing engines must leave manual practice usable.
9. **Transfer progress.** Design explicit offline export and transactional merge with stable IDs, backups and duplicate-import tests. Exclude recordings by default. Never copy a live database.
10. **Extend practice.** Explore active grammar, technical interviews and recurring mistakes. Keep sessions short and optional.

## Boundaries

Rust owns audio, paths and services. Allow only localhost or 127.0.0.1 and reject external redirects. No model downloads, cloud sync, vault access or transcript logging. Share model weights only. Keep prompts and session data separate. Review engine licenses, model and voice licenses, hashes and Windows compatibility before distribution.

- [TinyASR runtime](https://github.com/dkaraush/tinyasr) and [weights](https://huggingface.co/TelegramMessenger/TinyASR)
- [whisper.cpp](https://github.com/ggml-org/whisper.cpp) and [Ollama model](https://ollama.com/library/qwen3:4b-instruct)

[[EnglishRoad - Project Hub]]
