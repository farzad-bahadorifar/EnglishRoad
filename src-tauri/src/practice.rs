use crate::{subtitles, Store};
use std::{io::Read, path::Path, sync::Mutex};
use tauri::{ipc::Response, AppHandle, Manager};

#[cfg(windows)]
#[path = "native.rs"]
pub(crate) mod native;

pub struct Audio {
    pcm: Vec<i16>,
    rate: u32,
}
pub type Cache = Mutex<Option<(i64, Audio)>>;
type Result<T> = std::result::Result<T, &'static str>;

impl Audio {
    fn duration(&self) -> i64 {
        (self.pcm.len() as i64 * 1000) / self.rate as i64
    }
    fn clip(&self, start: i64, end: i64) -> Result<Vec<u8>> {
        if start < 0 || end <= start || end > self.duration() {
            return Err("range");
        }
        let at = |ms: i64| (ms * self.rate as i64 / 1000) as usize;
        let samples = &self.pcm[at(start)..at(end)];
        let mut bytes = Vec::with_capacity(4 + samples.len() * 2);
        bytes.extend(self.rate.to_le_bytes());
        for sample in samples {
            bytes.extend(sample.to_le_bytes())
        }
        Ok(bytes)
    }
    fn pauses(&self) -> Vec<subtitles::Cue> {
        // Count quiet 20 ms frames. Keep 120 ms of padding around speech.
        let frame = self.rate as usize / 50;
        let mut cues = Vec::new();
        let mut start = None;
        let mut last = 0;
        let mut previous_end = 0;
        for (i, samples) in self.pcm.chunks(frame).enumerate() {
            let now = (i * frame * 1000 / self.rate as usize) as i64;
            let energy = samples.iter().map(|&x| i64::from(x).pow(2)).sum::<i64>();
            if energy > samples.len() as i64 * 220 * 220 {
                start.get_or_insert((now - 120).max(previous_end));
                last = now + 20;
            }
            if let Some(from) = start {
                if now - last >= 360 || now - from >= 12000 {
                    let end = if now - last >= 360 { last + 120 } else { now };
                    previous_end = end;
                    cues.push((from, end, String::new()));
                    start = if last > now { Some(now) } else { None };
                }
            }
        }
        if let Some(from) = start {
            let end = (last + 120).min(self.duration());
            if end > from {
                cues.push((from, end, String::new()))
            }
        }
        cues
    }
}

pub(crate) fn check_local(path: &Path) -> Result<()> {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        use std::path::{Component, Prefix};
        if !path.is_absolute()
            || !matches!(path.components().next(),Some(Component::Prefix(p)) if matches!(p.kind(),Prefix::Disk(_)))
            || path.to_str().ok_or("file")?[2..].contains(':')
        {
            return Err("file");
        }
        let root = windows::core::HSTRING::from(&path.to_str().ok_or("file")?[..3]);
        // Removable, fixed, optical or RAM disk only. Reject mapped network drives.
        if !matches!(
            unsafe { windows::Win32::Storage::FileSystem::GetDriveTypeW(&root) },
            2 | 3 | 5 | 6
        ) {
            return Err("file");
        }
        for part in path.ancestors() {
            if part
                .symlink_metadata()
                .map_err(|_| "file")?
                .file_attributes()
                & 0x400
                != 0
            {
                return Err("file");
            }
        }
    }
    Ok(())
}
fn read_local(path: &Path, limit: u64) -> Result<Vec<u8>> {
    check_local(path)?;
    let file = std::fs::File::open(path).map_err(|_| "file")?;
    let meta = file.metadata().map_err(|_| "file")?;
    if !meta.is_file() || meta.len() > limit {
        return Err("size");
    }
    let mut bytes = Vec::new();
    file.take(limit + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "file")?;
    if bytes.len() as u64 > limit {
        return Err("size");
    }
    Ok(bytes)
}

fn load(path: &Path) -> Result<Audio> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .ok_or("file")?
        .to_ascii_lowercase();
    if !matches!(ext.as_str(), "wav" | "mp3") {
        return Err("file");
    }
    let bytes = read_local(path, 128 * 1024 * 1024)?;
    let valid = match ext.as_str() {
        "wav" => bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WAVE"),
        _ => bytes.starts_with(b"ID3") || matches!(bytes.as_slice(),[255,b,..] if b & 0xe0==0xe0),
    };
    if !valid {
        return Err("decode");
    }
    #[cfg(windows)]
    return native::decode(&bytes).map_err(|_| "decode");
    #[cfg(not(windows))]
    Err("platform")
}

fn import(store: &Store, cache: &Cache, path: &Path) -> Result<i64> {
    let audio = load(path)?;
    let sibling = |ext: &str| {
        String::from_utf8(read_local(&path.with_extension(ext), 4 * 1024 * 1024).ok()?).ok()
    };
    let duration = audio.duration();
    let (format, cues) = subtitles::track(
        sibling("srt").as_deref(),
        sibling("vtt").as_deref(),
        duration,
    )
    .unwrap_or_else(|| ("silence", audio.pauses()));
    if cues.is_empty() {
        return Err("quiet");
    }
    let id = subtitles::save(
        &mut *store.lock().map_err(|_| "storage")?,
        path,
        duration,
        format,
        cues,
    )
    .map_err(|e| match e {
        subtitles::IndexError::Changed => "changed",
        _ => "storage",
    })?;
    *cache.lock().map_err(|_| "storage")? = Some((id, audio));
    Ok(id)
}

#[tauri::command]
pub async fn pick_episode(app: AppHandle) -> Result<Option<i64>> {
    #[cfg(windows)]
    {
        let path =
            tauri::async_runtime::spawn_blocking(|| std::thread::spawn(native::choose).join())
                .await
                .map_err(|_| "picker")?
                .map_err(|_| "picker")?
                .map_err(|_| "picker")?;
        if let Some(path) = path {
            return tauri::async_runtime::spawn_blocking(move || {
                import(&app.state::<Store>(), &app.state::<Cache>(), &path)
            })
            .await
            .map_err(|_| "decode")?
            .map(Some);
        }
        Ok(None)
    }
    #[cfg(not(windows))]
    Err("platform")
}

pub(crate) fn sentence(store: &Store, cache: &Cache, source: i64, index: i64) -> Result<Vec<u8>> {
    let (path,start,end,duration):(String,i64,i64,i64)=store.lock().map_err(|_|"storage")?.query_row(
        "SELECT s.file_path,g.start_ms,g.end_ms,s.duration_ms FROM audio_sources s JOIN audio_segments g ON s.id=g.source_id WHERE s.id=? AND g.seq_index=?",
        [source,index],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).map_err(|_|"range")?;
    let mut slot = cache.lock().map_err(|_| "storage")?;
    if slot.as_ref().map(|(id, _)| *id) != Some(source) {
        let audio = load(Path::new(&path))?;
        if audio.duration() != duration {
            return Err("changed");
        }
        *slot = Some((source, audio));
    }
    slot.as_ref().ok_or("file")?.1.clip(start, end)
}

#[tauri::command]
pub async fn sentence_audio(app: AppHandle, source: i64, index: i64) -> Result<Response> {
    tauri::async_runtime::spawn_blocking(move || {
        sentence(&app.state::<Store>(), &app.state::<Cache>(), source, index).map(Response::new)
    })
    .await
    .map_err(|_| "decode")?
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use std::fs;
    fn wav() -> Vec<u8> {
        let mut bytes = b"RIFF".to_vec();
        bytes.extend(32036u32.to_le_bytes());
        bytes.extend(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
        bytes.extend(8000u32.to_le_bytes());
        bytes.extend(16000u32.to_le_bytes());
        bytes.extend(b"\x02\0\x10\0data");
        bytes.extend(32000u32.to_le_bytes());
        for i in 0..16000 {
            let v: i16 = if (4000..12000).contains(&i) {
                0
            } else if i % 2 == 0 {
                1000
            } else {
                -1000
            };
            bytes.extend(v.to_le_bytes());
        }
        bytes
    }
    #[test]
    fn native_wav_and_silence() {
        let a = native::decode(&wav()).unwrap();
        assert_eq!(a.duration(), 2000);
        let cues = a.pauses();
        assert_eq!(cues.len(), 2);
        assert!(cues[0].1 < cues[1].0);
        assert_eq!(a.clip(0, 500).unwrap().len(), 8004);
        assert!(a.clip(0, 2001).is_err());
    }
    #[test]
    fn native_mp3() {
        // MPEG-1 Layer III silent frames, 128 kbps, 44.1 kHz.
        let mut frame = vec![0; 417];
        frame[..4].copy_from_slice(&[0xff, 0xfb, 0x90, 0]);
        let a = native::decode(&frame.repeat(50)).unwrap();
        assert_eq!(a.rate, 44100);
        assert!(a.duration() > 1000);
    }
    #[test]
    fn import_resume_and_missing_original() {
        let root = std::env::temp_dir().join(format!("er-test-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let path = root.join("sample.wav");
        fs::write(&path, wav()).unwrap();
        fs::write(
            path.with_extension("srt"),
            "1\n00:00:00,000 --> 00:00:00,500\nHi\n\n2\n00:00:01,500 --> 00:00:02,000\nAgain",
        )
        .unwrap();
        let mut db = rusqlite::Connection::open_in_memory().unwrap();
        crate::db::migrate(&mut db).unwrap();
        let store = Mutex::new(db);
        let cache = Cache::default();
        let id = import(&store, &cache, &path).unwrap();
        let set = |n: i64| {
            crate::db::update(&store.lock().unwrap(),serde_json::from_value(serde_json::json!({"lastSourceId":id,"lastSegmentIndex":n,"lastTab":"shadowing"})).unwrap())
        };
        set(1).unwrap();
        assert!(set(2).is_err());
        assert_eq!(
            sentence(&store, &Cache::default(), id, 1).unwrap().len(),
            8004
        );
        fs::remove_file(&path).unwrap();
        assert_eq!(sentence(&store, &Cache::default(), id, 1), Err("file"));
        assert_eq!(
            crate::db::state(&store.lock().unwrap()).unwrap()["segment"]["text"],
            "Again"
        );
        fs::remove_file(path.with_extension("srt")).unwrap();
        fs::remove_dir(root).unwrap();
    }
}
