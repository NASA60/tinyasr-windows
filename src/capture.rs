//! Sound from the microphone, from what the computer plays (WASAPI loopback), or both mixed.

use std::sync::{Arc, Mutex};
use std::time::Instant;

use serde::Serialize;

#[cfg(windows)]
use crate::decode::Tail;
use crate::resample::OUT_RATE;

#[derive(Serialize, Clone, Debug)]
pub struct Device {
    pub id: String,
    pub name: String,
    /// "mic", or "system" for a loudspeaker whose sound can be recorded
    pub kind: &'static str,
    pub default: bool,
}

/// What a device has delivered and nobody has taken yet: 16 kHz mono.
#[derive(Default)]
struct Shared {
    pcm: Vec<f32>,
    error: Option<String>,
}

struct Line {
    shared: Arc<Mutex<Shared>>,
    _stream: backend::Stream,
}

impl Line {
    fn take(&self) -> Result<Vec<f32>, String> {
        let mut s = self.shared.lock().unwrap();
        match s.error.take() {
            Some(e) => Err(e),
            None => Ok(std::mem::take(&mut s.pcm)),
        }
    }
}

pub struct Input {
    mic: Option<Line>,
    system: Option<Line>,
    waiting: Vec<f32>, // system sound the microphone's clock has not reached yet
    since: Instant,
    given: u64,
}

pub fn devices() -> Vec<Device> {
    backend::devices()
}

impl Input {
    /// `source`: "mic", "system" or "both"; an empty device id is the default device.
    pub fn open(source: &str, mic: &str, system: &str) -> Result<Input, String> {
        let line = |kind: &'static str, id: &str| -> Result<Line, String> {
            let shared = Arc::new(Mutex::new(Shared::default()));
            Ok(Line { _stream: backend::open(kind, id, shared.clone())?, shared })
        };
        Ok(Input {
            mic: if source != "system" { Some(line("mic", mic)?) } else { None },
            system: if source != "mic" { Some(line("system", system)?) } else { None },
            waiting: Vec::new(),
            since: Instant::now(),
            given: 0,
        })
    }

    /// What was heard since the last call.
    pub fn read(&mut self) -> Result<Vec<f32>, String> {
        if let Some(s) = &self.system {
            self.waiting.extend(s.take()?);
        }
        let out = match &self.mic {
            Some(m) => {
                let mut x = m.take()?;
                if self.system.is_some() {
                    let n = x.len().min(self.waiting.len());
                    for (a, b) in x.iter_mut().zip(self.waiting.drain(..n)) {
                        *a = (*a + b).clamp(-1.0, 1.0);
                    }
                    let late = self.waiting.len().saturating_sub(OUT_RATE as usize);
                    self.waiting.drain(..late);
                }
                x
            }
            None => {
                // nothing arrives while the computer is silent: keep the clock going
                let mut x = std::mem::take(&mut self.waiting);
                let due = (self.since.elapsed().as_secs_f64() * OUT_RATE as f64) as u64;
                let missing = due.saturating_sub(self.given + x.len() as u64);
                if missing > OUT_RATE as u64 / 4 {
                    x.extend(std::iter::repeat_n(0.0, missing as usize));
                }
                self.given += x.len() as u64;
                x
            }
        };
        Ok(out)
    }
}

#[cfg(windows)]
mod backend {
    use super::*;
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    use cpal::{ErrorKind, FromSample, Sample, SampleFormat, SizedSample, StreamConfig};

    pub type Stream = cpal::Stream;

    fn name(d: &cpal::Device) -> String {
        d.description().map(|d| d.to_string()).unwrap_or_else(|_| "?".into())
    }

    pub fn devices() -> Vec<Device> {
        let host = cpal::default_host();
        let id = |d: &cpal::Device| d.id().map(|i| i.to_string()).unwrap_or_default();
        let mut out = Vec::new();
        let def = host.default_input_device().map(|d| id(&d));
        for d in host.input_devices().into_iter().flatten() {
            let i = id(&d);
            out.push(Device { default: def.as_ref() == Some(&i), id: i, name: name(&d), kind: "mic" });
        }
        let def = host.default_output_device().map(|d| id(&d));
        for d in host.output_devices().into_iter().flatten() {
            let i = id(&d);
            out.push(Device { default: def.as_ref() == Some(&i), id: i, name: name(&d), kind: "system" });
        }
        out
    }

    pub fn open(kind: &str, id: &str, shared: Arc<Mutex<Shared>>) -> Result<Stream, String> {
        let host = cpal::default_host();
        let mic = kind == "mic";
        let default = || if mic { host.default_input_device() } else { host.default_output_device() };
        // a device that is gone: the default one
        let chosen = if id.is_empty() { None } else { id.parse().ok().and_then(|i| host.device_by_id(&i)) };
        let d = chosen.or_else(default).ok_or(if mic { "no-mic" } else { "no-output" })?;
        let conf = if mic { d.default_input_config() } else { d.default_output_config() }.map_err(|e| explain(&e, mic))?;
        let f = conf.sample_format();
        let conf: StreamConfig = conf.into();
        let s = match f {
            SampleFormat::F32 => build::<f32>(&d, conf, shared),
            SampleFormat::I16 => build::<i16>(&d, conf, shared),
            SampleFormat::I24 => build::<cpal::I24>(&d, conf, shared),
            SampleFormat::I32 => build::<i32>(&d, conf, shared),
            SampleFormat::U8 => build::<u8>(&d, conf, shared),
            f => return Err(format!("the device's sample format is not supported: {f}")),
        }
        .map_err(|e| explain(&e, mic))?;
        s.play().map_err(|e| explain(&e, mic))?;
        Ok(s)
    }

    fn explain(e: &cpal::Error, mic: bool) -> String {
        match e.kind() {
            ErrorKind::PermissionDenied if mic => "mic-denied".into(),
            ErrorKind::DeviceBusy => "device-busy".into(),
            _ => e.to_string(),
        }
    }

    fn build<T: SizedSample + Send + 'static>(d: &cpal::Device, conf: StreamConfig, shared: Arc<Mutex<Shared>>) -> Result<Stream, cpal::Error>
    where
        f32: FromSample<T>,
    {
        let (channels, rate) = (conf.channels as usize, conf.sample_rate);
        let (mut tail, mut x, mut out) = (Tail::new(), Vec::new(), Vec::new());
        let errors = shared.clone();
        d.build_input_stream(
            conf,
            move |data: &[T], _: &_| {
                x.clear();
                x.extend(data.iter().map(|s| f32::from_sample(*s)));
                tail.feed(&x, channels, rate, &mut out);
                shared.lock().unwrap().pcm.append(&mut out);
            },
            move |e| {
                if !matches!(e.kind(), ErrorKind::Xrun | ErrorKind::RealtimeDenied | ErrorKind::DeviceChanged) {
                    errors.lock().unwrap().error = Some(e.to_string());
                }
            },
            None,
        )
    }
}

/// Development builds on other systems: a sound file plays as if it were the device.
#[cfg(not(windows))]
mod backend {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

    pub struct Stream(Arc<AtomicBool>);
    impl Drop for Stream {
        fn drop(&mut self) {
            self.0.store(true, Relaxed);
        }
    }

    pub fn devices() -> Vec<Device> {
        vec![Device { id: "fake".into(), name: "Test file".into(), kind: "mic", default: true }]
    }

    pub fn open(_: &str, _: &str, shared: Arc<Mutex<Shared>>) -> Result<Stream, String> {
        let path = std::env::var("TASR_FAKE_MIC").map_err(|_| "no-mic")?;
        let mut src = crate::decode::open(path.as_ref())?;
        let mut pcm = Vec::new();
        while let Ok(Some(x)) = src.next() {
            pcm.extend(x);
        }
        let stop = Arc::new(AtomicBool::new(false));
        let s = stop.clone();
        std::thread::spawn(move || {
            for c in pcm.chunks(OUT_RATE as usize / 20).map(<[f32]>::to_vec).chain(std::iter::repeat(vec![0.0; OUT_RATE as usize / 20])) {
                if s.load(Relaxed) {
                    return;
                }
                shared.lock().unwrap().pcm.extend(c);
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
        });
        Ok(Stream(stop))
    }
}
