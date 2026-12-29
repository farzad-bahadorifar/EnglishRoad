# Phase 06 · Local language model

[All phases](README.md) · [Previous](05-asr.md) · [Next](07-feedback.md)

Planned. The initial CPU settings are hypotheses.

## Master prompt

```text
Work on EnglishRoad phase 06, Local language model. Read AGENTS.md, ADR-004, the project hub and this file at docs/engineering-kb/EnglishRoad/prompts/06-ollama.md. Follow the shared rules in the prompt index.

Connect optional local grammar help through a Rust service boundary. Follow ADR-003 and ADR-004. Evaluate qwen3:4b-instruct as the starting candidate. Keep the rest of the app responsive and functional without a service.

Inspect the checkout and relevant tests first. Identify the first unmet step below, state the expected learner benefit and one failure to prevent, then implement that step in a reviewable change. If a capability already works, verify it and focus on the next unmet criterion. Do not claim human acceptance from automated results. Finish with evidence, limitations and the next step ID.

Phase acceptance — Only authorized loopback endpoints receive selected practice text. Validate cancellation, unusable responses and unavailable models with a local test double.
```

## Step prompts

### 06.01 · Settings

```text
EnglishRoad 06.01 — Local language model. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/06-ollama.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Design an optional local coach setting with clear Off, Checking, Ready and Unavailable states. Test first run without Ollama. Do not start a server or download a model automatically.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 06.02 · Address validation

```text
EnglishRoad 06.02 — Local language model. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/06-ollama.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Restrict the client to localhost and 127.0.0.1 with validated ports. Disable external proxies and redirects. Unit-test misleading hostnames, credentials, IPv6 and invalid ports without sending external traffic.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 06.03 · Availability

```text
EnglishRoad 06.03 — Local language model. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/06-ollama.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Use a bounded local health check and show installed candidates without changing service state. Simulate timeout, incompatible API and empty list. Keep the selected episode accessible.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 06.04 · Privacy boundary

```text
EnglishRoad 06.04 — Local language model. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/06-ollama.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Define a minimal request containing only selected text and the exercise goal. Capture fake requests and verify absence of audio, file paths, vault content, unrelated history and personal identifiers.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 06.05 · Model contract

```text
EnglishRoad 06.05 — Local language model. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/06-ollama.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Define a typed response for one correction, short reason and natural version. Treat model text as untrusted. Test oversized, malformed and HTML-bearing replies without executing content.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 06.06 · CPU baseline

```text
EnglishRoad 06.06 — Local language model. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/06-ollama.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Try 4096 context, 300 response tokens and temperature 0.2 per request. Measure speed and correction quality on synthetic prompts. Leave global Ollama settings unchanged.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 06.07 · Scheduling

```text
EnglishRoad 06.07 — Local language model. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/06-ollama.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Limit concurrent generation and expose cancel and retry. Simulate delayed success after cancellation. Verify a stale response cannot update the newly selected session.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 06.08 · Performance options

```text
EnglishRoad 06.08 — Local language model. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/06-ollama.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Compare a smaller and larger already-installed model under equal conditions when available. Show the speed and quality trade-off in plain English. Preserve the last working selection on failure.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 06.09 · Error recovery

```text
EnglishRoad 06.09 — Local language model. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/06-ollama.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Simulate a stopped service, missing model and interrupted response. Offer a specific next action and keep the learner text available. Verify logs contain fixed events only.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```

### 06.10 · Acceptance

```text
EnglishRoad 06.10 — Local language model. Read the phase brief in docs/engineering-kb/EnglishRoad/prompts/06-ollama.md and shared rules in docs/engineering-kb/EnglishRoad/prompts/README.md. Work only on this step.

Run local service contract tests with an offline stub, then a reviewed real model if available. Report measured results separately. Confirm manual practice still works after disabling the coach.

Run the relevant checks. Report the observed result, changed files and anything that still needs a human trial.
```
