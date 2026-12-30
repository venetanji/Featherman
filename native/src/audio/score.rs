// The two synchronized story tracks are edited in narrative order. A repeated
// painting gets a new cue when the chick becomes the guide.
use super::Sound;
use std::sync::atomic::Ordering::Relaxed;

pub(super) const QUIET: u32 = 3;
const STORY: u32 = 4;
const SLOT_MS: u32 = 5600;
impl Sound {
    pub fn world(&self, night: bool, south: bool) {
        self.transport.store(
            if night {
                1
            } else if south {
                2
            } else {
                0
            },
            Relaxed,
        );
    }
    pub fn quiet(&self) {
        self.transport.store(QUIET, Relaxed);
    }
    pub fn scene(&self, slot: usize, seconds: f32) {
        let ms = ((seconds * 1000.) as u32).min(SLOT_MS - 1);
        let pos = STORY + slot as u32 * SLOT_MS + ms;
        self.transport.store(pos, Relaxed);
    }
}
#[cfg(not(target_arch = "wasm32"))]
pub(super) use mixer::Score;
#[cfg(not(target_arch = "wasm32"))]
mod mixer {
    use super::*;
    use crate::audio::{envelopes, Clip, Result};
    struct Loop {
        song: Clip,
        energy: Vec<u32>,
        pos: u64,
        gain: f32,
    }
    impl Loop {
        fn new(song: Clip) -> Self {
            Self {
                energy: envelopes(&song),
                song,
                pos: 0,
                gain: 0.,
            }
        }
    }
    #[derive(Default, Clone, Copy)]
    struct Head {
        pos: u64,
        gain: f32,
        end: u64,
    }
    impl Head {
        fn step(&mut self, target: f32, step: f32, rate: u32) {
            if self.pos < self.end {
                let remaining = (self.end - self.pos) as f32 / rate as f32;
                let target = target.min(remaining / 0.32);
                self.gain += (target - self.gain).clamp(-step, step);
                self.pos += 1;
            } else {
                self.gain = 0.;
            }
        }
    }

    pub(crate) struct Score {
        flight: [Loop; 3],
        music: Clip,
        music_pos: u64,
        music_gain: f32,
        effects: Clip,
        current: Head,
        previous: Head,
        slot: Option<u32>,
        rate: u32,
        route: u32,
        last_cmd: u32,
    }
    impl Score {
        pub fn load(rate: u32) -> Result<Self> {
            Ok(Self {
                flight: [
                    Loop::new(Clip::decode(include_bytes!("../../northbound.mp3"))?),
                    Loop::new(Clip::decode(include_bytes!("../../moonrise.mp3"))?),
                    Loop::new(Clip::decode(include_bytes!("../../homeward.mp3"))?),
                ],
                music: Clip::decode(include_bytes!("../../story/crossing.mp3"))?,
                music_pos: 0,
                music_gain: 0.,
                effects: Clip::decode(include_bytes!("../../story/foley.mp3"))?,
                current: Head::default(),
                previous: Head::default(),
                slot: None,
                rate,
                route: QUIET,
                last_cmd: QUIET,
            })
        }

        // Publish positions once per presented image. The mixer runs on the
        // device clock between images. Crossfade discontinuities without bending
        // pitch or retriggering the beginning on every redraw.
        pub fn sync(&mut self, sound: &Sound) {
            let cmd = sound.transport.load(Relaxed);
            if cmd == self.last_cmd {
                return;
            }
            self.last_cmd = cmd;
            self.route = cmd.min(STORY);
            if self.route != STORY {
                if self.slot.take().is_some() {
                    self.previous = std::mem::take(&mut self.current);
                }
                return;
            }
            let ms = cmd - STORY;
            let slot = ms / SLOT_MS;
            let frame = |t: u32| u64::from(t) * u64::from(self.rate) / 1000;
            let pos = frame(ms);
            // Join the score at this chapter once. Decoder stalls, page turns
            // and choices only affect the scene-specific Foley below.
            if self.slot.is_none() {
                self.music_pos = pos;
            }
            let limit = frame((slot + 1) * SLOT_MS);
            let delta = self.current.pos.abs_diff(pos);
            let stalled = ms % SLOT_MS < 5040 && delta > frame(180);
            if self.slot.is_none() || (self.slot != Some(slot) && delta > frame(85)) || stalled {
                self.previous = self.current;
                self.current = Head {
                    pos,
                    gain: 0.,
                    end: limit,
                };
            }
            self.current.end = limit;
            self.slot = Some(slot);
        }
        pub fn levels(&self) -> u32 {
            let mut bands = [0.; 2];
            for song in &self.flight {
                let idx = (song.pos * 100 / self.rate as u64) as usize;
                let e = song.energy[idx.min(song.energy.len() - 1)];
                bands[0] += song.gain * (e & 65535) as f32;
                bands[1] += song.gain * (e >> 16) as f32;
            }
            bands[0].min(65535.) as u32 | ((bands[1].min(65535.) as u32) << 16)
        }
        pub fn sample(&mut self, gain: f32, fx: bool) -> [f32; 2] {
            let mut out = [0.; 2];
            let rate = self.rate;
            let step = if self.slot.is_some() { 6. } else { 0.95 } / rate as f32;
            for (i, track) in self.flight.iter_mut().enumerate() {
                let target = if self.route == i as u32 { 1. } else { 0. };
                track.gain += (target - track.gain).clamp(-step, step);
                if track.gain > 0. && gain > 0. {
                    let x = track.song.sample(track.pos, rate);
                    track.pos = (track.pos + 1) % track.song.length(rate);
                    for j in 0..2 {
                        out[j] += x[j] * gain * track.gain;
                    }
                }
            }
            let target = if self.route == STORY { 1. } else { 0. };
            self.music_gain += (target - self.music_gain).clamp(-step, step);
            if self.music_gain > 0. {
                let m = self.music.sample(self.music_pos, rate);
                self.music_pos = (self.music_pos + 1) % self.music.length(rate);
                for j in 0..2 {
                    out[j] += m[j] * gain * self.music_gain;
                }
            }
            for (head, target) in [(&mut self.current, 1.), (&mut self.previous, 0.)] {
                if target == 0. && head.gain == 0. {
                    continue;
                }
                if fx && head.gain > 0. {
                    let e = self.effects.sample(head.pos, rate);
                    for j in 0..2 {
                        out[j] += head.gain * (e[j] * 0.69);
                    }
                }
                head.step(target, 15. / rate as f32, rate);
            }
            out
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn film_mix_and_transport() {
            let sound = Sound::new();
            let mut score = Score::load(48000).unwrap();
            for track in &score.flight {
                assert!(track.song.0.len() > 44100 * 80);
                for shift in [0, 16] {
                    assert!(
                        track
                            .energy
                            .windows(2)
                            .filter(|p| (p[0] >> shift) & 65535 != (p[1] >> shift) & 65535)
                            .count()
                            > 500
                    );
                }
            }
            for clip in [&score.music, &score.effects] {
                assert!(clip.length(48000).abs_diff(48000 * 84) < 2400);
            }
            let mut peak = 0_f32;
            for slot in 0..15 {
                let mut power = [0_f64; 2];
                for block in 0..560 {
                    sound.scene(slot, block as f32 / 100.);
                    score.sync(&sound);
                    assert_eq!(score.current.pos, (slot * 560 + block) as u64 * 480);
                    assert_eq!(score.music_pos, score.current.pos);
                    if slot > 0 {
                        assert_eq!(score.music_gain, 1.);
                    }
                    for _ in 0..480 {
                        let pos = score.current.pos;
                        let [l, r] = score.sample(0.24, true);
                        peak = peak.max(l.abs()).max(r.abs());
                        power[0] += score.music.sample(pos, 48000)[0].powi(2) as f64;
                        power[1] += score.effects.sample(pos, 48000)[0].powi(2) as f64;
                    }
                }
                assert!(power[0] > 1. && power[1] > 1., "missing sound on {slot}");
            }
            assert!((0.12..0.94).contains(&peak));
            // Enter the aircraft shot out of order. M and F must each leave
            // the other stem running. A held choice should only stop Foley.
            let pos = score.music_pos;
            sound.scene(10, 1.8);
            score.sync(&sound);
            assert_eq!(score.music_pos, pos);
            assert_eq!(score.music_gain, 1.);
            for _ in 0..4800 {
                score.sample(0.24, true);
            }
            for (gain, fx) in [(0., true), (0.24, false), (0., false)] {
                let pos = score.current.pos;
                let music = score.music.sample(score.music_pos, 48000);
                let effects = score.effects.sample(pos, 48000);
                let mixed = score.sample(gain, fx);
                for j in 0..2 {
                    assert_eq!(
                        mixed[j],
                        music[j] * gain + if fx { effects[j] * 0.69 } else { 0. }
                    );
                }
            }
            for _ in 0..48000 * 4 {
                score.sample(0.24, true);
            }
            assert_eq!(score.current.gain, 0.);
            let expected = score.music.sample(score.music_pos, 48000);
            assert_eq!(score.sample(0.24, true), expected.map(|x| x * 0.24));
            let pos = score.music_pos;
            sound.scene(11, 0.);
            score.sync(&sound);
            assert_eq!(score.music_pos, pos);
            assert_eq!(score.current.pos, 11 * 5600 * 48);
            sound.quiet();
            score.sync(&sound);
            for (night, south, idx) in [(false, false, 0), (true, false, 1), (false, true, 2)] {
                sound.world(night, south);
                score.sync(&sound);
                for _ in 0..60000 {
                    score.sample(0.24, true);
                }
                assert_eq!(score.flight[idx].gain, 1.);
                assert!(score
                    .flight
                    .iter()
                    .enumerate()
                    .all(|(n, t)| n == idx || t.gain == 0.));
            }
        }
    }
}
