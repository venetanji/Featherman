// Tetrilaunch native-bay's embedded clip decoder and device-rate sampler.
mod score;
#[cfg(not(target_arch = "wasm32"))]
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
#[cfg(not(target_arch = "wasm32"))]
use cpal::{FromSample, SampleFormat, SizedSample, Stream, StreamConfig};
use crossbeam_queue::ArrayQueue;
use std::io::{Cursor, ErrorKind};
use std::sync::{
    atomic::{AtomicBool, AtomicU32, Ordering::Relaxed},
    Arc,
};
use symphonia::core::{
    audio::SampleBuffer, errors::Error, formats::FormatOptions, io::MediaSourceStream, probe::Hint,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
// Decode once before starting the audio callback.
struct Clip(Vec<[f32; 2]>);
impl Clip {
    #[cfg(not(target_arch = "wasm32"))]
    fn length(&self, rate: u32) -> u64 {
        (self.0.len() as u64 * rate as u64).div_ceil(44100)
    }

    fn decode(bytes: &'static [u8]) -> Result<Self> {
        let input = MediaSourceStream::new(Box::new(Cursor::new(bytes)), Default::default());
        let opts = FormatOptions {
            enable_gapless: true,
            ..Default::default()
        };
        let mut reader = symphonia::default::get_probe()
            .format(&Hint::new(), input, &opts, &Default::default())?
            .format;
        let params = &reader
            .default_track()
            .ok_or("missing audio track")?
            .codec_params;
        let mut decoder = symphonia::default::get_codecs().make(params, &Default::default())?;
        let mut frames = Vec::with_capacity(params.n_frames.unwrap_or(0) as usize);
        loop {
            let packet = match reader.next_packet() {
                Ok(p) => p,
                Err(Error::IoError(e)) if e.kind() == ErrorKind::UnexpectedEof => break,
                Err(e) => return Err(e.into()),
            };
            let decoded = decoder.decode(&packet)?;
            let spec = *decoded.spec();
            if spec.rate != 44100 {
                return Err("expected 44.1 kHz assets".into());
            }
            let mut pcm = SampleBuffer::<f32>::new(decoded.capacity() as u64, spec);
            pcm.copy_interleaved_ref(decoded);
            frames.extend(
                pcm.samples()
                    .chunks_exact(spec.channels.count())
                    .map(|pair| [pair[0], pair[pair.len() - 1]]),
            );
        }
        if frames.is_empty() {
            return Err("empty clip".into());
        }
        Ok(Self(frames))
    }

    fn sample(&self, frame: u64, rate: u32) -> [f32; 2] {
        let x = frame as f64 * 44100. / rate as f64;
        let i = x as usize;
        let Some(a) = self.0.get(i) else {
            return [0.; 2];
        };
        let b = self.0.get(i + 1).unwrap_or(a);
        let t = x.fract() as f32;
        [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])]
    }
}
#[derive(Debug, Clone, Copy)]
pub enum Cue {
    Coin,
    Food,
    Hatch,
    Nest,
    Land,
    Flap,
    Hit,
    Win,
    Water,
    Danger,
    Low,
    Critical,
    Recovered,
}
impl Cue {
    #[cfg(not(target_arch = "wasm32"))]
    fn warning(self) -> bool {
        matches!(self, Self::Low | Self::Critical)
    }
}

// Prepare these once alongside the Cocos clips. A short descending call
// rides over a low drum pulse. Reverse the interval when the flock is safe.
fn energy_cue(siren: &Clip, cue: Cue) -> Clip {
    use std::f32::consts::TAU;
    let (notes, weight) = match cue {
        Cue::Low => ([659., 523.], 0.28),
        Cue::Critical => ([523., 392.], 0.43),
        Cue::Recovered => ([523., 784.], 0.),
        _ => unreachable!(),
    };
    let mut out = vec![[0.; 2]; 26460];
    let mut low = 0.;
    for (i, sample) in out.iter_mut().enumerate() {
        let t = i as f32 / 44100.;
        // Filter the old alarm down to a soft attack and remove DC.
        let raw = siren.sample(i as u64, 88200)[0];
        low += 0.009 * (raw - low);
        let mut chime = 0.;
        for (j, note) in notes.into_iter().enumerate() {
            let u = t - j as f32 * 0.18;
            if u < 0. {
                continue;
            }
            let attack = 1. - (-210. * u).exp();
            let phase = TAU * (note * u + 0.19 * (1. - (-36. * u).exp()));
            let bell = phase.sin() + 0.19 * (2.01 * phase).sin();
            let thump = TAU * (84. * u + 1.5 * (1. - (-28. * u).exp()));
            chime += attack
                * (0.19 * bell * (-10. * u).exp()
                    + weight * (thump.sin() + 0.34 * (2. * thump).sin()) * (-22. * u).exp());
        }
        let fade = ((0.6 - t) * 25.).clamp(0., 1.);
        let texture = (raw - low) * weight * 0.46 * (t * 70.).min(1.) * (-5. * t).exp();
        *sample = [(chime + texture) * fade; 2];
    }
    Clip(out)
}
fn clips() -> Result<Vec<Clip>> {
    macro_rules! sounds {($($name:literal),*)=>{vec![$(Clip::decode(include_bytes!(concat!("../../res/sound/mp3/",$name)))?),*]}}
    let mut bank = sounds!(
        "coincollection.mp3",
        "foodcollection.mp3",
        "baby_birds.mp3",
        "nest_constructing.mp3",
        "land.wav",
        "flap.wav",
        "hit.wav",
        "continue.mp3",
        "float.wav",
        "danger.wav"
    );
    let siren = Clip::decode(include_bytes!("../../res/sound/mp3/siren.wav"))?;
    for cue in [Cue::Low, Cue::Critical, Cue::Recovered] {
        debug_assert_eq!(cue as usize, bank.len());
        bank.push(energy_cue(&siren, cue));
    }
    Ok(bank)
}
// Analyze in 10 ms windows off the audio thread. One atomic publishes
// the two envelopes at the actual playback cursor, including after loops.
#[cfg(not(target_arch = "wasm32"))]
fn envelopes(song: &Clip) -> Vec<u32> {
    let (mut low, mut mid) = (0., 0.);
    let mut env = [0f32; 2];
    song.0
        .chunks(441)
        .map(|chunk| {
            let mut power = [0.; 2];
            for [l, r] in chunk {
                let x = (l + r) * 0.5;
                low += 0.021 * (x - low);
                mid += 0.32 * (x - mid);
                power[0] += low * low;
                power[1] += (x - mid).powi(2);
            }
            for i in 0..2 {
                let level = (power[i] / chunk.len() as f32).sqrt() * [5., 14.][i];
                env[i] = level.clamp(env[i] * 0.93, 1.);
            }
            (env[0] * 65535.) as u32 | (((env[1] * 65535.) as u32) << 16)
        })
        .collect()
}
#[derive(Clone)]
pub struct Sound {
    transport: Arc<AtomicU32>,
    events: Arc<ArrayQueue<Cue>>,
    pub music: Arc<AtomicBool>,
    levels: Arc<AtomicU32>,
    pub effects: Arc<AtomicBool>,
}
impl Sound {
    pub fn new() -> Self {
        Self {
            transport: Arc::new(AtomicU32::new(score::QUIET)),
            levels: Arc::new(AtomicU32::new(0)),
            events: Arc::new(ArrayQueue::new(32)),
            music: Arc::new(AtomicBool::new(true)),
            effects: Arc::new(AtomicBool::new(true)),
        }
    }
    pub fn levels(&self) -> [f32; 2] {
        let bits = self.levels.load(Relaxed);
        [(bits & 65535) as f32 / 65535., (bits >> 16) as f32 / 65535.]
    }
    pub fn play(&self, cue: Cue) {
        if self.effects.load(Relaxed) {
            let _ = self.events.push(cue);
        }
    }
    #[cfg(target_arch = "wasm32")]
    pub fn init_web(&self) {
        if let Ok(bank) = clips() {
            for (i, clip) in bank.into_iter().enumerate() {
                crate::web::register(i, clip.0.as_flattened());
            }
        }
    }
    #[cfg(target_arch = "wasm32")]
    pub fn update_web(&self) {
        let levels = crate::web::audio(
            self.transport.load(Relaxed),
            self.music.load(Relaxed),
            self.effects.load(Relaxed),
        );
        self.levels.store(levels, Relaxed);
        while let Some(cue) = self.events.pop() {
            crate::web::play(cue as usize);
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    pub fn start(&self) -> Result<Stream> {
        let device = cpal::default_host()
            .default_output_device()
            .ok_or("no audio device")?;
        let cfg = device.default_output_config()?;
        let stream = match cfg.sample_format() {
            SampleFormat::F32 => self.build::<f32>(&device, cfg.config())?,
            SampleFormat::I16 => self.build::<i16>(&device, cfg.config())?,
            SampleFormat::U16 => self.build::<u16>(&device, cfg.config())?,
            _ => return Err("unsupported output format".into()),
        };
        stream.play()?;
        Ok(stream)
    }
    #[cfg(not(target_arch = "wasm32"))]
    fn build<T: SizedSample + FromSample<f32>>(
        &self,
        device: &cpal::Device,
        cfg: StreamConfig,
    ) -> Result<Stream> {
        let effects = clips()?;
        let mut score = score::Score::load(cfg.sample_rate.0)?;
        let rate = cfg.sample_rate.0;
        let shared = self.clone();
        let mut voices: Vec<(Cue, u64)> = Vec::with_capacity(16);
        let mut music_gain = 0.24;
        Ok(device.build_output_stream(
            &cfg,
            move |buf: &mut [T], _| {
                while let Some(cue) = shared.events.pop() {
                    if cue.warning() || matches!(cue, Cue::Recovered) {
                        voices.retain(|(old, _)| !old.warning());
                    }
                    if voices.len() < 16 {
                        voices.push((cue, 0))
                    }
                }
                let fx = shared.effects.load(Relaxed);
                if !fx {
                    voices.clear();
                }
                let music = shared.music.load(Relaxed);
                let target = if voices.iter().any(|(c, _)| c.warning()) {
                    0.155
                } else {
                    0.24
                };
                let slew = if target < music_gain { 42. } else { 6. } / rate as f32;
                score.sync(&shared);
                shared
                    .levels
                    .store(if music { score.levels() } else { 0 }, Relaxed);
                for frame in buf.chunks_exact_mut(cfg.channels as usize) {
                    music_gain += (target - music_gain) * slew;
                    let mut mix = score.sample(if music { music_gain } else { 0. }, fx);
                    voices.retain_mut(|(cue, k)| {
                        let clip = &effects[*cue as usize];
                        let sample = clip.sample(*k, rate);
                        *k += 1;
                        let gain = if matches!(cue, Cue::Flap) { 0.14 } else { 0.55 };
                        for i in 0..2 {
                            mix[i] += sample[i] * gain
                        }
                        fx && *k < clip.length(rate)
                    });
                    for (i, s) in frame.iter_mut().enumerate() {
                        *s = T::from_sample(mix[i % 2].clamp(-1., 1.))
                    }
                }
            },
            |e| eprintln!("Audio stream: {e}"),
            None,
        )?)
    }
}
#[test]
fn audio_bank() {
    let bank = clips().unwrap();
    assert_eq!(bank.len(), 13);
    for cue in [Cue::Low, Cue::Critical, Cue::Recovered] {
        let pcm = &bank[cue as usize].0;
        assert!(pcm[0][0].abs() < 0.001 && pcm.last().unwrap()[0].abs() < 0.001);
        assert!(pcm.iter().all(|s| s[0].abs() < 0.95));
        for attack in [0, 7938] {
            assert!(pcm[attack..attack + 2205].iter().any(|s| s[0].abs() > 0.10));
        }
    }
    for clip in bank {
        assert!(clip.0.iter().any(|p| p[0].abs() > 0.01));
    }
}
