use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};

#[derive(Debug, PartialEq)]
pub enum IndexError {
    Invalid,
    Changed,
    Storage,
}
impl From<rusqlite::Error> for IndexError {
    fn from(_: rusqlite::Error) -> Self {
        Self::Storage
    }
}

fn digits(s: &str, width: usize) -> Option<i64> {
    (s.len() == width && s.bytes().all(|b| b.is_ascii_digit())).then(|| s.parse().ok())?
}

fn timestamp(s: &str, vtt: bool) -> Option<i64> {
    let (clock, frac) = s.split_once(if vtt { '.' } else { ',' })?;
    let (prefix, seconds) = clock.rsplit_once(':')?;
    let (hours, minutes) = match prefix.split_once(':') {
        Some((h, m)) => (digits(h, 2)?, m),
        None if vtt => (0, prefix),
        _ => return None,
    };
    let m = digits(minutes, 2)?;
    let s = digits(seconds, 2)?;
    if m >= 60 || s >= 60 {
        return None;
    }
    Some(((hours * 60 + m) * 60 + s) * 1000 + digits(frac, 3)?)
}

pub type Cue = (i64, i64, String);

fn parse(input: &str, vtt: bool, duration: i64) -> Option<Vec<Cue>> {
    if input.len() > 4 * 1024 * 1024 || input.contains('\0') {
        return None;
    }
    let text = input
        .trim_start_matches('\u{feff}')
        .replace("\r\n", "\n")
        .replace('\r', "\n");
    let mut lines = text.lines().map(str::trim).peekable();
    if vtt {
        let header = lines.next()?;
        if header.split_whitespace().next() != Some("WEBVTT") || header.contains("-->") {
            return None;
        }
        for line in lines.by_ref() {
            if line.is_empty() {
                break;
            }
            if line.contains("-->") {
                return None;
            }
        }
    }
    let mut cues = Vec::new();
    let mut previous = 0;
    while let Some(first) = lines.next() {
        if first.is_empty() {
            continue;
        }
        if vtt
            && matches!(
                first.split_whitespace().next(),
                Some("NOTE" | "STYLE" | "REGION")
            )
        {
            lines
                .by_ref()
                .take_while(|line| !line.is_empty())
                .for_each(drop);
            continue;
        }
        let timing = if first.contains("-->") {
            first
        } else {
            if !vtt && !first.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            lines.next()?
        };
        let (left, right) = timing.split_once("-->")?;
        let start = timestamp(left.trim(), vtt)?;
        let end = timestamp(
            if vtt {
                right.split_whitespace().next()?
            } else {
                right.trim()
            },
            vtt,
        )?;
        if start < previous || start >= end || end > duration {
            return None;
        }
        let mut body = String::new();
        for line in lines.by_ref() {
            if line.is_empty() {
                break;
            }
            if line.contains("-->") {
                return None;
            }
            if !body.is_empty() {
                body.push(' ')
            }
            body.push_str(line);
        }
        if body.is_empty() {
            return None;
        }
        cues.push((start, end, body));
        previous = end;
    }
    (!cues.is_empty()).then_some(cues)
}

/// Internal only. The caller must resolve the approved audio path and read
/// bounded sibling files. Never expose a raw path argument to the webview.
#[cfg(test)]
pub fn index(
    db: &mut Connection,
    audio: &std::path::Path,
    duration: i64,
    srt: Option<&str>,
    vtt: Option<&str>,
) -> Result<i64, IndexError> {
    let (format, cues) = track(srt, vtt, duration).ok_or(IndexError::Invalid)?;
    save(db, audio, duration, format, cues)
}

pub fn track(
    srt: Option<&str>,
    vtt: Option<&str>,
    duration: i64,
) -> Option<(&'static str, Vec<Cue>)> {
    srt.and_then(|s| parse(s, false, duration))
        .map(|c| ("srt", c))
        .or_else(|| {
            vtt.and_then(|s| parse(s, true, duration))
                .map(|c| ("vtt", c))
        })
}

pub fn save(
    db: &mut Connection,
    audio: &std::path::Path,
    duration: i64,
    format: &str,
    cues: Vec<Cue>,
) -> Result<i64, IndexError> {
    let path = audio.to_str().ok_or(IndexError::Invalid)?;
    let folder = audio
        .parent()
        .and_then(|p| p.to_str())
        .ok_or(IndexError::Invalid)?;
    let title = audio
        .file_stem()
        .and_then(|p| p.to_str())
        .ok_or(IndexError::Invalid)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let existing = tx
        .query_row(
            "SELECT id,duration_ms FROM audio_sources WHERE file_path=?",
            [path],
            |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)),
        )
        .optional()?;
    if let Some((id, old_duration)) = existing {
        let mut stmt=tx.prepare("SELECT seq_index,start_ms,end_ms,transcript FROM audio_segments WHERE source_id=? ORDER BY seq_index")?;
        let mut rows = stmt.query([id])?;
        for (i, (start, end, body)) in cues.iter().enumerate() {
            let row = rows.next()?.ok_or(IndexError::Changed)?;
            if row.get::<_, i64>(0)? != i as i64
                || row.get::<_, i64>(1)? != *start
                || row.get::<_, i64>(2)? != *end
                || row.get::<_, Option<String>>(3)?.as_ref()
                    != (format != "silence").then_some(body)
            {
                return Err(IndexError::Changed);
            }
        }
        if old_duration != duration || rows.next()?.is_some() {
            return Err(IndexError::Changed);
        }
        return Ok(id);
    }
    tx.execute("INSERT INTO audio_sources(folder_path,file_path,title,duration_ms,transcript_source,indexed_at) VALUES(?,?,?,?,?,CURRENT_TIMESTAMP)",params![folder,path,title,duration,format])?;
    let id = tx.last_insert_rowid();
    {
        let mut stmt=tx.prepare("INSERT INTO audio_segments(source_id,seq_index,start_ms,end_ms,transcript,created_at) VALUES(?,?,?,?,?,CURRENT_TIMESTAMP)")?;
        for (i, (start, end, body)) in cues.iter().enumerate() {
            stmt.execute(params![
                id,
                i as i64,
                start,
                end,
                (format != "silence").then_some(body)
            ])?;
        }
    }
    tx.commit()?;
    Ok(id)
}

#[cfg(test)]
mod tests {
    use super::*;
    const SRT:&str="\u{feff}1\r\n00:00:00,000 --> 00:00:01,000\r\nHello\r\nthere\r\n\r\n2\r\n00:00:01,000 --> 00:00:02,100\r\nAgain";
    const VTT: &str = "WEBVTT\n\nNOTE example\n\ncue-a\n00:00.050 --> 00:00:01.000 align:start\nHi";
    fn fresh() -> Connection {
        let mut db = Connection::open_in_memory().unwrap();
        crate::db::migrate(&mut db).unwrap();
        db
    }
    #[test]
    fn rejects_bad_ranges_and_incomplete_blocks() {
        assert_eq!(
            parse(SRT, false, 2100).unwrap()[0],
            (0, 1000, "Hello there".into())
        );
        assert!(parse(SRT, false, 2099).is_none());
        for bad in ["00:00:00,900", "00:00:02,100", "00:60:00,000", "bad"] {
            assert!(parse(
                &SRT.replace("00:00:01,000 -->", &format!("{bad} -->")),
                false,
                2100
            )
            .is_none());
        }
        assert!(parse(&format!("{SRT}\n\n3"), false, 2100).is_none());
    }
    #[test]
    fn fallback_to_vtt() {
        let mut db = fresh();
        index(
            &mut db,
            "demo.wav".as_ref(),
            2100,
            Some("broken"),
            Some(VTT),
        )
        .unwrap();
        assert_eq!(crate::db::state(&db).unwrap()["segment"]["text"], "Hi");
        assert_eq!(parse(VTT, true, 2100).unwrap()[0].0, 50);
    }
    #[test]
    fn retry_and_changed_input_preserve_resume() {
        let mut db = fresh();
        let path = "demo.mp3".as_ref();
        let id = index(&mut db, path, 2100, Some(SRT), Some(VTT)).unwrap();
        db.execute(
            "UPDATE app_state SET last_source_id=?,last_segment_index=1,last_tab='shadowing'",
            [id],
        )
        .unwrap();
        let before = crate::db::state(&db).unwrap();
        assert_eq!(before["segment"]["text"], "Again");
        assert_eq!(index(&mut db, path, 2100, Some(SRT), None), Ok(id));
        assert_eq!(
            index(&mut db, path, 2100, None, Some(VTT)),
            Err(IndexError::Changed)
        );
        assert_eq!(
            index(&mut db, path, 2100, None, None),
            Err(IndexError::Invalid)
        );
        assert_eq!(before, crate::db::state(&db).unwrap());
        assert_eq!(
            db.query_row("SELECT count(*) FROM audio_segments", [], |r| r
                .get::<_, i64>(0))
                .unwrap(),
            2
        );
    }
    #[test]
    fn partial_index_rolls_back() {
        let mut db = fresh();
        db.execute_batch("CREATE TRIGGER fail BEFORE INSERT ON audio_segments WHEN NEW.seq_index=1 BEGIN SELECT RAISE(ABORT,'test'); END;").unwrap();
        assert_eq!(
            index(&mut db, "demo.wav".as_ref(), 2100, Some(SRT), None),
            Err(IndexError::Storage)
        );
        assert_eq!(crate::db::state(&db).unwrap()["hasSources"], false);
    }
}
