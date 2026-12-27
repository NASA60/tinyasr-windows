//! Windows' own decoders (Media Foundation), for what the built-in ones don't read: WMA, WMV, AVI, AC-3, ...

use std::os::windows::ffi::OsStrExt;
use std::path::Path;

use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::core::{HRESULT, PCSTR, PCWSTR, s, w};

use crate::decode::{Source, Tail};

const AUDIO: u32 = MF_SOURCE_READER_FIRST_AUDIO_STREAM.0 as u32;

pub struct Reader {
    r: IMFSourceReader,
    channels: usize,
    rate: u32,
    duration: Option<f64>,
    tail: Tail,
    ended: bool,
}

impl Reader {
    pub fn open(path: &Path) -> Result<Reader, String> {
        let full = std::path::absolute(path).map_err(|e| e.to_string())?;
        let wide: Vec<u16> = full.as_os_str().encode_wide().chain([0]).collect();
        // SAFETY: plain COM calls; `wide` ends with 0 and outlives the call that reads it.
        unsafe { open(PCWSTR(wide.as_ptr())) }.map_err(|e| e.message())
    }
}

/// A function of a Windows library that the "N" editions don't have: looked up when needed, so that the app starts there.
unsafe fn find(dll: PCWSTR, name: PCSTR) -> windows::core::Result<unsafe extern "system" fn() -> isize> {
    unsafe { GetProcAddress(LoadLibraryW(dll)?, name).ok_or_else(windows::core::Error::from_thread) }
}

type Startup = unsafe extern "system" fn(u32, u32) -> HRESULT;
type NewType = unsafe extern "system" fn(*mut Option<IMFMediaType>) -> HRESULT;
type NewReader = unsafe extern "system" fn(PCWSTR, *mut std::ffi::c_void, *mut Option<IMFSourceReader>) -> HRESULT;

unsafe fn open(url: PCWSTR) -> windows::core::Result<Reader> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED); // an error here: the thread has COM already
        // SAFETY: the signatures of mfapi.h and mfreadwrite.h
        let startup: Startup = std::mem::transmute(find(w!("mfplat.dll"), s!("MFStartup"))?);
        let new_type: NewType = std::mem::transmute(find(w!("mfplat.dll"), s!("MFCreateMediaType"))?);
        let new_reader: NewReader = std::mem::transmute(find(w!("mfreadwrite.dll"), s!("MFCreateSourceReaderFromURL"))?);
        startup(MF_VERSION, MFSTARTUP_NOSOCKET).ok()?;
        let mut r = None;
        new_reader(url, std::ptr::null_mut(), &mut r).ok()?;
        let r = r.ok_or_else(windows::core::Error::empty)?;
        r.SetStreamSelection(MF_SOURCE_READER_ALL_STREAMS.0 as u32, false)?;
        r.SetStreamSelection(AUDIO, true)?;
        let mut t = None;
        new_type(&mut t).ok()?;
        let t = t.ok_or_else(windows::core::Error::empty)?;
        t.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)?;
        t.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_Float)?;
        r.SetCurrentMediaType(AUDIO, None, &t)?;
        let mut m = Reader { r, channels: 1, rate: 0, duration: None, tail: Tail::new(), ended: false };
        m.read_type()?;
        let d = m.r.GetPresentationAttribute(MF_SOURCE_READER_MEDIASOURCE.0 as u32, &MF_PD_DURATION);
        m.duration = d.ok().and_then(|v| u64::try_from(&v).ok()).map(|v| v as f64 / 1e7).filter(|d| *d > 0.0);
        Ok(m)
    }
}

impl Reader {
    unsafe fn read_type(&mut self) -> windows::core::Result<()> {
        unsafe {
            let t = self.r.GetCurrentMediaType(AUDIO)?;
            self.channels = t.GetUINT32(&MF_MT_AUDIO_NUM_CHANNELS)?.max(1) as usize;
            self.rate = t.GetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND)?;
        }
        Ok(())
    }

    unsafe fn read(&mut self, out: &mut Vec<f32>) -> windows::core::Result<()> {
        unsafe {
            let (mut flags, mut sample) = (0u32, None);
            self.r.ReadSample(AUDIO, 0, None, Some(&mut flags), None, Some(&mut sample))?;
            if flags & MF_SOURCE_READERF_CURRENTMEDIATYPECHANGED.0 as u32 != 0 {
                self.read_type()?;
            }
            if let Some(s) = sample {
                let b = s.ConvertToContiguousBuffer()?;
                let (mut p, mut n) = (std::ptr::null_mut(), 0u32);
                b.Lock(&mut p, None, Some(&mut n))?;
                let bytes = if p.is_null() { &[][..] } else { std::slice::from_raw_parts(p, n as usize) };
                let x: Vec<f32> = bytes.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect();
                b.Unlock()?;
                self.tail.feed(&x, self.channels, self.rate, out);
            }
            if flags & (MF_SOURCE_READERF_ENDOFSTREAM.0 | MF_SOURCE_READERF_ERROR.0) as u32 != 0 {
                self.ended = true;
            }
        }
        Ok(())
    }
}

impl Source for Reader {
    fn next(&mut self) -> Result<Option<Vec<f32>>, String> {
        let mut out = Vec::new();
        while !self.ended && out.len() < 8000 {
            // SAFETY: the reader is used from one thread at a time.
            if let Err(e) = unsafe { self.read(&mut out) } {
                if out.is_empty() {
                    return Err(e.message());
                }
                self.ended = true;
            }
        }
        if self.ended {
            self.tail.finish(&mut out);
        }
        Ok((!out.is_empty()).then_some(out))
    }
    fn duration(&self) -> Option<f64> {
        self.duration
    }
    fn describe(&self) -> &str {
        "Windows codec"
    }
}
