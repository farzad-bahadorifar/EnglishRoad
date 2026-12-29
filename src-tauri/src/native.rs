use super::Audio;
use std::path::PathBuf;
use windows::{
    core::{w, Result, HRESULT},
    Win32::{Media::MediaFoundation::*, System::Com::*, UI::Shell::*},
};

// COM initialization and cleanup always occur on the same dedicated thread.
struct Apartment;
impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe { CoUninitialize() }
    }
}

pub fn choose() -> Result<Option<PathBuf>> {
    pick(false)
}
pub fn export_folder() -> Result<Option<PathBuf>> {
    pick(true)
}
fn pick(folder: bool) -> Result<Option<PathBuf>> {
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let _com = Apartment;
        let dialog: IFileOpenDialog =
            CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
        dialog.SetOptions(
            dialog.GetOptions()?
                | FOS_FORCEFILESYSTEM
                | FOS_FILEMUSTEXIST
                | FOS_DONTADDTORECENT
                | FOS_NOCHANGEDIR,
        )?;
        if folder {
            dialog.SetOptions(dialog.GetOptions()? | FOS_PICKFOLDERS)?;
            dialog.SetTitle(w!("Choose a folder for the Anki export"))?;
        } else {
            dialog.SetFileTypes(&[Common::COMDLG_FILTERSPEC {
                pszName: w!("Audio episodes (MP3, WAV)"),
                pszSpec: w!("*.mp3;*.wav"),
            }])?;
        }
        match dialog.Show(None) {
            Err(e) if e.code() == HRESULT::from_win32(1223) => return Ok(None),
            other => other?,
        }
        let name = dialog.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?;
        let path = name.to_string();
        CoTaskMemFree(Some(name.0.cast()));
        Ok(Some(path?.into()))
    }
}

struct Media;
impl Drop for Media {
    fn drop(&mut self) {
        unsafe {
            let _ = MFShutdown();
        }
    }
}

pub fn decode(bytes: &[u8]) -> Result<Audio> {
    // Feed the decoder bytes, never a URL or playlist path.
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
        let _com = Apartment;
        MFStartup(MF_VERSION, MFSTARTUP_LITE)?;
        let _media = Media;
        let stream = SHCreateMemStream(Some(bytes)).ok_or_else(windows::core::Error::empty)?;
        let input = MFCreateMFByteStreamOnStream(&stream)?;
        let reader = MFCreateSourceReaderFromByteStream(&input, None)?;
        let track = MF_SOURCE_READER_FIRST_AUDIO_STREAM.0 as u32;
        let format = MFCreateMediaType()?;
        format.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)?;
        format.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_PCM)?;
        format.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16)?;
        reader.SetCurrentMediaType(track, None, &format)?;
        let actual = reader.GetCurrentMediaType(track)?;
        let rate = actual.GetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND)?;
        let channels = actual.GetUINT32(&MF_MT_AUDIO_NUM_CHANNELS)?;
        if !(8000..=48000).contains(&rate)
            || !matches!(channels, 1 | 2)
            || actual.GetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE)? != 16
        {
            return Err(windows::core::Error::empty());
        }
        let mut pcm = Vec::new();
        for _ in 0..500_000 {
            let mut sample = None;
            let mut flags = 0;
            reader.ReadSample(track, 0, None, Some(&mut flags), None, Some(&mut sample))?;
            if flags
                & (MF_SOURCE_READERF_ERROR.0 | MF_SOURCE_READERF_CURRENTMEDIATYPECHANGED.0) as u32
                != 0
            {
                break;
            }
            if let Some(sample) = sample {
                let buffer = sample.ConvertToContiguousBuffer()?;
                let mut ptr = std::ptr::null_mut();
                let mut len = 0;
                buffer.Lock(&mut ptr, None, Some(&mut len))?;
                let frames = len / (channels * 2);
                if ptr.is_null()
                    || len % (channels * 2) != 0
                    || pcm.len() + frames as usize > rate as usize * 1800
                {
                    buffer.Unlock()?;
                    break;
                }
                // The slice borrows the locked MF buffer only until Unlock.
                let data = std::slice::from_raw_parts(ptr, len as usize);
                pcm.extend(data.chunks_exact(channels as usize * 2).map(|f| {
                    let left = i16::from_le_bytes([f[0], f[1]]);
                    if channels == 1 {
                        left
                    } else {
                        ((left as i32 + i16::from_le_bytes([f[2], f[3]]) as i32) / 2) as i16
                    }
                }));
                buffer.Unlock()?;
            }
            if flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 && !pcm.is_empty() {
                return Ok(Audio { pcm, rate });
            }
        }
        Err(windows::core::Error::empty())
    }
}
