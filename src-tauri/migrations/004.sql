-- Existing queue rows retain their original paths and status.
ALTER TABLE anki_queue ADD COLUMN segment_id INTEGER REFERENCES audio_segments(id) ON DELETE SET NULL;
ALTER TABLE anki_queue ADD COLUMN native_pcm BLOB;
CREATE UNIQUE INDEX one_card_per_segment ON anki_queue(segment_id);
CREATE INDEX queue_by_status ON anki_queue(sync_status,id);

-- Each playback reports cumulative time. Replayed or late checkpoints cannot add time twice.
CREATE TABLE listening (
    playback TEXT PRIMARY KEY,
    segment_id INTEGER NOT NULL REFERENCES audio_segments(id) ON DELETE CASCADE,
    elapsed_ms INTEGER NOT NULL CHECK(elapsed_ms BETWEEN 1 AND 86400000),
    local_day TEXT NOT NULL
);
ALTER TABLE app_state ADD COLUMN remainder_ms INTEGER NOT NULL DEFAULT 0;
