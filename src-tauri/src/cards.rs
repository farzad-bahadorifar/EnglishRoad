use crate::{
    practice::{self, Cache},
    Store,
};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use std::{fs, io::Write, path::Path};
use tauri::{ipc::Response, AppHandle, Manager, State};

type Result<T> = std::result::Result<T, &'static str>;

fn progress(
    db: &mut Connection,
    segment: i64,
    playback: &str,
    elapsed: i64,
) -> rusqlite::Result<i64> {
    if playback.is_empty() || playback.len() > 64 || !(1..=86400000).contains(&elapsed) {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let (day, mut total): (String, i64) = tx.query_row(
        "SELECT date('now','localtime'),CASE WHEN last_practice_date=date('now','localtime')
         THEN today_practiced_sec*1000+remainder_ms ELSE 0 END FROM app_state WHERE id=1",
        [],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    let previous: Option<(i64, i64)> = tx
        .query_row(
            "SELECT segment_id,elapsed_ms FROM listening WHERE playback=?",
            [playback],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;
    let (owner, last) = previous.unwrap_or((segment, 0));
    if owner != segment {
        return Err(rusqlite::Error::InvalidQuery);
    }
    if elapsed > last {
        total += elapsed - last;
        tx.execute("INSERT INTO listening(playback,segment_id,elapsed_ms,local_day) VALUES(?,?,?,?)
            ON CONFLICT(playback) DO UPDATE SET elapsed_ms=excluded.elapsed_ms,local_day=excluded.local_day",
            params![playback,segment,elapsed,day])?;
        tx.execute("UPDATE app_state SET last_practice_date=?,today_practiced_sec=?,remainder_ms=? WHERE id=1",
            params![day,total/1000,total%1000])?;
    }
    tx.commit()?;
    Ok(total / 1000)
}

#[tauri::command]
pub fn checkpoint(
    store: State<'_, Store>,
    segment: i64,
    playback: String,
    elapsed: i64,
) -> Result<i64> {
    progress(
        &mut *store.lock().map_err(|_| "storage")?,
        segment,
        &playback,
        elapsed,
    )
    .map_err(|_| "storage")
}

fn valid(clip: &[u8]) -> Result<u32> {
    if clip.len() < 6 || clip.len() % 2 != 0 || clip.len() > 172800004 {
        return Err("clip");
    }
    let rate = u32::from_le_bytes(clip[..4].try_into().map_err(|_| "clip")?);
    if !(8000..=48000).contains(&rate) {
        return Err("clip");
    }
    Ok(rate)
}

fn enqueue(store: &Store, cache: &Cache, id: i64, note: &str) -> Result<()> {
    let note = note.trim();
    if note.chars().count() > 240 || note.chars().any(char::is_control) {
        return Err("note");
    }
    let (source,index,existing):(i64,i64,bool)=store.lock().map_err(|_|"storage")?.query_row(
        "SELECT source_id,seq_index,EXISTS(SELECT 1 FROM anki_queue WHERE segment_id=g.id AND native_pcm IS NOT NULL)
         FROM audio_segments g WHERE g.id=?",[id],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).map_err(|_|"selection")?;
    // Decode without holding SQLite. Reuse an existing snapshot even if the source moved.
    let clip = if existing {
        None
    } else {
        let bytes = practice::sentence(store, cache, source, index)?;
        valid(&bytes)?;
        Some(bytes)
    };
    let mut db = store.lock().map_err(|_| "storage")?;
    let tx = db
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(|_| "storage")?;
    let changed=tx.execute("UPDATE anki_queue SET note=?1 WHERE segment_id=?2 AND sync_status='pending' AND native_pcm IS NOT NULL",
        params![note,id]).map_err(|_|"storage")?;
    if changed == 0 {
        let bytes = clip.ok_or("archived")?;
        let n=tx.execute("INSERT INTO anki_queue(origin,card_type,front_text,back_text,note,audio_clip_path,created_at,segment_id,native_pcm)
            SELECT 'shadowing','audio','Listen & repeat',transcript,?1,'er_'||lower(hex(randomblob(16)))||'.wav',CURRENT_TIMESTAMP,id,?2
            FROM audio_segments WHERE id=?3 AND source_id=?4 AND seq_index=?5",
            params![note,bytes,id,source,index]).map_err(|_|"storage")?;
        if n != 1 {
            return Err("selection");
        }
    }
    tx.commit().map_err(|_| "storage")
}

#[tauri::command]
pub async fn save_card(app: AppHandle, id: i64, note: String) -> Result<()> {
    tauri::async_runtime::spawn_blocking(move || {
        enqueue(&app.state::<Store>(), &app.state::<Cache>(), id, &note)
    })
    .await
    .map_err(|_| "storage")?
}

fn audio(db: &Connection, id: i64) -> Result<Vec<u8>> {
    let clip: Vec<u8> = db
        .query_row(
            "SELECT native_pcm FROM anki_queue WHERE id=? AND origin='shadowing'",
            [id],
            |r| r.get(0),
        )
        .map_err(|_| "clip")?;
    valid(&clip)?;
    Ok(clip)
}

#[tauri::command]
pub fn card_audio(store: State<'_, Store>, id: i64) -> Result<Response> {
    audio(&*store.lock().map_err(|_| "storage")?, id).map(Response::new)
}

fn mark(db: &Connection, id: i64, imported: bool) -> Result<()> {
    let status = if imported { "imported" } else { "pending" };
    let n=db.execute("UPDATE anki_queue SET sync_status=?1 WHERE id=?2 AND native_pcm IS NOT NULL AND sync_status IN ('pending','imported')",
        params![status,id]).map_err(|_|"storage")?;
    if n == 1 {
        Ok(())
    } else {
        Err("clip")
    }
}

#[tauri::command]
pub fn mark_imported(store: State<'_, Store>, id: i64, imported: bool) -> Result<()> {
    mark(&*store.lock().map_err(|_| "storage")?, id, imported)
}

fn write_wav(mut file: impl Write, clip: &[u8]) -> std::io::Result<()> {
    let rate = valid(clip).map_err(std::io::Error::other)?;
    let size = (clip.len() - 4) as u32;
    file.write_all(b"RIFF")?;
    file.write_all(&(36 + size).to_le_bytes())?;
    file.write_all(b"WAVEfmt \x10\0\0\0\x01\0\x01\0")?;
    file.write_all(&rate.to_le_bytes())?;
    file.write_all(&(2 * rate).to_le_bytes())?;
    file.write_all(b"\x02\0\x10\0data")?;
    file.write_all(&size.to_le_bytes())?;
    file.write_all(&clip[4..])
}

fn html(text: &str) -> String {
    // Do not let subtitle markup, sound tags or template syntax become active.
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('[', "&#91;")
        .replace(']', "&#93;")
        .replace('{', "&#123;")
        .replace('}', "&#125;")
        .replace(['\n', '\r'], " ")
}

fn row(name: &str, text: &str, note: &str) -> Result<String> {
    let key = name
        .strip_prefix("er_")
        .and_then(|s| s.strip_suffix(".wav"))
        .ok_or("clip")?;
    if key.len() != 32 || !key.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("clip");
    }
    let back = [text, note]
        .into_iter()
        .filter(|v| !v.trim().is_empty())
        .map(html)
        .collect::<Vec<_>>()
        .join("<br>");
    Ok(format!("\"[sound:{name}]\",\"<div>{back}</div>\"\r\n"))
}

fn export(store: &Store, parent: &Path) -> Result<String> {
    practice::check_local(parent)?;
    let db = store.lock().map_err(|_| "storage")?;
    let suffix: String = db
        .query_row("SELECT lower(hex(randomblob(6)))", [], |r| r.get(0))
        .map_err(|_| "storage")?;
    let mut stmt = db
        .prepare(
            "SELECT id,audio_clip_path,coalesce(back_text,''),coalesce(note,'') FROM anki_queue
        WHERE native_pcm IS NOT NULL AND origin='shadowing' AND sync_status='pending' ORDER BY id",
        )
        .map_err(|_| "storage")?;
    let items = stmt
        .query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
            ))
        })
        .map_err(|_| "storage")?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|_| "storage")?;
    drop(stmt);
    drop(db);
    if items.is_empty() {
        return Err("empty");
    }
    let folder = format!("EnglishRoad-{suffix}");
    let draft = parent.join(format!(".{folder}.partial"));
    fs::create_dir(&draft).map_err(|_| "export")?;
    let media = draft.join("media");
    fs::create_dir(&media).map_err(|_| "export")?;
    let mut csv = fs::File::create_new(draft.join("cards.csv")).map_err(|_| "export")?;
    csv.write_all(b"#separator:Comma\r\n#html:true\r\n#columns:Front,Back\r\n")
        .map_err(|_| "export")?;
    for (id, name, text, note) in items {
        let line = row(&name, &text, &note)?;
        let clip = audio(&*store.lock().map_err(|_| "storage")?, id)?;
        let file = fs::File::create_new(media.join(name)).map_err(|_| "export")?;
        write_wav(&file, &clip)
            .and_then(|_| file.sync_all())
            .map_err(|_| "export")?;
        csv.write_all(line.as_bytes()).map_err(|_| "export")?;
    }
    csv.sync_all().map_err(|_| "export")?;
    drop(csv);
    fs::rename(draft, parent.join(&folder)).map_err(|_| "export")?;
    Ok(folder)
}

#[tauri::command]
pub async fn export_cards(app: AppHandle) -> Result<Option<String>> {
    #[cfg(windows)]
    return tauri::async_runtime::spawn_blocking(move || {
        let folder = std::thread::spawn(practice::native::export_folder)
            .join()
            .map_err(|_| "export")?
            .map_err(|_| "export")?;
        folder
            .map(|p| export(&app.state::<Store>(), &p))
            .transpose()
    })
    .await
    .map_err(|_| "export")?;
    #[cfg(not(windows))]
    Err("platform")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;
    fn fresh() -> Connection {
        let mut db = Connection::open_in_memory().unwrap();
        crate::db::migrate(&mut db).unwrap();
        db.execute_batch("INSERT INTO audio_sources(folder_path,file_path,title,indexed_at) VALUES('sample','demo.wav','Demo','now');
            INSERT INTO audio_segments(source_id,seq_index,start_ms,end_ms,created_at) VALUES(1,0,0,500,'now'),(1,1,500,900,'now');
            UPDATE app_state SET last_tab='shadowing',last_source_id=1,last_segment_index=1").unwrap();
        db
    }
    #[test]
    fn checkpoints_replay_out_of_order_and_roll_over() {
        let mut db = fresh();
        for elapsed in [1650, 1650, 350] {
            assert_eq!(progress(&mut db, 1, "play", elapsed).unwrap(), 1)
        }
        assert_eq!(progress(&mut db, 1, "again", 450).unwrap(), 2);
        assert!(progress(&mut db, 2, "play", 2200).is_err());
        assert_eq!(crate::db::state(&db).unwrap()["todaySeconds"], 2);
        db.execute("UPDATE app_state SET last_practice_date='2000-01-01'", [])
            .unwrap();
        assert_eq!(progress(&mut db, 1, "play", 2600).unwrap(), 0);
        assert_eq!(progress(&mut db, 2, "new", 100).unwrap(), 1);
        assert_eq!(crate::db::state(&db).unwrap()["segment"]["index"], 1);
    }
    #[test]
    fn interrupted_status_change_preserves_committed_progress_and_queue() {
        let path = std::env::temp_dir().join(format!(
            "er-interrupt-{}-{}.sqlite",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let mut db = Connection::open(&path).unwrap();
        crate::db::migrate(&mut db).unwrap();
        db.execute_batch("INSERT INTO audio_sources(folder_path,file_path,title,indexed_at) VALUES('sample','demo.wav','Demo','now');
            INSERT INTO audio_segments(source_id,seq_index,start_ms,end_ms,created_at) VALUES(1,0,0,500,'now');
            UPDATE app_state SET last_tab='anki',last_source_id=1,last_segment_index=0;
            INSERT INTO anki_queue(origin,card_type,front_text,audio_clip_path,created_at,segment_id,native_pcm)
            VALUES('shadowing','audio','Listen & repeat','er_00000000000000000000000000000000.wav',CURRENT_TIMESTAMP,1,X'401F00000100')").unwrap();
        progress(&mut db, 1, "saved", 3120).unwrap();
        db.execute_batch("BEGIN IMMEDIATE").unwrap();
        mark(&db, 1, true).unwrap();
        db.execute_batch("UPDATE app_state SET today_practiced_sec=0")
            .unwrap();
        // Close with an uncommitted transaction to exercise SQLite rollback on disconnect.
        drop(db);
        let mut db = Connection::open(&path).unwrap();
        crate::db::migrate(&mut db).unwrap();
        let state = crate::db::state(&db).unwrap();
        assert_eq!(state["lastTab"], "anki");
        assert_eq!(state["pending"], 1);
        assert_eq!(state["todaySeconds"], 3);
        assert_eq!(audio(&db, 1).unwrap().len(), 6);
        assert_eq!(progress(&mut db, 1, "saved", 3120).unwrap(), 3);
        drop(db);
        fs::remove_file(path).unwrap();
    }
    #[test]
    fn no_source_means_no_partial_card() {
        let db = Mutex::new(fresh());
        assert!(enqueue(&db, &Cache::default(), 1, "").is_err());
        assert_eq!(crate::db::state(&db.lock().unwrap()).unwrap()["pending"], 0);
        assert!(row("../oops.wav", "", "").is_err());
    }
    #[cfg(windows)]
    #[test]
    fn restart_export_after_source_loss_and_retry() {
        let dir = std::env::temp_dir().join(format!(
            "er-cards-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&dir).unwrap();
        let original = dir.join("sample.wav");
        let mut pcm = 8000u32.to_le_bytes().to_vec();
        pcm.extend(7200i16.to_le_bytes().repeat(4000));
        pcm.extend(3600i16.to_le_bytes().repeat(4000));
        write_wav(fs::File::create_new(&original).unwrap(), &pcm).unwrap();
        let path = dir.join("state.db");
        let mut db = Connection::open(&path).unwrap();
        crate::db::migrate(&mut db).unwrap();
        crate::subtitles::save(
            &mut db,
            &original,
            1000,
            "srt",
            vec![
                (0, 500, "First".into()),
                (500, 1000, "Hello, \"you\" <script> [sound:bad]".into()),
            ],
        )
        .unwrap();
        db.execute_batch(
            "UPDATE app_state SET last_tab='shadowing',last_source_id=1,last_segment_index=1;
            INSERT INTO shadow_takes VALUES(2,zeroblob(16000))",
        )
        .unwrap();
        progress(&mut db, 2, "a", 2200).unwrap();
        let store = Mutex::new(db);
        let cache = Cache::default();
        for _ in 0..2 {
            enqueue(&store, &cache, 2, "back only").unwrap()
        }
        drop(store);
        drop(cache);
        fs::remove_file(original).unwrap();
        let mut db = Connection::open(&path).unwrap();
        crate::db::migrate(&mut db).unwrap();
        let snapshot = crate::db::state(&db).unwrap();
        assert_eq!(snapshot["todaySeconds"], 2);
        assert_eq!(snapshot["pending"], 1);
        assert_eq!(snapshot["segment"]["index"], 1);
        assert_eq!(snapshot["segment"]["note"], "back only");
        let clip = audio(&db, 1).unwrap();
        assert_eq!(clip.len(), 8004);
        assert_eq!(&clip[4..], &pcm[8004..]);
        let store = Mutex::new(db);
        enqueue(&store, &Cache::default(), 2, "=danger, \"quoted\"").unwrap();
        let mut previous = String::new();
        for _ in 0..2 {
            let folder = dir.join(export(&store, &dir).unwrap());
            let csv = fs::read_to_string(folder.join("cards.csv")).unwrap();
            if !previous.is_empty() {
                assert_eq!(csv, previous)
            }
            let line = csv.lines().last().unwrap();
            let (front, back) = line.split_once("\",\"").unwrap();
            assert!(!front.contains("Hello"));
            assert!(back.contains("Hello, &quot;you&quot; &lt;script&gt; &#91;sound:bad&#93;"));
            assert!(back.contains("=danger, &quot;quoted&quot;"));
            let name = front
                .strip_prefix("\"[sound:")
                .unwrap()
                .strip_suffix(']')
                .unwrap();
            let wav = folder.join("media").join(name);
            let bytes = fs::read(&wav).unwrap();
            assert_eq!(&bytes[44..], &clip[4..]);
            assert!(practice::native::decode(&bytes).is_ok());
            previous = csv;
            fs::remove_file(wav).unwrap();
            fs::remove_dir(folder.join("media")).unwrap();
            fs::remove_file(folder.join("cards.csv")).unwrap();
            fs::remove_dir(folder).unwrap();
        }
        let db = store.into_inner().unwrap();
        assert_eq!(crate::db::state(&db).unwrap()["pending"], 1);
        mark(&db, 1, true).unwrap();
        mark(&db, 1, true).unwrap();
        assert_eq!(crate::db::state(&db).unwrap()["pending"], 0);
        mark(&db, 1, false).unwrap();
        assert_eq!(crate::db::state(&db).unwrap()["pending"], 1);
        drop(db);
        fs::remove_file(path).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
