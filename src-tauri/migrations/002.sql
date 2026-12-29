CREATE TABLE episode_positions (
    source_id INTEGER PRIMARY KEY,
    seq_index INTEGER NOT NULL,
    FOREIGN KEY (source_id, seq_index)
        REFERENCES audio_segments(source_id, seq_index) ON DELETE CASCADE
);

INSERT INTO episode_positions(source_id, seq_index)
SELECT g.source_id, g.seq_index FROM audio_segments g
JOIN app_state a ON a.last_source_id = g.source_id AND a.last_segment_index = g.seq_index;

CREATE TRIGGER remember_sentence AFTER UPDATE OF last_source_id, last_segment_index ON app_state
WHEN NEW.last_source_id IS NOT NULL AND NEW.last_segment_index IS NOT NULL
 AND (NEW.last_source_id IS NOT OLD.last_source_id OR NEW.last_segment_index IS NOT OLD.last_segment_index)
BEGIN
    INSERT INTO episode_positions(source_id, seq_index)
    VALUES (NEW.last_source_id, NEW.last_segment_index)
    ON CONFLICT(source_id) DO UPDATE SET seq_index=excluded.seq_index;
END;
