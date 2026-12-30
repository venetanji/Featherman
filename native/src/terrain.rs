// Small triangulated ridges sit on the original collision polygons. Positions
// stay in map space until projection, so peaks move against their foothills.
use crate::{
    gpu::{Draw, Shadow},
    island::Island,
    routes::{Map, Rng, Route},
    v, V,
};
use rapier2d::na::Vector3;
use std::f32::consts::TAU;
type P = Vector3<f32>;
pub(crate) struct Ridge {
    center: V,
    pub casters: Vec<(V, V, f32, Shadow)>,
    pub faces: Vec<([P; 3], u32)>,
    facets: Vec<([P; 3], P, [u32; 5])>,
}
pub struct Terrain {
    ridges: Vec<Ridge>,
    islands: Vec<Island>,
    geographic: bool,
}
impl Ridge {
    pub fn new(center: V) -> Self {
        Self {
            center,
            faces: Vec::new(),
            facets: Vec::new(),
            casters: Vec::new(),
        }
    }
    pub fn shadows(&self, d: &mut Draw, cam: V, zoom: f32) {
        for &(p, base, h, shape) in &self.casters {
            let delta = d.light.shadow() * h * zoom;
            d.soft_shadow(
                (p - cam) * zoom + d.size * 0.5,
                base * zoom,
                delta,
                shape,
                1.,
            );
        }
    }
    pub fn face(&mut self, pts: [P; 3], palette: [u32; 5]) {
        let [a, b, c] = pts;
        let n = (b - a).cross(&(c - a)).normalize();
        self.facets.push((pts, n, palette));
    }
    // The mountain tile uses a mint cap, short dark strokes down each
    // green slope, and narrow spotted evergreens at the foot.
    pub fn peak(&mut self, p: V, r: f32, h: f32, rng: &mut Rng) {
        self.casters
            .push((p, v(r * 1.09, r * 0.54), h, Shadow::Tapered));
        const FOREST: [u32; 5] = [0x296c56, 0x377f54, 0x529856, 0x70ab54, 0x87b75b];
        const JADE: [u32; 5] = [0x288268, 0x319b70, 0x40ab77, 0x4eb97b, 0x65c37a];
        const CAP: [u32; 5] = [0x79ceb2, 0x8addbf, 0xa0ecc8, 0xb1f6d4, 0xc5ffe3];
        let top = P::new(p.x + r * (rng.unit() - 0.5) * 0.44, p.y - r * 0.12, h);
        let width = 0.87 + rng.unit() * 0.28;
        let ring: Vec<_> = (0..12)
            .map(|i| {
                let a = TAU * i as f32 / 12.;
                let radius = r * (0.9 + 0.19 * rng.unit());
                let base = P::new(
                    p.x + radius * width * a.cos(),
                    p.y + radius * 0.31 * a.sin(),
                    1.,
                );
                [
                    base,
                    base.lerp(&top, 0.43),
                    base.lerp(&top, if i % 2 == 0 { 0.64 } else { 0.78 }),
                ]
            })
            .collect();
        for i in 0..12 {
            let a = ring[i];
            let b = ring[(i + 1) % 12];
            // Mark the painted slopes for sky fill and altitude-based snow.
            for (j, palette) in [FOREST, JADE].into_iter().enumerate() {
                let palette = palette.map(|c| c | 0x02000000);
                self.face([a[j], b[j], a[j + 1]], palette);
                self.face([a[j + 1], b[j], b[j + 1]], palette);
            }
            self.face([a[2], b[2], top], CAP.map(|c| c | 0x03000000));
            if i < 6 {
                for (j, t) in [0.16, 0.39, 0.61].into_iter().enumerate() {
                    let center = a[0]
                        .lerp(&b[0], if j % 2 == 0 { 0.35 } else { 0.72 })
                        .lerp(&top, t)
                        + P::new(0., 0., 1.);
                    let across = (b[0] - a[0]).normalize() * (r * 0.035);
                    let up = (top - center).normalize() * (h * 0.059);
                    let dash = |k: f32| center + up * k.sin() + across * k.cos();
                    for k in 0..6 {
                        self.faces.push((
                            [
                                center,
                                dash(k as f32 * TAU / 6.),
                                dash((k + 1) as f32 * TAU / 6.),
                            ],
                            0x02286346,
                        ));
                    }
                }
            }
        }
    }
    pub fn pine(&mut self, p: V, h: f32) {
        self.casters
            .push((p, v(h * 0.15, h * 0.094), h, Shadow::Tapered));
        let tip = P::new(p.x, p.y, h);
        let trunk = P::new(p.x, p.y, 0.);
        let base = trunk.lerp(&tip, 0.18);
        let vertex = |i: usize| {
            let a = i as f32 * TAU / 7.;
            base + P::new(a.cos(), a.sin(), 0.) * (h * 0.105)
        };
        for i in 0..7 {
            self.face(
                [vertex(i), vertex(i + 1), tip],
                [0x14383f, 0x17484a, 0x195356, 0x256060, 0x347361],
            );
        }
        let side = P::new(h * 0.024, 0., 0.);
        self.faces
            .push(([trunk - side, trunk + side, base + side], 0x77421d));
        self.faces
            .push(([trunk - side, base - side, base + side], 0x77421d));
        for i in 0..4 {
            let level = 0.26 + 0.17 * i as f32;
            let dot = trunk.lerp(&tip, level)
                + P::new(
                    h * 0.028 * (-1f32).powi(i),
                    h * 0.13 * (1. - level),
                    h * 0.02,
                );
            let edge = |i: usize| {
                let a = i as f32 * TAU / 6.;
                dot + P::new(a.cos(), 0., a.sin() * 1.3) * h * 0.025
            };
            for k in 0..6 {
                self.faces.push(([dot, edge(k), edge(k + 1)], 0x609236));
            }
        }
    }
}
impl Terrain {
    pub fn new(map: &Map, r: &Route) -> Self {
        let mut ridges = Vec::new();
        let mut rng = Rng(2864);
        let mut cluster = |p: V, radius: f32, height: f32| {
            let mut ridge = Ridge::new(p);
            let spread = 0.8 + rng.unit() * 0.35;
            for sign in [-1., 1.] {
                if rng.unit() < 0.28 {
                    continue;
                }
                let offset = v(sign * spread, -0.18 - rng.unit() * 0.52);
                let size = 0.40 + rng.unit() * 0.46;
                ridge.peak(p + offset * radius, radius * size, height * size, &mut rng);
            }
            ridge.peak(p + v(0., 0.08) * radius, radius, height, &mut rng);
            for sign in [-1., 1.] {
                for i in 0..(rng.unit() * 3.) as i32 {
                    let offset = v(sign * (0.88 + i as f32 * 0.24), 0.25 + rng.unit() * 0.41);
                    ridge.pine(p + offset * radius, height * (0.40 + 0.43 * rng.unit()));
                }
            }
            ridges.push(ridge);
        };
        if map.tiles.is_empty() {
            let mut chosen = Vec::<V>::new();
            for (p, elevation, inland) in crate::flyway::summits() {
                if map
                    .areas
                    .iter()
                    .any(|a| (a.pos - p).norm_squared() < 190. * 190.)
                    || chosen
                        .iter()
                        .rev()
                        .take(80)
                        .any(|q| (p - q).norm_squared() < 155. * 155.)
                {
                    continue;
                }
                chosen.push(p);
                let radius = (32. + 0.048 * elevation).min(84.).min(inland * 0.78);
                cluster(p, radius, radius * (1.92 + (elevation / 2000.).min(0.62)));
            }
        } else {
            // Stagger the ridgeline along the coast, breaking at waterways.
            let mut coast = Rng(215);
            for (y, height) in [
                (205., 187.),
                (626., 76.),
                (986., 93.),
                (r.h - 1000., 85.),
                (r.h - 615., 112.),
                (r.h - 62., 150.),
            ] {
                let mut x = 0.;
                while x < r.w + 200. {
                    let p = v(x, y + coast.unit() * 238. - 119.);
                    if map.areas.iter().any(|a| {
                        matches!(a.kind.as_str(), "breeding" | "wintering") && a.contains(p)
                    }) && (p - map.store).norm() > 227.
                        && !map
                            .areas
                            .iter()
                            .any(|a| a.kind == "cliff" && (a.pos - p).norm() < 162.)
                    {
                        let size = height * (0.33 + 0.22 * coast.unit());
                        cluster(p, size, size * (1.58 + 0.48 * coast.unit()));
                    }
                    x += 150. + coast.unit() * 315.;
                }
            }
        }
        let islands = map.areas.iter().filter_map(Island::new).collect();
        Self {
            ridges,
            islands,
            geographic: map.tiles.is_empty(),
        }
    }
    pub fn draw(&self, d: &mut Draw, cam: V, zoom: f32, time: f32) {
        let half = d.size * 0.5;
        let visible = || self.islands.iter().filter(|i| i.visible(cam, half / zoom));
        for i in visible() {
            i.beach(d, cam, zoom, time);
        }
        for ridge in &self.ridges {
            if ((ridge.center - cam).abs() * zoom - half).max() < 420. * zoom {
                ridge.shadows(d, cam, zoom);
            }
        }
        for i in visible() {
            i.model.shadows(d, cam, zoom);
        }
        if self.geographic {
            let cliff = crate::flyway::stop(crate::flyway::END);
            let anchor = (cliff - cam) * zoom + half;
            d.soft_shadow(
                anchor,
                v(93., 32.) * zoom,
                d.light.shadow() * 62. * zoom,
                Shadow::Tapered,
                1.,
            );
            d.terrain_tile("cliff4", anchor, zoom * 0.92, cliff);
            crate::flyway::rocks(d, cam, zoom, time, false);
        }
        d.ground_complete();
        if self.geographic {
            crate::flyway::rocks(d, cam, zoom, time, true);
        }
        for i in visible() {
            i.model.draw(d, cam, zoom);
        }
        for ridge in &self.ridges {
            let delta = (ridge.center - cam).abs() * zoom - half;
            if delta.max() > 420. * zoom {
                continue;
            }
            ridge.draw(d, cam, zoom);
        }
    }
}
impl Ridge {
    pub fn draw(&self, d: &mut Draw, cam: V, zoom: f32) {
        let half = d.size * 0.5;
        let [x, y, z, _] = d.light.direction;
        let sun = P::new(x, y, z);
        // Traverse the original painted ramp continuously as the light
        // crosses each facet. The shader applies the ambient sky tint.
        let lit = self.facets.iter().map(|(pts, n, ramp)| {
            let u = ((n.dot(&sun) + 0.72) * 2.55).clamp(0., 4.);
            let index = (u as usize).min(3);
            let blend = u - index as f32;
            let a = ramp[index].to_be_bytes();
            let b = ramp[index + 1].to_be_bytes();
            let paint = u32::from_be_bytes(std::array::from_fn(|i| {
                (a[i] as f32 * (1. - blend) + b[i] as f32 * blend).round() as u8
            }));
            (pts, paint)
        });
        for (vertices, c) in lit.chain(self.faces.iter().map(|(v, c)| (v, *c))) {
            let screen = vertices.map(|p| {
                let xy = (p.xy() - cam) * zoom + half;
                [xy.x, xy.y, p.z * zoom, 0.]
            });
            d.face(screen, c);
        }
    }
}

// Match climate_noise in sprite.wgsl. Smooth interpolation in map space
// leaves snow in pockets instead of sliding a texture along with the front.
fn climate_noise(p: V) -> f32 {
    let cell = p.map(f32::floor);
    let f = (p - cell).map(|a| a * a * (3. - 2. * a));
    let value = |x: u32, y: u32| {
        let a = (cell.x as i32 as u32).wrapping_add(x);
        let b = (cell.y as i32 as u32).wrapping_add(y);
        let k = a.wrapping_mul(1597334677) ^ b.wrapping_mul(3812015801);
        let h = (k ^ (k >> 16)).wrapping_mul(2246822519);
        (h >> 8) as f32 / 16777216.
    };
    let row = |y| value(0, y) * (1. - f.x) + value(1, y) * f.x;
    row(0) * (1. - f.y) + row(1) * f.y
}
pub fn frost(p: V, snow: f32) -> f32 {
    let delta = snow - p.y;
    if delta.abs() > 288. {
        return (delta > 0.) as u8 as f32;
    }
    let offset = 238. * (climate_noise(p / 290.) - 0.5)
        + 116. * (climate_noise(p / 99.) - 0.5)
        + 52. * (climate_noise(p / 31.) - 0.5)
        + 22. * (climate_noise(p / 11.) - 0.5);
    let f = (0.5 + (delta + offset) / 144.).clamp(0., 1.);
    f * f * (3. - 2. * f)
}

#[test]
fn frost_follows_the_landscape() {
    let mut varied = false;
    for x in 0..1000 {
        let p = v(x as f32, 5400.);
        let f = frost(p, p.y);
        varied |= (f - frost(p + v(512., 0.), p.y)).abs() > 0.65;
        assert!((f - frost(p + v(0.1, 0.), p.y)).abs() < 0.02);
        assert!(f >= frost(p, p.y - 1.) && f <= frost(p, p.y + 1.));
    }
    assert!(varied);
}
