//! Any audio or video file in, 16 kHz mono out, a piece at a time. Symphonia (pure Rust) reads the common formats and
//! libopus the Opus tracks inside them; on Windows, Media Foundation takes over what they can't read (WMA, WMV, AVI,
//! AC-3, ...); an ffmpeg.exe next to the app or on PATH, if there is one, is the last resort.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

use symphonia::core::codecs::audio::well_known::CODEC_ID_OPUS;
use symphonia::core::codecs::audio::{AudioDecoder, AudioDecoderOptions};
use symphonia::core::errors::Error as SymError;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, FormatReader, TrackType};
use symphonia::core::io::{MediaSource, MediaSourceStream};
use symphonia::core::meta::MetadataOptions;

use crate::resample::{OUT_RATE, Resampler, downmix};

/// What the "open" dialogs offer.
pub const EXTENSIONS: &[&str] = &[
    "mp3", "wav", "m4a", "aac", "flac", "ogg", "oga", "opus", "wma", "aiff", "aif", "caf", "amr", "ac3", "mp2", "mka", "m4b", "3gp", "mp4", "mkv", "webm", "mov", "avi", "wmv", "m4v", "mpg", "mpeg",
    "ts", "flv",
];

/// `*` and `?` in a file name, which Windows leaves to the programs.
fn fits(pattern: &[char], name: &[char]) -> bool {
    match (pattern.first(), name.first()) {
        (None, None) => true,
        (Some('*'), _) => fits(&pattern[1..], name) || (!name.is_empty() && fits(pattern, &name[1..])),
        (Some('?'), Some(_)) => fits(&pattern[1..], &name[1..]),
        (Some(a), Some(b)) => a == b && fits(&pattern[1..], &name[1..]),
        _ => false,
    }
}

/// The files meant: folders stand for the audio and video in them, "*.wav" for what fits.
pub fn expand(paths: Vec<PathBuf>) -> Vec<PathBuf> {
    let lower = |p: &Path| p.file_name().map_or(Vec::new(), |n| n.to_string_lossy().to_lowercase().chars().collect::<Vec<char>>());
    let mut files = Vec::new();
    for p in paths {
        let pattern = lower(&p);
        let (dir, wild) = match p.is_dir() {
            true => (p.clone(), false),
            false if !p.exists() && pattern.iter().any(|c| matches!(c, '*' | '?')) => (p.parent().map(Path::to_path_buf).unwrap_or_default(), true),
            false => {
                files.push(p);
                continue;
            }
        };
        let list = std::fs::read_dir(if dir.as_os_str().is_empty() { Path::new(".") } else { &dir });
        let mut inside: Vec<PathBuf> = list.into_iter().flatten().flatten().map(|e| dir.join(e.file_name())).filter(|f| f.is_file()).collect();
        inside.retain(|f| match wild {
            true => fits(&pattern, &lower(f)),
            false => f.extension().and_then(|e| e.to_str()).is_some_and(|e| EXTENSIONS.contains(&e.to_ascii_lowercase().as_str())),
        });
        inside.sort();
        files.extend(inside);
    }
    files
}

pub trait Source {
    /// The next samples (16 kHz mono); None at the end.
    fn next(&mut self) -> Result<Option<Vec<f32>>, String>;
    /// Length in seconds, if the file tells.
    fn duration(&self) -> Option<f64>;
    /// How much of the file has been read, 0..1.
    fn read_fraction(&self) -> f32 {
        0.0
    }
    fn describe(&self) -> &str;
}

/// Hands out the first piece again: `open` reads it to be sure the file can be decoded.
struct Primed {
    inner: Box<dyn Source>,
    first: Option<Vec<f32>>,
}

impl Source for Primed {
    fn next(&mut self) -> Result<Option<Vec<f32>>, String> {
        match self.first.take() {
            Some(x) => Ok(Some(x)),
            None => self.inner.next(),
        }
    }
    fn duration(&self) -> Option<f64> {
        self.inner.duration()
    }
    fn read_fraction(&self) -> f32 {
        self.inner.read_fraction()
    }
    fn describe(&self) -> &str {
        self.inner.describe()
    }
}

fn prime(mut inner: Box<dyn Source>) -> Result<Box<dyn Source>, String> {
    match inner.next()? {
        Some(x) => Ok(Box::new(Primed { inner, first: Some(x) })),
        None => Err("no audio in this file".into()),
    }
}

pub fn open(path: &Path) -> Result<Box<dyn Source>, String> {
    let meta = std::fs::metadata(path).map_err(|e| format!("cannot open the file: {e}"))?;
    if meta.is_dir() {
        return Err("this is a folder".into());
    }
    if meta.len() == 0 {
        return Err("the file is empty".into());
    }
    let first = match Native::open(path).and_then(|s| prime(Box::new(s))) {
        Ok(s) => return Ok(s),
        Err(e) => e,
    };
    #[cfg(windows)]
    if let Ok(s) = crate::mf::Reader::open(path).and_then(|s| prime(Box::new(s))) {
        return Ok(s);
    }
    if let Ok(s) = Ffmpeg::open(path).and_then(|s| prime(Box::new(s))) {
        return Ok(s);
    }
    Err(first)
}

/// Mono conversion and resampling shared by the readers.
pub struct Tail {
    rate: u32,
    rs: Option<Resampler>,
    mono: Vec<f32>,
}

impl Tail {
    pub fn new() -> Tail {
        Tail { rate: 0, rs: None, mono: Vec::new() }
    }
    pub fn feed(&mut self, x: &[f32], channels: usize, rate: u32, out: &mut Vec<f32>) {
        if rate != self.rate {
            self.finish(out);
            self.rate = rate;
            self.rs = Resampler::new(rate);
        }
        match &mut self.rs {
            None => downmix(x, channels, out),
            Some(rs) => {
                self.mono.clear();
                downmix(x, channels, &mut self.mono);
                rs.push(&self.mono, out);
            }
        }
    }
    pub fn finish(&mut self, out: &mut Vec<f32>) {
        if let Some(mut rs) = self.rs.take() {
            rs.finish(out);
        }
        self.rate = 0;
    }
}

struct Counted {
    f: File,
    len: u64,
    pos: Arc<AtomicU64>,
}

impl Read for Counted {
    fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
        let n = self.f.read(b)?;
        self.pos.fetch_add(n as u64, Relaxed);
        Ok(n)
    }
}

impl Seek for Counted {
    fn seek(&mut self, to: SeekFrom) -> std::io::Result<u64> {
        let p = self.f.seek(to)?;
        self.pos.store(p, Relaxed);
        Ok(p)
    }
}

impl MediaSource for Counted {
    fn is_seekable(&self) -> bool {
        true
    }
    fn byte_len(&self) -> Option<u64> {
        Some(self.len)
    }
}

enum Codec {
    Symphonia(Box<dyn AudioDecoder>),
    Opus(Opus),
}

struct Native {
    format: Box<dyn FormatReader>,
    codec: Codec,
    track: u32,
    duration: Option<f64>,
    len: u64,
    pos: Arc<AtomicU64>,
    tail: Tail,
    skip: usize, // samples (per channel) the encoder put before the audio
    buf: Vec<f32>,
    ended: bool,
    heard: bool,
    last_error: String,
    name: String,
}

fn codec_for(format: &dyn FormatReader) -> Result<(Codec, u32, usize, Option<f64>, String), String> {
    let track = format
        .default_track(TrackType::Audio)
        .or_else(|| format.tracks().iter().find(|t| t.codec_params.as_ref().is_some_and(|c| c.audio().is_some())))
        .ok_or("no audio track in this file")?;
    let p = track.codec_params.as_ref().and_then(|c| c.audio()).ok_or("unknown audio codec")?;
    let mut skip = 0;
    let (codec, name) = if p.codec == CODEC_ID_OPUS {
        let head = p.extra_data.as_deref().unwrap_or(&[]);
        let channels = p.channels.as_ref().map_or(2, |c| c.count());
        skip = track.delay.unwrap_or(0) as usize / 3; // counted at 48 kHz, decoded at 16
        (Codec::Opus(Opus::new(channels, head)?), "opus".to_string())
    } else {
        let d = symphonia::default::get_codecs()
            .make_audio_decoder(p, &AudioDecoderOptions::default())
            .map_err(|e| format!("cannot decode this audio codec: {e}"))?;
        let name = d.codec_info().short_name.to_string();
        (Codec::Symphonia(d), name)
    };
    let by_time = track.duration.zip(track.time_base).and_then(|(d, tb)| {
        let (num, den) = (tb.numer.get() as f64, tb.denom.get() as f64);
        (den > 0.0).then(|| d.get() as f64 * num / den)
    });
    let by_frames = track.num_frames.zip(p.sample_rate).map(|(n, r)| n as f64 / r.max(1) as f64);
    let duration = by_time.or(by_frames).filter(|d| d.is_finite() && *d > 0.0);
    Ok((codec, track.id, skip, duration, name))
}

impl Native {
    fn open(path: &Path) -> Result<Native, String> {
        let f = File::open(path).map_err(|e| format!("cannot open the file: {e}"))?;
        let len = f.metadata().map(|m| m.len()).unwrap_or(0);
        let pos = Arc::new(AtomicU64::new(0));
        let mss = MediaSourceStream::new(Box::new(Counted { f, len, pos: pos.clone() }), Default::default());
        let mut hint = Hint::new();
        if let Some(e) = path.extension().and_then(|e| e.to_str()) {
            hint.with_extension(&e.to_ascii_lowercase());
        }
        let format = symphonia::default::get_probe()
            .probe(&hint, mss, FormatOptions::default(), MetadataOptions::default())
            .map_err(|_| "this file format is not supported".to_string())?;
        let (codec, track, skip, duration, name) = codec_for(format.as_ref())?;
        Ok(Native { format, codec, track, duration, len, pos, tail: Tail::new(), skip, buf: Vec::new(), ended: false, heard: false, last_error: String::new(), name })
    }
}

impl Source for Native {
    fn next(&mut self) -> Result<Option<Vec<f32>>, String> {
        let mut out = Vec::new();
        // about half a second at a time
        while !self.ended && out.len() < OUT_RATE as usize / 2 {
            let packet = match self.format.next_packet() {
                Ok(Some(p)) => p,
                Ok(None) => {
                    self.ended = true;
                    break;
                }
                Err(SymError::ResetRequired) => {
                    // a chained stream: what follows has its own codec setup
                    match codec_for(self.format.as_ref()) {
                        Ok((codec, track, skip, _, _)) => (self.codec, self.track, self.skip) = (codec, track, skip),
                        Err(_) => self.ended = true,
                    }
                    continue;
                }
                Err(e) => {
                    // cut-off files end like this; what was heard before still counts
                    self.last_error = format!("the file is damaged: {e}");
                    self.ended = true;
                    break;
                }
            };
            if packet.track_id != self.track {
                continue;
            }
            let (channels, rate) = match &mut self.codec {
                Codec::Opus(o) => {
                    if let Err(e) = o.decode(&packet.data, &mut self.buf) {
                        self.last_error = e;
                        continue;
                    }
                    (o.channels, OUT_RATE)
                }
                Codec::Symphonia(d) => match d.decode(&packet) {
                    Ok(a) => {
                        let (n, rate) = (a.spec().channels().count(), a.spec().rate());
                        a.copy_to_vec_interleaved(&mut self.buf);
                        (n, rate)
                    }
                    Err(SymError::DecodeError(e)) => {
                        self.last_error = format!("damaged audio: {e}");
                        continue;
                    }
                    Err(e) => {
                        self.last_error = format!("cannot decode: {e}");
                        self.ended = true;
                        break;
                    }
                },
            };
            let mut x = &self.buf[..];
            if self.skip > 0 {
                let n = self.skip.min(x.len() / channels.max(1));
                x = &x[n * channels..];
                self.skip -= n;
            }
            self.tail.feed(x, channels, rate, &mut out);
        }
        if self.ended {
            self.tail.finish(&mut out);
        }
        self.heard |= !out.is_empty();
        match (out.is_empty(), self.heard) {
            (false, _) => Ok(Some(out)),
            (true, true) => Ok(None),
            (true, false) if self.last_error.is_empty() => Ok(None),
            (true, false) => Err(self.last_error.clone()),
        }
    }

    fn duration(&self) -> Option<f64> {
        self.duration
    }

    fn read_fraction(&self) -> f32 {
        if self.len == 0 { 0.0 } else { (self.pos.load(Relaxed) as f32 / self.len as f32).min(1.0) }
    }

    fn describe(&self) -> &str {
        &self.name
    }
}

/// libopus (translated to Rust), decoding straight to 16 kHz.
struct Opus {
    st: *mut unsafe_libopus::OpusMSDecoder,
    channels: usize,
}

impl Opus {
    /// `head`: the stream's OpusHead, when the container has it: it says how more than two channels are coupled.
    fn new(channels: usize, head: &[u8]) -> Result<Opus, String> {
        let (mut ch, mut streams, mut coupled, mut map) = (channels, 1, channels.saturating_sub(1), vec![0u8, 1]);
        if head.starts_with(b"OpusHead") && head.len() >= 19 {
            ch = head[9] as usize;
            coupled = ch.saturating_sub(1);
            if head[18] != 0 && head.len() >= 21 + ch {
                (streams, coupled, map) = (head[19] as usize, head[20] as usize, head[21..21 + ch].to_vec());
            }
        }
        if ch == 0 || ch > map.len() {
            return Err(format!("Opus with {ch} channels is not supported"));
        }
        let mut err = 0;
        // SAFETY: `map` holds `ch` entries; the decoder copies it. The state is freed in Drop.
        let st = unsafe { unsafe_libopus::opus_multistream_decoder_create(OUT_RATE as i32, ch as i32, streams as i32, coupled as i32, map.as_ptr(), &mut err) };
        if st.is_null() || err != 0 { Err("cannot start the Opus decoder".into()) } else { Ok(Opus { st, channels: ch }) }
    }

    fn decode(&mut self, packet: &[u8], out: &mut Vec<f32>) -> Result<(), String> {
        const MAX: usize = OUT_RATE as usize * 120 / 1000; // the longest packet: 120 ms
        out.resize(MAX * self.channels, 0.0);
        // SAFETY: `out` has room for MAX frames of all channels; the packet pointer and length belong together.
        let n = unsafe { unsafe_libopus::opus_multistream_decode_float(self.st, packet.as_ptr(), packet.len() as i32, out.as_mut_ptr(), MAX as i32, 0) };
        out.truncate(n.max(0) as usize * self.channels);
        if n < 0 { Err("damaged Opus audio".into()) } else { Ok(()) }
    }
}

impl Drop for Opus {
    fn drop(&mut self) {
        // SAFETY: created by opus_multistream_decoder_create, freed once.
        unsafe { unsafe_libopus::opus_multistream_decoder_destroy(self.st) }
    }
}

struct Ffmpeg {
    child: std::process::Child,
    rest: Vec<u8>,
}

impl Ffmpeg {
    fn open(path: &Path) -> Result<Ffmpeg, String> {
        let exe = if cfg!(windows) { "ffmpeg.exe" } else { "ffmpeg" };
        let near = std::env::current_exe().ok().and_then(|p| Some(p.parent()?.join(exe))).filter(|p| p.is_file());
        let path = std::path::absolute(path).map_err(|e| e.to_string())?;
        let mut c = std::process::Command::new(near.unwrap_or_else(|| exe.into()));
        c.args(["-v", "error", "-nostdin", "-i"]).arg(path).args(["-vn", "-ac", "1", "-ar", "16000", "-f", "f32le", "-"]);
        c.stdin(std::process::Stdio::null()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::null());
        #[cfg(windows)]
        std::os::windows::process::CommandExt::creation_flags(&mut c, 0x0800_0000); // no console window
        Ok(Ffmpeg { child: c.spawn().map_err(|e| e.to_string())?, rest: Vec::new() })
    }
}

impl Source for Ffmpeg {
    fn next(&mut self) -> Result<Option<Vec<f32>>, String> {
        let mut b = vec![0u8; 32_768];
        let out = self.child.stdout.as_mut().ok_or("ffmpeg has no output")?;
        while self.rest.len() < 4 {
            let n = out.read(&mut b).map_err(|e| e.to_string())?;
            if n == 0 {
                return Ok(None);
            }
            self.rest.extend_from_slice(&b[..n]);
        }
        let whole = self.rest.len() / 4 * 4;
        let x = self.rest[..whole].chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect();
        self.rest.drain(..whole);
        Ok(Some(x))
    }
    fn duration(&self) -> Option<f64> {
        None
    }
    fn describe(&self) -> &str {
        "ffmpeg"
    }
}

impl Drop for Ffmpeg {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folders_and_wildcards() {
        let d = std::env::temp_dir().join(format!("tasr-expand-{}", std::process::id()));
        std::fs::create_dir_all(d.join("sub.wav")).unwrap();
        for f in ["b.WAV", "a.wav", "notes.txt", "c1.mp3"] {
            std::fs::write(d.join(f), b"").unwrap();
        }
        let names = |p: &str| expand(vec![d.join(p)]).iter().map(|f| f.file_name().unwrap().to_string_lossy().into_owned()).collect::<Vec<_>>();
        assert_eq!(names(""), ["a.wav", "b.WAV", "c1.mp3"]);
        assert_eq!(names("*.wav"), ["a.wav", "b.WAV"]);
        assert_eq!(names("c?.*"), ["c1.mp3"]);
        assert_eq!(names("missing.wav"), ["missing.wav"]); // reported as missing later
        assert!(names("*.ogg").is_empty());
        std::fs::remove_dir_all(d).unwrap();
    }
}
