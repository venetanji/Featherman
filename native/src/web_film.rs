// The browser decodes each clip into the same planar texture as native.
use std::cell::Cell;
pub const WIDTH: usize = 1920;
pub const ROWS: usize = 1620;
const LENGTH: f32 = 121. / 24.;
thread_local! { static BROKEN: Cell<u16> = const { Cell::new(0) }; }
pub fn available(index: usize) -> bool {
    BROKEN.with(|b| b.get() & (1 << index) == 0)
}
pub struct Film {
    index: usize,
    start: Option<f32>,
    last: f32,
    failed: bool,
}
impl Film {
    pub fn open(index: usize) -> Option<Self> {
        crate::web::scene(index);
        Some(Self {
            index,
            start: None,
            last: 0.,
            failed: false,
        })
    }
    pub fn index(&self) -> usize {
        self.index
    }
    pub fn failed(&self) -> bool {
        self.failed
    }
    pub fn progress(&self) -> f32 {
        self.start
            .map_or(0., |_| ((self.last + 1. / 24.) / LENGTH).min(1.))
    }
    pub fn elapsed(&self, t: f32) -> Option<f32> {
        Some(t - self.start?)
    }
    pub fn finished(&self, t: f32) -> bool {
        self.elapsed(t).is_some_and(|s| s >= LENGTH + 0.55)
    }
    pub fn exposure(&self, t: f32, auto: bool) -> f32 {
        let age = self.elapsed(t).unwrap_or_default();
        let fade = if auto {
            (LENGTH + 0.55 - age) / 0.4
        } else {
            1.
        };
        (age / 0.36).min(fade).clamp(0., 1.)
    }
    pub fn advance(&mut self, t: f32) -> Option<Vec<u8>> {
        let age = self.elapsed(t).unwrap_or_default();
        match crate::web::frame((age * 24.) as u32) {
            Some(data) if data.len() == WIDTH * ROWS => {
                self.start.get_or_insert(t);
                self.last = age;
                Some(data)
            }
            None if self.start.is_some() || t < 12. => None,
            _ => {
                // Switch both the drawing and hit targets to the illustrated book.
                self.failed = true;
                BROKEN.with(|b| b.set(b.get() | (1 << self.index)));
                None
            }
        }
    }
}
impl Drop for Film {
    fn drop(&mut self) {
        crate::web::close_scene(self.index);
    }
}
