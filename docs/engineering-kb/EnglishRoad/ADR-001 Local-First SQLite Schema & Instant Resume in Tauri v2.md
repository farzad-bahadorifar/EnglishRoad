# ADR-001 Local-First SQLite Schema & Instant Resume in Tauri v2

## Decision

Store practice in an app-local SQLite database. Rust owns each migration and exposes get_app_state, update_app_state and get_db_health. Angular chooses the view. No practice files need webview filesystem permissions.

## Startup

Enable foreign keys on connection open. Within an immediate transaction, verify a contiguous migration history, apply missing versions and record each version. Refuse unknown versions. Keep one app_state row with ID 1. Count only practice time recorded on the local calendar day.

Show Start when both collections are empty. Otherwise restore the saved tab and resolve the source and zero-based sentence index. A tab change leaves both position fields intact. A new source starts at zero. Migration 002 copies the current valid position into episode_positions. A trigger saves subsequent moves in the same statement as app_state. Returning to a known source restores its own index. Older builds refuse this newer schema.

## Consequences

Local storage works without a network and needs an explicit backup plan. Before schema changes, test replay and rollback with populated data. Test orphan rejection and cascade deletion separately from UI behavior.

[[EnglishRoad - Project Hub]]
