use crate::Store;
use rusqlite::{params, Connection};
use std::sync::{mpsc, Mutex};
use tauri::{
    ipc::{Channel, Response},
    AppHandle, Manager, State,
};

type Result<T> = std::result::Result<T, &'static str>;
const RATE: u32 = 16_000;
const LIMIT: usize = RATE as usize * 2 * 30;

#[derive(Default)]
pub struct Recorder(Mutex<Option<(i64, mpsc::Sender<bool>)>>);

fn save(db: &Connection, id: i64, pcm: &[u8]) -> Result<u32> {
    if pcm.len() < 8000 {
        return Err("short");
    }
    if pcm.len() > LIMIT || pcm.len() % 2 != 0 {
        return Err("capture");
    }
    // Reject near-silence without treating a single click as speech.
    if pcm
        .chunks_exact(2)
        .filter(|v| i16::from_le_bytes([v[0], v[1]]).unsigned_abs() > 96)
        .take(160)
        .count()
        < 160
    {
        return Err("silent");
    }
    db.execute(
        "INSERT INTO shadow_takes(segment_id,pcm) VALUES(?1,?2)
        ON CONFLICT(segment_id) DO UPDATE SET pcm=excluded.pcm",
        params![id, pcm],
    )
    .map_err(|_| "storage")?;
    Ok(pcm.len() as u32 / 32)
}

fn read(db: &Connection, id: i64) -> Result<Vec<u8>> {
    let pcm: Vec<u8> = db
        .query_row(
            "SELECT pcm FROM shadow_takes WHERE segment_id=?",
            [id],
            |r| r.get(0),
        )
        .map_err(|_| "missing")?;
    let mut bytes = RATE.to_le_bytes().to_vec();
    bytes.extend(pcm);
    Ok(bytes)
}

#[tauri::command]
pub fn my_audio(store: State<'_, Store>, id: i64) -> Result<Response> {
    read(&*store.lock().map_err(|_| "storage")?, id).map(Response::new)
}

#[tauri::command]
pub fn delete_take(store: State<'_, Store>, id: i64) -> Result<()> {
    store
        .lock()
        .map_err(|_| "storage")?
        .execute("DELETE FROM shadow_takes WHERE segment_id=?", [id])
        .map_err(|_| "storage")?;
    Ok(())
}

impl Recorder {
    fn run(
        &self,
        store: &Store,
        id: i64,
        capture: impl FnOnce(mpsc::Receiver<bool>) -> Result<Option<Vec<u8>>>,
    ) -> Result<u32> {
        let (tx, rx) = mpsc::channel();
        {
            let mut active = self.0.lock().map_err(|_| "capture")?;
            if active.is_some() {
                return Err("active");
            }
            let db = store.lock().map_err(|_| "storage")?;
            db.query_row(
                "SELECT 1 FROM audio_segments g JOIN app_state a
              ON a.last_source_id=g.source_id AND a.last_segment_index=g.seq_index
              WHERE g.id=? AND a.last_tab='shadowing'",
                [id],
                |_| Ok(()),
            )
            .map_err(|_| "selection")?;
            *active = Some((id, tx));
        }
        let result = capture(rx).and_then(|take| match take {
            None => Ok(0),
            Some(pcm) => save(&*store.lock().map_err(|_| "storage")?, id, &pcm),
        });
        *self.0.lock().map_err(|_| "capture")? = None;
        result
    }
    pub fn cancel_active(&self) {
        if let Ok(active) = self.0.lock() {
            if let Some((_, tx)) = &*active {
                let _ = tx.send(true);
            }
        }
    }

    fn finish(&self, id: i64, discard: bool) -> Result<()> {
        if let Some((current, tx)) = &*self.0.lock().map_err(|_| "capture")? {
            if *current == id {
                let _ = tx.send(discard);
            }
        }
        Ok(())
    }
}

#[tauri::command]
pub fn end_take(recorder: State<'_, Recorder>, id: i64, discard: bool) -> Result<()> {
    recorder.finish(id, discard)
}

#[tauri::command]
pub async fn record_take(app: AppHandle, id: i64, ready: Channel<bool>) -> Result<u32> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<Recorder>()
            .run(&app.state::<Store>(), id, |rx| capture(rx, ready))
    })
    .await
    .map_err(|_| "capture")?
}

#[cfg(not(windows))]
fn capture(_: mpsc::Receiver<bool>, _: Channel<bool>) -> Result<Option<Vec<u8>>> {
    Err("platform")
}

#[cfg(windows)]
fn capture(rx: mpsc::Receiver<bool>, ready: Channel<bool>) -> Result<Option<Vec<u8>>> {
    use windows::Win32::{Media::Audio::*, System::Com::*};
    struct Apartment;
    impl Drop for Apartment {
        fn drop(&mut self) {
            unsafe { CoUninitialize() }
        }
    }
    // Shared capture, not loopback. Keep COM, client and packet lifetime on one thread.
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED)
            .ok()
            .map_err(|_| "capture")?;
        let _com = Apartment;
        let devices: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).map_err(|_| "mic")?;
        let device = devices
            .GetDefaultAudioEndpoint(eCapture, eConsole)
            .map_err(|_| "mic")?;
        let client: IAudioClient = device.Activate(CLSCTX_ALL, None).map_err(|_| "mic")?;
        let format = WAVEFORMATEX {
            wFormatTag: WAVE_FORMAT_PCM as u16,
            nChannels: 1,
            nSamplesPerSec: RATE,
            nAvgBytesPerSec: RATE * 2,
            nBlockAlign: 2,
            wBitsPerSample: 16,
            cbSize: 0,
        };
        client
            .Initialize(
                AUDCLNT_SHAREMODE_SHARED,
                AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM,
                1_000_000,
                0,
                &format,
                None,
            )
            .map_err(|_| "mic")?;
        let input: IAudioCaptureClient = client.GetService().map_err(|_| "mic")?;
        client.Start().map_err(|_| "mic")?;
        let result = collect(
            rx,
            || ready.send(true).map_err(|_| "capture"),
            |pcm| {
                while pcm.len() < LIMIT && input.GetNextPacketSize().map_err(|_| "capture")? > 0 {
                    let mut ptr = std::ptr::null_mut();
                    let mut frames = 0;
                    let mut flags = 0;
                    input
                        .GetBuffer(&mut ptr, &mut frames, &mut flags, None, None)
                        .map_err(|_| "capture")?;
                    if frames == 0 {
                        break;
                    }
                    let count = (frames as usize * 2).min(LIMIT - pcm.len());
                    if flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 {
                        pcm.resize(pcm.len() + count, 0);
                    } else if !ptr.is_null() {
                        // Copy only the negotiated 2 bytes/frame before releasing the packet.
                        pcm.extend_from_slice(std::slice::from_raw_parts(ptr, count));
                    } else {
                        let _ = input.ReleaseBuffer(frames);
                        return Err("capture");
                    }
                    input.ReleaseBuffer(frames).map_err(|_| "capture")?;
                }
                Ok(())
            },
        );
        let _ = client.Stop();
        result
    }
}

fn collect(
    rx: mpsc::Receiver<bool>,
    ready: impl FnOnce() -> Result<()>,
    mut drain: impl FnMut(&mut Vec<u8>) -> Result<()>,
) -> Result<Option<Vec<u8>>> {
    use std::time::{Duration, Instant};
    let start = Instant::now();
    let mut pcm = Vec::new();
    ready()?;
    loop {
        let signal = rx.recv_timeout(Duration::from_millis(10));
        if matches!(signal, Ok(true) | Err(mpsc::RecvTimeoutError::Disconnected)) {
            return Ok(None);
        }
        drain(&mut pcm)?;
        if signal == Ok(false) || pcm.len() >= LIMIT || start.elapsed() >= Duration::from_secs(30) {
            return Ok(Some(pcm));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn setup() -> Store {
        let mut db = Connection::open_in_memory().unwrap();
        crate::db::migrate(&mut db).unwrap();
        db.execute_batch("INSERT INTO audio_sources(folder_path,file_path,title,indexed_at) VALUES('sample','a','Demo','now');
        INSERT INTO audio_segments(source_id,seq_index,start_ms,end_ms,created_at) VALUES(1,0,0,700,'now'),(1,1,700,1400,'now');
        UPDATE app_state SET last_tab='shadowing',last_source_id=1,last_segment_index=0").unwrap();
        Mutex::new(db)
    }
    #[test]
    fn simulated_packets_stop_replay_and_replace() {
        let store = setup();
        let recorder = Recorder::default();
        for level in [900i16, 1800] {
            let frame = level.to_le_bytes().repeat(4000);
            let mut packets = 0;
            let ms = recorder
                .run(&store, 1, |rx| {
                    collect(
                        rx,
                        || Ok(()),
                        |pcm| {
                            pcm.extend(&frame);
                            packets += 1;
                            if packets == 1 {
                                recorder.finish(1, false)?
                            }
                            Ok(())
                        },
                    )
                })
                .unwrap();
            assert_eq!(ms, 500);
            let mut db = store.lock().unwrap();
            crate::db::migrate(&mut db).unwrap();
            let audio = read(&db, 1).unwrap();
            assert_eq!(&audio[..4], &RATE.to_le_bytes());
            assert_eq!(&audio[4..], frame.repeat(2));
            assert_eq!(crate::db::state(&db).unwrap()["segment"]["takeMs"], 500);
            assert_eq!(read(&db, 2), Err("missing"));
        }
    }
    #[test]
    fn cancellation_device_loss_and_silence_keep_previous() {
        let store = setup();
        let r = Recorder::default();
        let old = vec![42; 16000];
        r.run(&store, 1, |_| Ok(Some(old.clone()))).unwrap();
        assert_eq!(r.run(&store, 2, |_| panic!()), Err("selection"));
        assert_eq!(
            r.run(&store, 1, |rx| {
                assert_eq!(r.run(&store, 1, |_| panic!()), Err("active"));
                r.finish(1, true)?;
                collect(rx, || Ok(()), |_| panic!())
            }),
            Ok(0)
        );
        assert_eq!(
            r.run(&store, 1, |rx| collect(rx, || Ok(()), |_| Err("capture"))),
            Err("capture")
        );
        assert_eq!(
            r.run(&store, 1, |_| Ok(Some(vec![0; 10000]))),
            Err("silent")
        );
        assert_eq!(r.run(&store, 1, |_| Ok(Some(vec![1; 10]))), Err("short"));
        assert_eq!(&read(&store.lock().unwrap(), 1).unwrap()[4..], old);
    }
    #[test]
    fn focus_loss_and_failed_write_retain_previous_take() {
        let store = setup();
        let recorder = Recorder::default();
        let original = vec![42; 16000];
        recorder
            .run(&store, 1, |_| Ok(Some(original.clone())))
            .unwrap();
        assert_eq!(
            recorder.run(&store, 1, |rx| {
                recorder.cancel_active();
                collect(rx, || Ok(()), |_| panic!())
            }),
            Ok(0)
        );
        store.lock().unwrap().execute_batch("CREATE TRIGGER fail_update BEFORE UPDATE ON shadow_takes BEGIN SELECT RAISE(ABORT,'test'); END;").unwrap();
        assert_eq!(
            recorder.run(&store, 1, |_| Ok(Some(vec![50; 16000]))),
            Err("storage")
        );
        assert_eq!(&read(&store.lock().unwrap(), 1).unwrap()[4..], original);
    }
    #[test]
    fn maximum_stops_without_a_ui_timer() {
        let store = setup();
        let r = Recorder::default();
        assert_eq!(
            r.run(&store, 1, |rx| collect(
                rx,
                || Ok(()),
                |pcm| {
                    pcm.resize(LIMIT, 13);
                    Ok(())
                }
            )),
            Ok(30000)
        );
        let db = store.lock().unwrap();
        db.execute("DELETE FROM audio_segments WHERE id=1", [])
            .unwrap();
        assert_eq!(read(&db, 1), Err("missing"));
    }
}
