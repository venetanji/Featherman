// Mapzen Terrarium elevations in metres, 0.01 degree spacing. See README
// for attribution. The playable mesh samples every second post. The chart
// samples that same surface at a lower density.
use crate::{
    gpu::{Draw, Shadow},
    v, V,
};
use std::sync::OnceLock;
const DEM: &[u8; 1601 * 1751 * 2] = include_bytes!("../flyway.bin");
pub const WIDTH: f32 = 8000.;
pub const HEIGHT: f32 = 10500.;
const COLS: usize = 801;
const ROWS: usize = 876;
const DX: f32 = 10.;
const DY: f32 = 12.;
pub fn project(lon: f32, lat: f32) -> V {
    v((lon - 112.5) * 500., (38.5 - lat) * 600.)
}
pub fn coordinates(p: V) -> V {
    v(112.5 + p.x / 500., 38.5 - p.y / 600.)
}
pub fn km(a: V, b: V) -> f32 {
    // Haversine on the original angular differences avoids position
    // cancellation on short, high-frequency movement samples.
    let lat = coordinates(a).y.to_radians();
    let dlat = ((a.y - b.y) / 600.).to_radians();
    let dlon = ((a.x - b.x) / 500.).to_radians();
    let h =
        (0.5 * dlat).sin().powi(2) + lat.cos() * (lat + dlat).cos() * (0.5 * dlon).sin().powi(2);
    12742. * h.sqrt().asin()
}
// A game route through coastal regions on the East Asian flyway, not
// telemetry from an individual bird. Coordinates are approximate.
pub const STOPS: [(&str, f32, f32); 12] = [
    ("Deep Bay", 114.035, 22.49),
    ("Shantou", 116.7, 23.35),
    ("Xiamen", 118.10, 24.48),
    ("Xinghua Bay", 119.45, 25.42),
    ("Min estuary", 119.65, 26.),
    ("Wenzhou", 120.70, 27.98),
    ("Hangzhou Bay", 121.3, 30.27),
    ("Yangtze estuary", 121.9, 31.5),
    ("Yancheng", 120.55, 33.55),
    ("Jiaozhou Bay", 120.33, 36.13),
    ("Rongcheng", 122.45, 37.15),
    ("Gyeonggi Bay", 126.35, 37.6),
];
pub const END: usize = STOPS.len() - 1;
pub fn stop(i: usize) -> V {
    static POINTS: OnceLock<[V; STOPS.len()]> = OnceLock::new();
    POINTS.get_or_init(|| STOPS.map(|(_, x, y)| nearest(project(x, y))))[i]
}
struct Post {
    height: f32,
    distance: f32,
    nearest: usize,
    shade: OnceLock<Shade>,
}
struct Shade {
    horizon: [f32; 5],
    exposure: f32,
}
fn point(i: usize) -> V {
    v((i % COLS) as f32 * DX, (i / COLS) as f32 * DY)
}
fn grid() -> &'static [Post] {
    static POSTS: OnceLock<Vec<Post>> = OnceLock::new();
    POSTS.get_or_init(|| {
        let mut posts: Vec<_> = (0..COLS * ROWS)
            .map(|i| {
                let j = 4 * (i / COLS * 1601 + i % COLS);
                let height = i16::from_le_bytes([DEM[j], DEM[j + 1]]) as f32;
                Post {
                    height,
                    distance: f32::INFINITY,
                    nearest: i,
                    shade: OnceLock::new(),
                }
            })
            .collect();
        // Coarse DEMs quantise flat tidal areas to zero. Suppress isolated
        // one-post holes and splinters before finding the waterline.
        for _ in 0..2 {
            let mask: Vec<bool> = posts.iter().map(|p| p.height > 0.).collect();
            for i in COLS + 1..posts.len() - COLS - 1 {
                if i % COLS == 0 || i % COLS == COLS - 1 {
                    continue;
                }
                let n = [i - COLS, i, i + COLS]
                    .iter()
                    .map(|&j| mask[j - 1] as u8 + mask[j] as u8 + mask[j + 1] as u8)
                    .sum::<u8>();
                if n >= 6 && !mask[i] {
                    posts[i].height = 1.;
                }
                if n <= 3 && posts[i].height < 12. {
                    posts[i].height = 0.;
                }
            }
        }
        // Propagate closest samples on the opposite side of the shoreline.
        // This also supplies a bounded-time rescue target on open water.
        for reverse in [false, true] {
            for j in 0..posts.len() {
                let i = if reverse { posts.len() - 1 - j } else { j };
                for offset in [1, COLS - 1, COLS, COLS + 1] {
                    let k = if reverse {
                        i + offset
                    } else {
                        i.wrapping_sub(offset)
                    };
                    if k >= posts.len() || (k % COLS).abs_diff(i % COLS) > 1 {
                        continue;
                    }
                    let same = (posts[k].height > 0.) == (posts[i].height > 0.);
                    if same && !posts[k].distance.is_finite() {
                        continue;
                    }
                    let target = if same { posts[k].nearest } else { k };
                    let d = (point(target) - point(i)).norm_squared();
                    if d < posts[i].distance {
                        posts[i].nearest = target;
                        posts[i].distance = d;
                    }
                }
            }
        }
        for p in &mut posts {
            p.distance = (p.distance.sqrt() - 5.) * if p.height > 0. { -1. } else { 1. };
        }
        posts
    })
}
// Only bake the five horizon slopes for samples the camera actually sees.
// Landing checks and route planning need no lighting data.
fn shade(posts: &[Post], i: usize) -> &Shade {
    posts[i].shade.get_or_init(|| {
        if posts[i].distance > 64. {
            return Shade {
                exposure: 1.,
                horizon: [0.; 5],
            };
        }
        let z = posts[i].height.clamp(0., 2154.) * 0.065;
        // Occlusion by nearby hills remains visible even with overhead sun.
        // Sample both banks of a valley without wrapping across map edges.
        let mut cover = 0.;
        for dy in -1_isize..=1 {
            for dx in -1_isize..=1 {
                if (dx, dy) == (0, 0) {
                    continue;
                }
                let mut slope = 0_f32;
                let run = (dx as f32 * DX).hypot(dy as f32 * DY);
                for step in [1, 3, 7] {
                    let x = (i % COLS).wrapping_add_signed(dx * step);
                    let y = (i / COLS).wrapping_add_signed(dy * step);
                    if x >= COLS || y >= ROWS {
                        break;
                    }
                    let rise = posts[y * COLS + x].height.clamp(0., 2154.) * 0.065 - z;
                    slope = slope.max(rise / (step as f32 * run));
                }
                cover += slope / (0.52 + slope);
            }
        }
        let exposure = 1. - 0.85 * cover / 8.;
        let mut slopes = [0.; 5];
        for (bearing, dx) in (-2_i32..=2).enumerate() {
            let spacing = (DY * DY + (dx as f32 * DX).powi(2)).sqrt();
            let mut horizon = 0_f32;
            for step in 1..=12.min(i / COLS) {
                let x = (i % COLS) as i32 + dx * step as i32;
                if !(0..COLS as i32).contains(&x) {
                    break;
                }
                let neighbor = (i / COLS - step) * COLS + x as usize;
                let rise = posts[neighbor].height.clamp(0., 2154.) * 0.065 - z;
                horizon = horizon.max(rise / (spacing * step as f32));
            }
            slopes[bearing] = horizon;
        }
        Shade {
            horizon: slopes,
            exposure,
        }
    })
}
fn at(p: V) -> usize {
    (p.y / DY).round().clamp(0., (ROWS - 1) as f32) as usize * COLS
        + (p.x / DX).round().clamp(0., (COLS - 1) as f32) as usize
}
pub fn land(p: V) -> bool {
    shore_distance(p) <= 0.
}
// A spoonbill can stand in the surf up to roughly one landing sprite's
// leg length from the beach. Leave the actual waterline and depth intact.
pub fn in_wading_range(p: V) -> bool {
    shore_distance(p) <= 18.
}
pub fn deep_water(p: V) -> bool {
    // Coast smoothing flattens underwater posts. Read the original signed
    // elevation in metres as well as the playable shoreline distance.
    let x = (p.x / (DX * 0.5)).round().clamp(0., 1600.) as usize;
    let y = (p.y / (DY * 0.5)).round().clamp(0., 1750.) as usize;
    let j = 2 * (y * 1601 + x);
    i16::from_le_bytes([DEM[j], DEM[j + 1]]) <= -20 && shore_distance(p) >= 150.
}
fn shore_distance(p: V) -> f32 {
    // Interpolate across the same diagonal as the two GPU triangles.
    let q = v(p.x / DX, p.y / DY).zip_map(&v(COLS as f32 - 1.001, ROWS as f32 - 1.001), |a, b| {
        a.clamp(0., b)
    });
    let i = q.y as usize * COLS + q.x as usize;
    let f = q.map(f32::fract);
    let d = |j: usize| grid()[j].distance;
    if f.x + f.y < 1. {
        d(i) * (1. - f.x - f.y) + d(i + 1) * f.x + d(i + COLS) * f.y
    } else {
        d(i + 1 + COLS) * (f.x + f.y - 1.) + d(i + 1) * (1. - f.y) + d(i + COLS) * (1. - f.x)
    }
}
pub fn nearest(p: V) -> V {
    let a = &grid()[at(p)];
    if land(p) {
        p
    } else if a.height > 0. {
        point(at(p))
    } else {
        point(a.nearest)
    }
}
// Only ornament high ground. Pick a local summit in each patch, retaining
// the actual coastlines, low delta plains and safe landing areas.
pub fn summits() -> impl Iterator<Item = (V, f32, f32)> {
    let posts = grid();
    (0..ROWS - 20).step_by(20).flat_map(move |y| {
        (0..COLS - 23).step_by(23).filter_map(move |x| {
            let i = (y + 2..y + 18)
                .flat_map(|j| j * COLS + x + 2..j * COLS + x + 21)
                .filter(|&k| posts[k].distance < -44. && posts[k].height >= 145.)
                .max_by_key(|&k| posts[k].height as i32)?;
            Some((point(i), posts[i].height, -posts[i].distance))
        })
    })
}

pub fn surface(d: &mut Draw, cam: V, zoom: f32, chart: bool) {
    let posts = grid();
    let stride = if chart { 5 } else { 1 };
    let size = v(DX, DY) * (zoom * stride as f32);
    let half = d.size * 0.5;
    // Height pushes vertices outwards horizontally and up the screen.
    // Only the lower edge needs extra rows for peaks. Keep the chart's
    // sampling origin unchanged since its grid samples every fifth post.
    let padding = if chart { 154. } else { 1. };
    let reach = (half + V::repeat(padding)) / zoom;
    let x0 = ((cam.x - reach.x) / DX) as usize;
    let y0 = ((cam.y - reach.y) / DY) as usize;
    let x1 = (((cam.x + reach.x) / DX).ceil() as usize).min(COLS - stride);
    let bottom = (half.y + 154.) / zoom;
    let y1 = (((cam.y + bottom) / DY).ceil() as usize).min(ROWS - stride);
    let [sx, sy, sz, _] = d.light.direction;
    let bearing = 2. + sx / -sy * DY / DX;
    let a = (bearing as usize).min(3);
    let blend = bearing - a as f32;
    let altitude = sz / sx.hypot(sy);
    // A post is shared by up to four quads. Cache its six-bit sunlight
    // for this frame, retaining just the current and next rows.
    let sunlight = |i, sample: &mut u8| {
        if *sample != u8::MAX {
            return *sample;
        }
        let p = shade(posts, i);
        let horizon = p.horizon[a] * (1. - blend) + p.horizon[a + 1] * blend;
        let f = (0.5 + (altitude - horizon) * 1.65).clamp(0., 1.);
        let light = p.exposure * (0.16 + 0.84 * f * f * (3. - 2. * f));
        *sample = (light * 63.).round() as u8;
        *sample
    };
    let mut rows = [[u8::MAX; COLS]; 2];
    for (row, y) in (y0..y1).step_by(stride).enumerate() {
        let top = row % 2;
        let bottom = 1 - top;
        rows[bottom].fill(u8::MAX);
        for x in (x0..x1).step_by(stride) {
            let i = y * COLS + x;
            let indices = [i, i + stride, i + stride * COLS, i + stride * (COLS + 1)];
            let corners = indices.map(|j| &posts[j]);
            if corners.iter().all(|p| p.distance > 64.) {
                continue;
            }
            d.geo_cell(
                half + (point(i) - cam) * zoom,
                size,
                zoom,
                corners.map(|p| p.height),
                corners.map(|p| p.distance),
                [
                    sunlight(indices[0], &mut rows[top][x]),
                    sunlight(indices[1], &mut rows[top][x + stride]),
                    sunlight(indices[2], &mut rows[bottom][x]),
                    sunlight(indices[3], &mut rows[bottom][x + stride]),
                ],
            );
        }
    }
}

// Small rock groups use the actual distance field. Only render visible
// groups, and keep their wave phases tied to their position in the world.
pub fn rocks(d: &mut Draw, cam: V, zoom: f32, time: f32, solid: bool) {
    use crate::{island::rock, routes::Rng, terrain::Ridge};
    static GROUPS: OnceLock<Vec<(V, f32, Ridge)>> = OnceLock::new();
    let groups = GROUPS.get_or_init(|| {
        let mut out = Vec::new();
        let mut rng = Rng(371);
        for y in (1..ROWS - 1).step_by(9) {
            for x in (1..COLS - 1).step_by(10) {
                let index = y * COLS + x;
                if !(13. ..32.).contains(&grid()[index].distance) {
                    continue;
                }
                let p = point(index);
                let mut shape = Ridge::new(p);
                let r = 7. + 7. * rng.unit();
                rock(&mut shape, p, r, &mut rng);
                rock(&mut shape, p + v(0.9, 0.22) * r, r * 0.52, &mut rng);
                shape.casters.push((p, v(r, r * 0.7), r, Shadow::Tapered));
                out.push((p, r, shape));
            }
        }
        out
    });
    let half = d.size * 0.5;
    for (p, r, m) in groups {
        let offset = (*p - cam) * zoom;
        if (offset.abs() - half).max() > 80. * zoom {
            continue;
        }
        if solid {
            m.draw(d, cam, zoom);
        } else {
            m.shadows(d, cam, zoom);
            d.breaker(half + offset, r * zoom, time + p.x * 0.062 + p.y * 0.019);
        }
    }
}
#[derive(Default)]
pub struct Track {
    pub points: Vec<V>,
    pub next: usize,
    pub total: f32,
    pub open: bool,
}
impl Track {
    pub fn record(&mut self, last: V, p: V) {
        self.total += km(last, p);
        if self.points.last().is_none_or(|q| (*q - p).norm() > 38.) {
            if self.points.len() >= 3072 {
                self.points.drain(0..512);
            }
            self.points.push(p);
        }
    }

    // The young bird follows the coast. Advance past any skipped stops
    // without letting a detour or a storm rewind the guide.
    pub fn guide(&mut self, p: V, south: bool) {
        let end = if south { 0 } else { END };
        // Rejoin at the closest remaining landmark even across bends where
        // a shortcut never crosses the outgoing leg of a skipped stop.
        let remaining = self.next.min(end)..=self.next.max(end);
        let distance = |i| (p - stop(i)).norm_squared();
        self.next = remaining
            .min_by(|&a, &b| distance(a).total_cmp(&distance(b)))
            .unwrap();
        if self.next != end {
            let here = stop(self.next);
            let next = if south { self.next - 1 } else { self.next + 1 };
            let delta = p - here;
            if delta.norm_squared() <= 142. * 142. || delta.dot(&(stop(next) - here)) >= 0. {
                self.next = next;
            }
        }
    }
}

// The chart uses the same sampled elevations, shoreline and projection as
// live flight. Players can inspect the return leg without burning energy.
pub fn chart(d: &mut Draw, g: &crate::game::Game) {
    let s = d.size;
    use crate::{
        controls::{self, CREAM, GOLD},
        gpu::Face,
    };
    let stacked = s.y > s.x * 1.15;
    let space = if stacked {
        s - v(84., 446.)
    } else {
        s - v(456., 116.)
    };
    let ratio = (space.x / WIDTH).min(space.y / HEIGHT);
    let width = WIDTH * ratio;
    let height = HEIGHT * ratio;
    let center = if stacked {
        v(s.x * 0.5, (s.y - 380.) * 0.5)
    } else {
        v((s.x - 386.) * 0.5, s.y * 0.5)
    };
    let panel = if stacked {
        center + v(0., height * 0.5 + 210.)
    } else {
        center + v(width * 0.5 + 224., 0.)
    };
    let cam = v(WIDTH, HEIGHT) * 0.5 + (s * 0.5 - center) / ratio;
    let screen = |p: V| center + (p - v(WIDTH, HEIGHT) * 0.5) * ratio;
    d.light = crate::light::Light::sky(19., g.map.store);
    d.light.shop[2] = cam.x;
    d.light.shop[3] = cam.y;
    d.light.climate = [g.snow, ratio, 0., 0.];
    d.panel(s * 0.5, s, 0., 0x112f3c, 1.);
    d.panel(
        center,
        v(WIDTH, HEIGHT) * ratio + V::repeat(4.),
        3.,
        0x75bcba,
        1.,
    );
    d.panel(center, v(WIDTH, HEIGHT) * ratio, 0., 0x1a5267, 1.);
    surface(d, cam, ratio, true);
    d.ground_complete();
    for i in 1..=END {
        let a = screen(stop(i - 1));
        let b = screen(stop(i));
        if g.story.solo() {
            d.line(a, b, 5., 0x102532, 0.79);
            d.line(a, b, 2.6, 0xffcf77, 1.);
        } else {
            // Beyond the guided journey this is only a suggested coastal path.
            let n = ((b - a).norm() / 12.).ceil();
            for j in 0..n as usize {
                let start = a.lerp(&b, j as f32 / n);
                let end = a.lerp(&b, (j as f32 + 0.52) / n);
                d.line(start, end, 2.4, GOLD, 0.68);
            }
        }
    }
    for pts in g.track.points.windows(2) {
        d.line(screen(pts[0]), screen(pts[1]), 3.8, 0x88fcff, 0.92);
    }
    for (i, (name, _, _)) in STOPS.iter().enumerate() {
        let p = screen(stop(i));
        d.dot(p, 6., 0x102634, 1.);
        d.dot(p, 3.6, 0xffc45a, 1.);
        if [0, 1, 3, 5, 7, 8, 9, END].contains(&i) {
            let side = if i == END || i == 9 || i == 8 {
                -1.
            } else {
                1.
            };
            let k = (width / 520.).clamp(1., 1.55);
            let q = p + v(side * 79., if i == END { -9. } else { 0. }) * k;
            d.panel(q, v(131., 25.) * k, 9. * k, 0x112d38, 0.91);
            d.text(Face::Vanilla, name, q, v(121., 18.) * k, CREAM);
        }
    }
    let next = g.objective();
    let goal = screen(next.1);
    let player = screen(g.pos());
    if let Some(dir) = (goal - player)
        .try_normalize(55.)
        .filter(|_| g.direction_arrows())
    {
        controls::bearing(d, player + dir * 28., dir, 0.5);
    }
    // The open centre lets the player dot sit inside the destination ring.
    for i in 0..20 {
        let a = i as f32 * std::f32::consts::TAU / 20.;
        let q = goal + v(a.cos(), a.sin()) * 14.;
        d.dot(q, 4.1, 0x102634, 1.);
        d.dot(q, 2.6, GOLD, 1.);
    }
    d.dot(player, 12., 0xfffae8, 1.);
    d.dot(player, 8., 0x037981, 1.);
    let mint = 0xa4dcca;
    let size = if stacked {
        v(958., 312.)
    } else {
        v(350., 588.)
    };
    controls::plaque(d, panel, size, 32., mint);
    let coord = coordinates(g.pos());
    let loc = format!("{:.2} N    {:.2} E", coord.y, coord.x);
    let leg = format!("{:.1} km to target", km(g.pos(), next.1));
    let total = format!("{:.1} km travelled", g.track.total);
    let season = format!(
        "{}   /   Year {}   /   {}",
        g.season_name(),
        g.year,
        if g.story.active {
            g.story.stage().chapter().1
        } else {
            g.route().name
        }
    );
    let left = if stacked {
        panel - v(227., 0.)
    } else {
        panel - v(0., 143.)
    };
    let right = if stacked {
        panel + v(227., 0.)
    } else {
        panel + v(0., 96.)
    };
    let k = if stacked { 1.3 } else { 1. };
    for (p, dy, label, size, color) in [
        (left, -87., "East Asian Flyway", 30., CREAM),
        (left, -51., "Black-faced Spoonbill", 21., mint),
        (left, 2., season.as_str(), 21., CREAM),
        (left, 34., loc.as_str(), 19., mint),
        (right, -87., next.0, 26., GOLD),
        (right, -49., leg.as_str(), 23., CREAM),
        (right, -17., total.as_str(), 21., 0x88fcff),
    ] {
        d.text(
            Face::Vanilla,
            label,
            p + v(0., dy * k),
            v(308., size) * k,
            color,
        );
    }
    let route = if g.story.solo() { "Guide" } else { "Coast" };
    for (side, label, color) in [(-1., route, GOLD), (1., "Track", 0x88fcff)] {
        let p = left + v(side * 67., 82.) * k;
        d.line(p - v(48., 0.) * k, p - v(23., 0.) * k, 4. * k, color, 1.);
        d.label(label, p + v(21., 0.) * k, 21. * k, CREAM);
    }
    let axis = if stacked { v(0., 111.) } else { v(123., 0.) };
    let mid = if stacked { panel } else { panel - v(0., 26.) };
    d.line(mid - axis, mid + axis, 2., mint, 0.55);
    let resume = right + v(0., if stacked { 55. } else { 83. }) * k;
    controls::button(d, resume, v(203., 64.) * k, "Resume", true);
    if !stacked {
        let hint = if g.touch_controls {
            "Tap anywhere to resume"
        } else {
            "Tab or tap anywhere"
        };
        d.label(hint, resume + v(0., 61.), 19., mint);
    }
    d.label(
        "Terrain   /   Mapzen   USGS   NOAA",
        center + v(0., height * 0.5 + 25.),
        if stacked { 21. } else { 16. },
        mint,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_guide_rejoins_after_shortcuts_and_never_rewinds() {
        for (south, start, shortcut, onward, end) in
            [(false, 1, 7, 8, END), (true, END - 1, 2, 1, 0)]
        {
            let mut track = Track {
                next: start,
                ..Default::default()
            };
            track.guide(stop(shortcut), south);
            assert_eq!(track.next, onward);
            track.guide(stop(start), south);
            assert_eq!(track.next, onward);
            track.guide(stop(end), south);
            assert_eq!(track.next, end);
        }
    }

    #[test]
    fn shading_is_cached_and_finite_at_the_edges_and_along_the_route() {
        let posts = grid();
        for i in [0, COLS - 1, posts.len() - COLS, posts.len() - 1]
            .into_iter()
            .chain((0..=END).map(|j| at(stop(j))))
        {
            let lit = shade(posts, i);
            assert!(std::ptr::eq(lit, shade(posts, i)));
            assert!((0.15..=1.).contains(&lit.exposure));
            assert!(lit.horizon.iter().all(|s| s.is_finite() && *s >= 0.));
        }
    }
    #[test]
    fn projection_and_migration() {
        let lat = project(120., 30.);
        assert!((km(lat, project(120., 31.)) - 111.195).abs() < 0.01);
        assert!((km(lat, project(121., 30.)) - 96.30).abs() < 0.04);
        let mut total = 0.;
        for (i, &(_, x, y)) in STOPS.iter().enumerate() {
            assert!((coordinates(project(x, y)) - v(x, y)).norm() < 1e-4);
            assert!(land(stop(i)));
            if i > 0 {
                total += km(stop(i - 1), stop(i));
            }
        }
        println!("Nominal flight {total:.1} km");
        assert!((2200. ..3200.).contains(&total));
    }
    #[test]
    fn rescue_targets_are_dry() {
        for y in (30..HEIGHT as i32).step_by(147) {
            for x in (32..WIDTH as i32).step_by(159) {
                let p = v(x as f32, y as f32);
                let q = nearest(p);
                assert!(land(q), "{p:?} -> {q:?}");
                assert!(q.x >= 0. && q.x <= WIDTH && q.y >= 0. && q.y <= HEIGHT);
            }
        }
    }
}
