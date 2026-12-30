// One independent take per illustration. Decode on a worker and keep no
// more than two frames ahead. Dropping the receiver cancels a page turn.
use openh264::{
    decoder::{Decoder, DecoderConfig, Flush},
    formats::YUVSource,
    nal_units, OpenH264API,
};
use std::sync::mpsc::{sync_channel, Receiver, TryRecvError};
use std::sync::{
    atomic::{AtomicUsize, Ordering::Relaxed},
    Arc,
};
pub const WIDTH: usize = 3840;
pub const HEIGHT: usize = 2160;
pub const ROWS: usize = HEIGHT * 3 / 2;
const FPS: f32 = 24.;
const FRAMES: usize = 121;
const SHOTS: [Option<&[u8]>; 12] = include!(concat!(env!("OUT_DIR"), "/shots.rs"));

fn decode(
    bytes: &[u8],
    mut accept: impl FnMut(&dyn YUVSource) -> bool,
) -> Result<(), openh264::Error> {
    let config = DecoderConfig::new().flush_after_decode(Flush::NoFlush);
    let mut decoder = Decoder::with_api_config(OpenH264API::from_source(), config)?;
    for unit in nal_units(bytes) {
        if let Some(frame) = decoder.decode(unit)? {
            if !accept(&frame) {
                return Ok(());
            }
        }
    }
    for frame in decoder.flush_remaining()? {
        if !accept(&frame) {
            break;
        }
    }
    Ok(())
}

// Preserve the native 4:2:0 samples. Y occupies the top of the texture,
// U and V share the lower third. Only trim codec padding symmetrically.
fn pack(src: &dyn YUVSource) -> Option<Vec<u8>> {
    let (w, h) = src.dimensions();
    if w != WIDTH || !(HEIGHT..=HEIGHT + 32).contains(&h) {
        return None;
    }
    let (sy, su, sv) = src.strides();
    let top = (h - HEIGHT) / 2;
    let mut pixels = Vec::with_capacity(WIDTH * ROWS);
    for y in top..top + HEIGHT {
        pixels.extend_from_slice(&src.y()[y * sy..y * sy + WIDTH]);
    }
    for y in top / 2..top / 2 + HEIGHT / 2 {
        pixels.extend_from_slice(&src.u()[y * su..y * su + WIDTH / 2]);
        pixels.extend_from_slice(&src.v()[y * sv..y * sv + WIDTH / 2]);
    }
    Some(pixels)
}

pub fn available(index: usize) -> bool {
    SHOTS[index].is_some()
}

pub struct Film {
    index: usize,
    frames: Receiver<(usize, Vec<u8>)>,
    wanted: Arc<AtomicUsize>,
    next: usize,
    start: Option<f32>,
    end: Option<f32>,
}
impl Film {
    pub fn open(index: usize) -> Option<Self> {
        let bytes = SHOTS[index]?;
        let (tx, frames) = sync_channel(1);
        let wanted = Arc::new(AtomicUsize::new(0));
        let goal = Arc::clone(&wanted);
        std::thread::Builder::new()
            .name("story".into())
            .spawn(move || {
                let mut number = 0;
                let mut skipped = 0;
                if let Err(e) = decode(bytes, |frame| {
                    // Always decode reference frames, but don't make a slow
                    // display upload every missed 12 MB picture before catching up.
                    let i = number;
                    number += 1;
                    if i < goal.load(Relaxed) && number < FRAMES && skipped < 3 {
                        skipped += 1;
                        return true;
                    }
                    skipped = 0;
                    pack(frame).is_some_and(|data| tx.send((i, data)).is_ok())
                }) {
                    eprintln!("Story shot {} could not decode: {e}", index + 1);
                }
            })
            .ok()?;
        Some(Self {
            index,
            frames,
            wanted,
            next: 0,
            start: None,
            end: None,
        })
    }
    pub fn index(&self) -> usize {
        self.index
    }
    pub fn failed(&self) -> bool {
        self.end.is_some() && self.next == 0
    }
    pub fn progress(&self) -> f32 {
        (self.next as f32 / FRAMES as f32).min(1.)
    }
    pub fn elapsed(&self, t: f32) -> Option<f32> {
        if let Some(end) = self.end {
            return Some(FRAMES as f32 / FPS + t - end);
        }
        Some((t - self.start?).min(self.next as f32 / FPS))
    }
    pub fn finished(&self, t: f32) -> bool {
        self.next > 0 && self.end.is_some_and(|end| t >= end + 0.55)
    }
    // Ease into the next painting only for automatic cuts. Keep the final
    // frame visible while the player is deciding what to do.
    pub fn exposure(&self, t: f32, auto: bool) -> f32 {
        let fade_in = (t - self.start.unwrap_or(t)) / 0.36;
        let fade_out = if auto {
            self.end.map_or(1., |end| (end + 0.55 - t) / 0.40)
        } else {
            1.
        };
        fade_in.min(fade_out).clamp(0., 1.)
    }
    pub fn advance(&mut self, t: f32) -> Option<Vec<u8>> {
        let goal = ((t - self.start.unwrap_or(t)) * FPS) as usize;
        self.wanted.store(goal, Relaxed);
        let mut current = None;
        while self.end.is_none() && self.next <= goal {
            let (index, data) = match self.frames.try_recv() {
                Ok(data) => data,
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    self.end = Some(t);
                    break;
                }
            };
            self.start.get_or_insert(t);
            current = Some(data);
            self.next = index + 1;
        }
        current
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn decode_story_reels() {
        for (i, shot) in SHOTS.iter().enumerate() {
            let Some(bytes) = shot else { continue };
            let mut count = 0;
            let mut hashes = std::collections::HashSet::new();
            let start = std::time::Instant::now();
            decode(bytes, |frame| {
                let packed = pack(frame).unwrap();
                assert_eq!(packed.len(), WIDTH * ROWS);
                hashes.insert(
                    packed[..WIDTH * HEIGHT]
                        .iter()
                        .step_by(3071)
                        .fold(0_u64, |h, &a| h.wrapping_mul(31).wrapping_add(u64::from(a))),
                );
                count += 1;
                true
            })
            .unwrap();
            println!(
                "Shot {}: {count} frames, {} distinct, {:?}",
                i + 1,
                hashes.len(),
                start.elapsed()
            );
            assert_eq!(count, FRAMES);
            assert!(hashes.len() >= 100);
        }
    }
}
