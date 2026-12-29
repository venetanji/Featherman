// All four routes share the same sky clock. The offset is cosmetic and never
// advances the seasonal front, hunger, weather or the flock simulation.
use crate::{
    game::{Hazard, STEP},
    v, V,
};
use std::f64::consts::TAU;

pub const PERIOD: f64 = 96.;
const START: f64 = 0.045;
const CELLS: usize = 4;

#[repr(C)]
#[derive(Default, Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Light {
    pub direction: [f32; 4],
    pub ambient: [f32; 4],
    pub shaft: [f32; 4],
    pub shop: [f32; 4],
    pub climate: [f32; 4], // frost latitude, zoom, time, warmth moving north
    pub cells: [[f32; 4]; CELLS],
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let f = ((x - a) / (b - a)).clamp(0., 1.);
    f * f * (3. - 2. * f)
}
pub fn next_phase(t: f64, offset: f64) -> (f64, &'static str) {
    let current = ((t + offset) / PERIOD + START).rem_euclid(1.);
    let index = ((current * 4. + 1e-9).floor() as usize + 1) % 4;
    let phase = index as f64 * 0.25;
    (
        (offset + (phase - current) * PERIOD).rem_euclid(PERIOD),
        ["Dawn", "Noon", "Sunset", "Midnight"][index % 4],
    )
}
pub fn flash(h: &Hazard, time: f32) -> f32 {
    if h.kind != 1 {
        return 0.;
    }
    let beat = ((time + h.pos.y.rem_euclid(17.)) * 0.58).fract();
    (1. - beat * 16.).max((1. - (beat - 0.12).abs() * 28.).max(0.))
}
impl Light {
    pub fn sky(t: f64, store: V) -> Self {
        let phase = TAU * (t / PERIOD + START).rem_euclid(1.);
        let (alt, azimuth) = phase.sin_cos();
        let alt = alt as f32;
        let night = 1. - smooth(-0.42, 0.11, alt);
        let day = smooth(-0.05, 0.70, alt);
        let golden = 1. - smooth(0.03, 0.59, alt.abs());
        let morning = smooth(-0.50, 0.50, azimuth as f32);
        let blend = |dawn: f32, dusk: f32, noon: f32, moon: f32| {
            let horizon = dusk + (dawn - dusk) * morning;
            let solar = horizon + (noon - horizon) * day;
            solar + (moon - solar) * night
        };
        // A low warm sun crosses from left to right. The moon takes over
        // at twilight. Keep the vertical component positive throughout.
        let x = -(azimuth as f32) * (1. - 2. * night);
        let z = 0.39 + 0.96 * alt.abs();
        let inv = 1. / (x * x + 0.60 * 0.60 + z * z).sqrt();
        Self {
            direction: [x * inv, -0.60 * inv, z * inv, golden],
            ambient: [
                blend(0.94, 0.79, 1.02, 0.087),
                blend(0.56, 0.26, 1., 0.175),
                blend(0.33, 0.51, 0.98, 0.39),
                night,
            ],
            shaft: [
                blend(1., 1., 1., 0.30),
                blend(0.64, 0.33, 0.94, 0.64),
                blend(0.23, 0.35, 0.78, 1.),
                blend(0.97, 1.02, 0.58, 0.32),
            ],
            shop: [store.x, store.y, 0., 0.],
            ..Self::default()
        }
    }
    // A drifting break in the high deck lights ordinary showers. Its
    // passage drives both the cloud highlights and the transmitted arc.
    pub fn sunbreak(&self, h: &Hazard, t: f32) -> f32 {
        if h.kind != 0 {
            return 0.;
        }
        let aperture = (t * 0.40 + h.pos.y * 0.017 + h.pos.x * 0.0017).sin();
        let daylight = 1. - smooth(0.06, 0.57, self.ambient[3]);
        daylight * smooth(0.22, 0.91, aperture)
    }
    pub fn shadow(&self) -> V {
        let [x, y, z, _] = self.direction;
        v(-x, -y) / (z + 0.49)
    }
    pub fn weather(&mut self, cam: V, half: V, hazards: &[Hazard], time: f32, alpha: f32) {
        // Keep nearby emitters in a fixed-size uniform. Rank by distance
        // to their rim so a large storm remains visible offshore.
        let mut rank = [f32::INFINITY; CELLS];
        for h in hazards.iter().filter(|h| h.kind <= 2) {
            let pos = h.pos + v(h.speed * (alpha - 1.) * STEP as f32, 0.);
            let r = h.radius();
            if ((pos - cam).abs() - half).max() > r * 2.6 + 250. {
                continue;
            }
            let score = (pos - cam).norm() - r;
            if let Some(i) = rank.iter().position(|&d| score < d) {
                rank[i..].rotate_right(1);
                self.cells[i..].rotate_right(1);
                rank[i] = score;
                // Storms and ordinary rain are exclusive. Positive values
                // are lightning, negative values are shafts in a shower.
                self.cells[i] = [pos.x, pos.y, r, flash(h, time) - self.sunbreak(h, time)];
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phase_preview_and_cycle() {
        let mut offset = 0.;
        let t = 1.5;
        for name in ["Noon", "Sunset", "Midnight", "Dawn", "Noon"] {
            let (next, label) = next_phase(t, offset);
            assert_eq!(label, name);
            offset = next;
            let sky = Light::sky(t + offset, V::zeros());
            match name {
                "Noon" => assert!(sky.direction[2] > 0.9 && sky.ambient[3] == 0.),
                "Midnight" => assert!(sky.ambient[3] == 1. && sky.ambient[2] > sky.ambient[0]),
                "Dawn" => assert!(sky.shadow().x > 0. && sky.ambient[1] > sky.ambient[2]),
                _ => assert!(sky.shadow().x < 0. && sky.ambient[1] < sky.ambient[2]),
            }
        }
        let mut prev = Light::sky(0., V::zeros());
        for i in 1..=144 * PERIOD as usize {
            let t = i as f64 / 144.;
            let now = Light::sky(t, V::zeros());
            let repeat = Light::sky(t + PERIOD, V::zeros());
            for (a, b) in now.direction.iter().zip(repeat.direction) {
                assert!((a - b).abs() < 1e-5);
            }
            assert!((prev.shadow() - now.shadow()).norm() < 0.02);
            for (a, b) in now.ambient.iter().zip(prev.ambient) {
                assert!((a - b).abs() < 0.01);
            }
            prev = now;
        }
    }
    #[test]
    fn local_lightning_matches_storm() {
        let mut sky = Light::sky(0., V::zeros());
        let hazards = [1, 0, 2, 3, 4].map(|kind| Hazard {
            kind,
            scale: 1.,
            pos: v(700. * kind as f32, 0.),
            speed: 60.,
        });
        sky.weather(V::zeros(), V::repeat(900.), &hazards, 0., 1.);
        assert_eq!(sky.cells[0], [0., 0., 170., 0.]);
        assert_eq!(sky.cells[1], [700., 0., 170., 1.]);
        assert_eq!(sky.cells[2], [1400., 0., 300., 0.]);
        assert_eq!(sky.cells[3], [0.; 4]);
        assert_eq!(flash(&hazards[0], 0.75), 0.);
        assert_eq!(std::mem::size_of::<Light>(), 144);
    }
}

#[test]
fn rainbows_require_sun_and_a_shower() {
    let day = Light::sky(PERIOD * (0.25 - START), V::zeros());
    let night = Light::sky(PERIOD * (0.75 - START), V::zeros());
    let mut rain = Hazard {
        pos: v(590., 1250.),
        kind: 0,
        speed: 60.,
        scale: 1.,
    };
    let mut visible = 0;
    for i in 0..240 {
        let t = i as f32 * 0.1;
        if day.sunbreak(&rain, t) > 0.5 {
            visible += 1;
        }
        assert_eq!(night.sunbreak(&rain, t), 0.);
    }
    assert!(visible > 0 && visible < 175);
    for kind in 1..=4 {
        rain.kind = kind;
        for i in 0..24 {
            assert_eq!(day.sunbreak(&rain, i as f32), 0.);
        }
    }
}
