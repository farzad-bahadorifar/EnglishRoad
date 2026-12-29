# EnglishRoad improvement prompts

Ten product phases from [ADR-004](../ADR-004%20Offline%20practice%20and%20delivery%20roadmap.md). Each file contains one master prompt and ten standalone step prompts. The seven engineering scorecard stages in AGENTS.md track a separate review process.

## Where to start

For the alpha 2 home trial start with [04.01](04-release.md#0401--release-inventory), then 04.02 and 04.03 on a disposable account. Revisit 01.10 for an actual episode, 02.10 for microphone quality and 03.08 for an Anki import. Record the results before deciding whether to advance to beta. Phases 05–10 are future work.

| Phase | Goal | Starting point |
| --- | --- | --- |
| 01 | [Listen and repeat](01-practice.md) | Implemented locally. Real episode timing and folder indexing remain open. |
| 02 | [Record and compare](02-recording.md) | Implemented with synthetic capture tests. On-site microphone acceptance is pending. |
| 03 | [Resume and offline Anki](03-anki.md) | Local queue and CSV/WAV export implemented. Real Anki import remains open. |
| 04 | [Windows packaging and release](04-release.md) | Alpha 2 packages built locally. Clean-machine acceptance and trusted signing remain open. |
| 05 | [Offline transcription](05-asr.md) | Planned experiment. No engine has passed learner-specific acceptance. |
| 06 | [Local language model](06-ollama.md) | Planned. The initial CPU settings are hypotheses. |
| 07 | [Speaking feedback](07-feedback.md) | Planned after transcription and local model contracts. |
| 08 | [Natural voice playback](08-piper.md) | Planned for v0.2. Voice license review is still required. |
| 09 | [Transfer progress](09-transfer.md) | Planned after the local practice loop. No cloud synchronization. |
| 10 | [Applied English practice](10-practice-modes.md) | Exploratory after core reliability. Keep each exercise optional. |

## How to use the prompts

Open a phase and copy its master prompt for an assessment and the first unmet change. For a targeted task, copy a single numbered block instead. In a fresh chat, point the agent to this index and the matching file above. The master describes the scope. A numbered prompt limits work to one step. Do not assume unchecked features exist or treat a prompt as evidence of completion.

## Shared rules

- Read AGENTS.md, the selected phase brief, relevant ADRs, code and tests. Distinguish the checkout, an installed version and a published release. Predict what happens on retry or interruption.
- Start from one learner action and a measurable outcome. Keep English copy short. Provide keyboard access, visible focus, understandable empty states and recovery for failure. Preserve offline manual practice with optional engines disabled.
- Use Angular standalone components for presentation and Rust for scoped I/O, audio, storage and local services. Only allow localhost or 127.0.0.1. Reject external redirects. Do not download models. Keep user text, paths, recordings, keys and private data out of logs and Git.
- Inspect untrusted inputs before execution. Use disposable profiles and synthetic fixtures. Append numbered transactional migrations, enable foreign keys on every connection and test upgrade, replay and failure. Back up before destructive changes.
- Work within the selected step. Do not publish, send files, enable microphones, install software or alter real user profiles based on this library alone. Follow the operator's current authorization.
- Run relevant checks from [README](../../../../README.md). For packaging follow [Windows packaging](../Windows%20packaging.md). Update affected documentation and record remaining uncertainty in the [project hub](../EnglishRoad%20-%20Project%20Hub.md).

## Evidence template

| Step | Build and environment | Learner action | Expected | Observed | Recovery check | Human review |
| --- | --- | --- | --- | --- | --- | --- |
| 04.02 | Candidate on disposable Windows profile | Launch from Start | Offline first screen | Pending | Reopen after closing | Pending |

Use pass, fail or unverified for each observation. Never include machine paths, recordings or real learner examples.
