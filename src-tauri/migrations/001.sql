CREATE TABLE app_state (
 id INTEGER PRIMARY KEY CHECK(id=1),
 last_tab TEXT CHECK(last_tab IN ('shadowing','speak','anki','settings')),
 last_source_id INTEGER,
 last_segment_index INTEGER CHECK(last_segment_index>=0),
 today_practiced_sec INTEGER NOT NULL DEFAULT 0 CHECK(today_practiced_sec>=0),
 last_practice_date TEXT,
 settings_json TEXT NOT NULL DEFAULT '{}' CHECK(json_valid(settings_json))
);
INSERT INTO app_state(id) VALUES(1);

CREATE TABLE audio_sources (
 id INTEGER PRIMARY KEY AUTOINCREMENT,
 folder_path TEXT NOT NULL, file_path TEXT NOT NULL UNIQUE, title TEXT NOT NULL,
 duration_ms INTEGER NOT NULL DEFAULT 0,
 transcript_source TEXT NOT NULL DEFAULT 'none', indexed_at TEXT NOT NULL
);
CREATE TABLE audio_segments (
 id INTEGER PRIMARY KEY AUTOINCREMENT,
 source_id INTEGER NOT NULL REFERENCES audio_sources(id) ON DELETE CASCADE,
 seq_index INTEGER NOT NULL CHECK(seq_index>=0),
 start_ms INTEGER NOT NULL CHECK(start_ms>=0), end_ms INTEGER NOT NULL CHECK(end_ms>start_ms),
 transcript TEXT, created_at TEXT NOT NULL,
 UNIQUE(source_id,seq_index)
);
CREATE TABLE anki_queue (
 id INTEGER PRIMARY KEY AUTOINCREMENT,
 origin TEXT NOT NULL, card_type TEXT NOT NULL, front_text TEXT, back_text TEXT,
 note TEXT, audio_clip_path TEXT, sync_status TEXT NOT NULL DEFAULT 'pending',
 anki_note_id TEXT, created_at TEXT NOT NULL, synced_at TEXT,
 CHECK(origin!='shadowing' OR (length(trim(coalesce(audio_clip_path,'')))>0
 AND coalesce(front_text,'') IN ('','Listen & repeat')))
);
CREATE TABLE voice_sessions (
 id INTEGER PRIMARY KEY AUTOINCREMENT, topic TEXT, duration_ms INTEGER NOT NULL DEFAULT 0,
 user_audio_path TEXT, transcript TEXT, feedback_json TEXT, natural_text TEXT,
 natural_audio_path TEXT, created_at TEXT NOT NULL
);
