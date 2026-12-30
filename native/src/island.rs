// The shore and village share the exact same map coordinates as landing.
// All procedural decoration has its own seed, independent of gameplay.
use crate::{
    gpu::{Draw, Shadow},
    routes::{Area, Rng},
    terrain::Ridge,
    v, V,
};
use rapier2d::na::Vector3 as Vec3;
use std::f32::consts::TAU;
type P = Vec3<f32>;
pub const STEP: f32 = 10.;
#[derive(Clone, Copy)]
pub struct Cell {
    pub pos: V,
    pub distance: [f32; 4],
}
pub struct Island {
    pub model: Ridge,
    center: V,
    half: V,
    cells: Vec<Cell>,
    rocks: Vec<(V, f32)>,
    fill: bool,
}

impl Island {
    pub fn new(area: &Area) -> Option<Self> {
        if !(area.name.starts_with("geo-") && area.kind == "cliff")
            && !matches!(
                area.kind.as_str(),
                "mountain" | "city" | "wetland" | "forest"
            )
        {
            return None;
        }
        let (lo, hi) = area.bounds();
        let center = (lo + hi) * 0.5;
        let half = (hi - lo) * 0.5;
        let fill =
            !area.name.starts_with("set") && matches!(area.kind.as_str(), "mountain" | "city");
        let mut model = Ridge::new(center);
        let mut rng = Rng((center.x as u64) * 931 + center.y as u64);
        let scale = (half.x / 94.).min(half.y / 66.).clamp(0.46, 1.32);
        match area.kind.as_str() {
            "city" => town(&mut model, center - v(0., 12. * scale), scale, &area.name),
            "mountain" => {
                let count = if half.x > 136. && half.y > 110. { 2 } else { 1 };
                for i in 0..count {
                    let p = if count == 1 {
                        center
                    } else {
                        center + half.component_mul(&v(0.42, -0.4)) * (2. * i as f32 - 1.)
                    };
                    let r = scale * 43.;
                    model.peak(p + v(0.62, -0.38) * r, r * 0.74, r * 1.59, &mut rng);
                    model.peak(p + v(-0.20, 0.15) * r, r * 1.08, r * 2.11, &mut rng);
                    model.pine(p + v(-1.14, 0.22) * r, r * 1.28);
                    model.pine(p + v(1.03, 0.13) * r, r * 0.96);
                }
            }
            "cliff" => {
                for i in -1..=1 {
                    rock(&mut model, center + v(57. * i as f32, 36.), 17., &mut rng);
                }
                model.pine(center + v(-88., -11.), 80.);
                model.pine(center + v(86., -10.), 60.);
            }
            "forest" | "wetland" if area.name.starts_with("geo-") => {
                for i in 0..7 {
                    let a = i as f32 * 2.4;
                    model.pine(
                        center + v(45. * a.sin(), 33. * a.cos()),
                        34. + 48. * rng.unit(),
                    );
                }
            }
            _ => (),
        }
        if area.name.starts_with("geo-") {
            return Some(Self {
                model,
                center,
                half,
                cells: Vec::new(),
                rocks: Vec::new(),
                fill: false,
            });
        }
        // Sample the union of the route's convex landing polygons once.
        // Reuse shared corners so the breakers cross cells without seams.
        let margin = V::repeat(80.);
        let start = lo - margin;
        let dims = ((hi + margin - start) / STEP).map(|s| s.ceil() as usize + 1);
        let pos = |i: usize| start + v((i % dims.x) as f32, (i / dims.x) as f32) * STEP;
        let distance: Vec<f32> = (0..dims.x * dims.y)
            .map(|i| {
                let p = pos(i);
                area.shore(p)
                    .map(|q| (p - q).norm_squared())
                    .fold(f32::INFINITY, f32::min)
                    .sqrt()
            })
            .collect();
        let mut cells = Vec::new();
        let mut rocks = Vec::new();
        let mut sites = Vec::new();
        for y in 0..dims.y - 1 {
            for x in 0..dims.x - 1 {
                let i = y * dims.x + x;
                let corners = [i, i + 1, i + dims.x, i + dims.x + 1].map(|j| distance[j]);
                if corners.iter().all(|&d| d > 70.) || (!fill && corners.iter().all(|&d| d < 0.1)) {
                    continue;
                }
                cells.push(Cell {
                    pos: pos(i),
                    distance: corners,
                });
                if (26. ..42.).contains(&distance[i]) {
                    sites.push(pos(i));
                }
            }
        }
        for _ in 0..(2. + half.x / 58.) as usize {
            if sites.is_empty() {
                break;
            }
            let p = sites[rng.pick(sites.len())];
            sites.retain(|q| (*q - p).norm() > 95.);
            let r = 8. + rng.unit() * 9.;
            rock(&mut model, p, r, &mut rng);
            rocks.push((p, r));
            for side in [-1., 1.] {
                let q = p + v(side * 1.13, rng.unit() * 1.4 - 0.65) * r;
                rock(&mut model, q, r * (0.31 + 0.30 * rng.unit()), &mut rng);
            }
        }
        Some(Self {
            model,
            center,
            half,
            cells,
            rocks,
            fill,
        })
    }
    pub fn visible(&self, cam: V, half: V) -> bool {
        ((cam - self.center).abs() - half - self.half).max() < 310.
    }
    pub fn beach(&self, d: &mut Draw, cam: V, zoom: f32, t: f32) {
        let half = d.size * 0.5;
        for &cell in &self.cells {
            let offset = (cell.pos - cam) * zoom;
            if (offset.abs() - half).max() < STEP * zoom {
                d.shore_cell(half + offset, cell, zoom, t, self.fill);
            }
        }
        for &(p, r) in &self.rocks {
            d.breaker(
                half + (p - cam) * zoom,
                r * zoom,
                t + p.x * 0.012 + p.y * 0.008,
            );
        }
    }
}
pub(crate) fn rock(m: &mut Ridge, p: V, r: f32, rng: &mut Rng) {
    let tip = P::new(
        p.x - r * 0.23,
        p.y - r * 0.15,
        r * (0.67 + rng.unit() * 0.58),
    );
    let ring: [P; 7] = std::array::from_fn(|i| {
        let a = TAU * i as f32 / 7.;
        let w = r * (0.76 + 0.36 * rng.unit());
        P::new(p.x + a.cos() * w, p.y + a.sin() * w * 0.75, 1.)
    });
    for i in 0..7 {
        let a = ring[i];
        let b = ring[(i + 1) % 7];
        let high = a.lerp(&tip, 0.54);
        let next = b.lerp(&tip, 0.54);
        let slate = [0x243853, 0x3b4e63, 0x5f6f76, 0x82908d, 0xb9afa0];
        m.face([a, b, high], slate);
        m.face([high, b, next], slate);
        m.face(
            [high, next, tip],
            [0x46596a, 0x798689, 0x9aa19b, 0xd3b791, 0xf8d8ad],
        );
    }
    m.casters.push((p, v(r, r * 0.70), tip.z, Shadow::Tapered));
}

// A slight turn shows both the front wall and the return on each shop.
struct Town<'a> {
    m: &'a mut Ridge,
    p: V,
    k: f32,
}
impl Town<'_> {
    fn point(&self, [x, y, z]: [f32; 3]) -> P {
        P::new(
            self.p.x + (0.95 * x - 0.31 * y) * self.k,
            self.p.y + (0.19 * x + 0.68 * y) * self.k,
            z * self.k,
        )
    }
    fn quad(&mut self, a: [[f32; 3]; 4], color: u32) {
        let [a, b, c, d] = a.map(|p| self.point(p));
        self.m
            .faces
            .extend([([a, b, c], color), ([a, c, d], color)]);
    }
    fn block(&mut self, [x, y, w, d, z, h]: [f32; 6], wall: u32, roof: u32) {
        let (l, r, b, f) = (x - w, x + w, y - d, y + d);
        self.quad([[l, b, h], [r, b, h], [r, f, h], [l, f, h]], roof);
        self.quad([[l, f, h], [r, f, h], [r, f, z], [l, f, z]], wall);
        // Keep outward winding on both returns, even for vertical faces.
        self.quad([[l, b, h], [l, f, h], [l, f, z], [l, b, z]], wall);
        self.quad([[r, f, h], [r, b, h], [r, b, z], [r, f, z]], wall);
    }
    fn building_shadow(&mut self, x: f32, y: f32, w: f32, d: f32, h: f32) {
        self.m.casters.push((
            self.point([x, y, 0.]).xy(),
            v(w * 1.24, d) * self.k,
            h * self.k,
            Shadow::Building,
        ));
    }
    fn windows(&mut self, x: f32, y: f32, z: f32, n: usize) {
        for row in 0..n {
            for col in 0..3 {
                let l = x + col as f32 * 9. - 12.;
                let b = z + row as f32 * 17.;
                let lit = if (row + col) % 4 == 1 {
                    0x325774
                } else {
                    0x01ffdf93
                };
                self.quad(
                    [
                        [l, y, b + 9.],
                        [l + 5., y, b + 9.],
                        [l + 5., y, b],
                        [l, y, b],
                    ],
                    lit,
                );
            }
        }
    }
}
fn town(m: &mut Ridge, p: V, k: f32, name: &str) {
    let mut t = Town { m, p, k };
    let cream = 0xffe2a6;
    let coral = 0xe55738;
    let sea = 0x4aadb4;
    let stack = matches!(name, "city2" | "set1island1" | "set1island2")
        || name.starts_with("set4")
        || matches!(name, "geo-Fuzhou" | "geo-Wenzhou" | "geo-Incheon");
    // One footprint per building, including the full height of stacked roofs.
    t.building_shadow(-31., -15., 17., 17., 166.);
    t.building_shadow(12., -22., 18., 18., 112.);
    t.building_shadow(40., 4., 14., 13., 78.);
    t.building_shadow(-5., 24., 34., 16., 45.);
    if stack {
        // Tapered red and ivory chimney from the second tutorial city.
        for j in 0..8 {
            let z = j as f32 * 20.;
            let w = 17. - j as f32 * 0.9;
            let c = if j % 2 == 0 { 0xb44635 } else { cream };
            t.block([-31., -14., w, w, z, z + 20.], c, c);
        }
        t.block([-31., -14., 12., 12., 160., 166.], coral, 0x643442);
    } else {
        t.block([-30., -16., 17., 16., 0., 142.], 0xf0a538, cream);
        t.windows(-30., 0.5, 45., 6);
        t.quad(
            [
                [-47., -32., 142.],
                [-13., -32., 173.],
                [-13., 0., 173.],
                [-47., 0., 142.],
            ],
            coral,
        );
        t.m.faces.push((
            [[-47., 0., 142.], [-13., 0., 142.], [-13., 0., 173.]].map(|a| t.point(a)),
            0xffc859,
        ));
    }
    t.block([12., -22., 17., 17., 0., 106.], sea, 0xeff9eb);
    t.windows(12., -4., 43., 4);
    t.block([12., -22., 18., 18., 106., 112.], 0xf7b566, cream);
    t.block([40., 4., 13., 12., 0., 55.], 0x7dd6bb, coral);
    let top = t.point([40., 4., 89.]);
    let eaves = [
        [23., -12., 55.],
        [57., -12., 55.],
        [57., 20., 55.],
        [23., 20., 55.],
    ]
    .map(|q| t.point(q));
    for i in 0..4 {
        t.m.faces.push((
            [eaves[i], eaves[(i + 1) % 4], top],
            if i % 2 == 0 { coral } else { 0xf88349 },
        ));
    }
    // The old 43-high roof cut straight through the striped canopy.
    t.block([-5., 24., 34., 14., 0., 30.], 0x328e87, cream);
    t.windows(-21., 39., 7., 1);
    t.windows(11., 39., 7., 1);
    t.block([-5., 39., 5., 1., 0., 22.], 0x603e35, cream);
    for i in 0..9 {
        let x = -41. + i as f32 * 8.;
        t.quad(
            [
                [x, 9., 45.],
                [x + 8., 9., 45.],
                [x + 8., 43., 31.],
                [x, 43., 31.],
            ],
            if i % 2 == 0 { 0xff892e } else { cream },
        );
    }
}

#[test]
fn towns_and_shores_follow_landing_areas() {
    use crate::routes::Map;
    for id in 0..4 {
        let map = Map::new(id, &mut Rng(745));
        let mut cities = 0;
        for area in &map.areas {
            let Some(island) = Island::new(area) else {
                continue;
            };
            if id == 0 {
                assert!(!island.cells.is_empty());
                assert!(island.rocks.len() >= 2);
                for &(p, _) in &island.rocks {
                    assert!(!area.contains(p), "rock placed on {}", area.name);
                    assert!(area.near(p, 42.));
                }
            } else {
                assert!(island.cells.is_empty() && crate::flyway::land(area.pos));
            }
            if area.kind == "city" {
                cities += 1;
                assert!(island.model.faces.iter().any(|(_, c)| *c >> 24 == 1));
                assert!(map.items.iter().any(|i| i.art == "feather"
                    && (i.pos - area.pos).norm() < 74.
                    && area.contains(i.pos)));
            }
        }
        if id == 0 {
            assert_eq!(cities, 2);
        }
    }
}
