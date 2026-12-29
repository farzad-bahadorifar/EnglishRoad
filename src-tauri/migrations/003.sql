-- One mono, signed 16-bit little-endian 16 kHz take per stable segment.
CREATE TABLE shadow_takes (
    segment_id INTEGER PRIMARY KEY REFERENCES audio_segments(id) ON DELETE CASCADE,
    pcm BLOB NOT NULL CHECK(length(pcm) BETWEEN 8000 AND 960000 AND length(pcm)%2=0)
);
