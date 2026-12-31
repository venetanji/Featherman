use crate::{
    audio::{Cue, Sound},
    flyway,
    routes::*,
    v, V,
};
use std::f32::consts::TAU;
pub const STEP: f64 = 1. / 120.;
pub const INCUBATION: f32 = 2.;
pub const DEALS: [(usize, usize); 3] = [(10, 1), (25, 3), (40, 5)];
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    Menu,
    Story,
    Arcade,
    Settings,
    Info,
    Fly,
    Pause,
    Shop,
    Won,
}
pub struct Hazard {
    pub pos: V,
    pub kind: usize,
    pub speed: f32,
    pub scale: f32,
}
impl Hazard {
    pub fn radius(&self) -> f32 {
        [170., 170., 300., 100., 200.][self.kind] * self.scale
    }
    fn impulse(&self, p: V, rng: &mut Rng) -> V {
        if self.kind == 1 || self.kind == 2 {
            let drift = v(self.speed.signum(), 0.);
            let outward = (p - self.pos).try_normalize(0.01).unwrap_or(drift);
            // Lightning drives birds out of the cell. A cyclone also carries
            // them around its eye, in the same direction as the cloud bands.
            return if self.kind == 1 {
                (outward + drift * 0.25).normalize() * (1120. * self.scale)
            } else {
                (outward * 0.8 + v(-outward.y, outward.x) * 0.6) * (940. * self.scale)
            };
        }
        v(rng.unit() * 2. - 1., rng.unit() * 2. - 1.) * if self.kind == 3 { 1000. } else { 1500. }
    }
}
pub struct Particle {
    pub pos: V,
    pub velocity: V,
    pub life: f32,
    pub tint: u32,
}
// Visual saturation is independent for each member of the formation.
pub fn wetness(wet: f32, pos: V, hazards: &[Hazard], dt: f32) -> f32 {
    let exposed = hazards
        .iter()
        .any(|h| h.kind <= 2 && (pos - h.pos).norm_squared() < h.radius().powi(2));
    (wet + dt * if exposed { 2.6 } else { -0.32 }).clamp(0., 1.)
}
pub struct Bird {
    facing: f32,
    last_facing: f32,
    pub wet: f32,
    pub p: V,
    pub last: V,
    pub velocity: V,
}
impl Bird {
    pub fn heading(&self, alpha: f32) -> f32 {
        self.last_facing + (self.facing - self.last_facing) * alpha
    }
    fn at(p: V) -> Self {
        Self {
            facing: 0.,
            last_facing: 0.,
            p,
            last: p,
            wet: 0.,
            velocity: V::zeros(),
        }
    }
    fn confine(&mut self, r: &Route) {
        for a in 0..2 {
            let limit = [r.w, r.h][a] - 15.;
            let x = self.p[a].clamp(15., limit);
            if x != self.p[a] {
                self.p[a] = x;
                self.velocity[a] = 0.;
            }
        }
    }
    fn turn(&mut self, dt: f32) {
        self.facing = flight_heading(self.facing, self.velocity, dt);
    }
}
pub fn flight_heading(facing: f32, velocity: V, dt: f32) -> f32 {
    if velocity.norm_squared() <= 16. * 16. {
        return facing;
    }
    let delta = velocity.x.atan2(-velocity.y) - facing;
    facing + (delta.sin().atan2(delta.cos()) * 12.).clamp(-7., 7.) * dt
}
// Alternating entries form two chains. Shorter links between the smaller
// followers keep the outer rows in view without locking the V to the camera.
fn wing_link(i: usize, angle: f32) -> V {
    let span: f32 = if i <= 2 { 100. } else { 64. };
    let side = if i <= 2 {
        48.
    } else {
        19. + 13. / (1. + 0.38 * (i.div_ceil(2) - 2) as f32)
    };
    let back = (span * span - side * side).sqrt();
    let (sin, cos) = angle.sin_cos();
    v(cos, sin) * if i.is_multiple_of(2) { side } else { -side } - v(sin, -cos) * back
}

pub struct Departing {
    pub bird: Bird,
    pub shore: V,
    pub fade: f32,
}
pub const LOW_ENERGY: f32 = 0.30;
const CRITICAL_ENERGY: f32 = 0.14;
// Roughly one resting bird beyond the wetland's actual edge, at every zoom.
const WETLAND_MARGIN: f32 = 74.;
#[derive(Clone, Copy)]
pub struct Warning {
    pub critical: bool,
    pub age: f32,
}
impl Warning {
    pub fn pulse(self) -> f32 {
        let peak = |t: f32| (1. - (self.age - t).abs() / 0.14).max(0.).powi(2);
        peak(0.045).max(peak(0.225) * 0.76)
    }
}
// The camera preference belongs to the session, including retries and new legs.
#[derive(Clone, Copy)]
pub struct FlightZoom {
    level: usize,
    scale: f32,
    manual: bool,
}
impl FlightZoom {
    const LEVELS: [(f32, &'static str); 3] = [(1., "1x"), (1.3, "1.3x"), (1.6, "1.6x")];

    fn new(touch: bool) -> Self {
        let level = usize::from(touch);
        Self {
            level,
            scale: Self::LEVELS[level].0,
            manual: false,
        }
    }
    pub fn touch_default(&mut self) {
        if !self.manual && self.level == 0 {
            *self = Self::new(true);
        }
    }
    pub fn cycle(&mut self) {
        self.manual = true;
        self.level = (self.level + 1) % Self::LEVELS.len();
    }
    pub fn label(&self) -> &'static str {
        Self::LEVELS[self.level].1
    }
    pub fn scale(&self) -> f32 {
        self.scale
    }
    pub fn animate(&mut self, dt: f32) {
        let target = Self::LEVELS[self.level].0;
        self.scale += (target - self.scale) * (1. - (-14. * dt).exp());
        if (target - self.scale).abs() < 0.001 {
            self.scale = target;
        }
    }
}

pub struct Game {
    pub story: crate::story::Story,
    pub track: flyway::Track,
    pub zoom: FlightZoom,
    pub touch_controls: bool,
    // Cosmetic feedback follows fixed-step events even between renders.
    pub meter: f32,
    pub previous_meter: f32,
    last_gain: f64,
    charge_started: f64,
    pub impulses: [f64; 3],
    pub coin_flights: Vec<(V, f64)>,
    pub recovery: Option<V>,
    pub sky_offset: f64,
    pub terrain: crate::terrain::Terrain,
    pub leaving: Vec<Departing>,
    pub landed_at: f64,
    pub launch: Option<(V, f64)>,
    pub last_beat: f64,
    pub soaring: bool,
    beat_rng: Rng,
    pub id: usize,
    pub mode: Mode,
    pub map: Map,
    pub birds: Vec<Bird>,
    pub hazards: Vec<Hazard>,
    pub particles: Vec<Particle>,
    pub angle: f32,
    pub last_angle: f32,
    pub resting: bool,
    pub energy: f32,
    pub warning: Option<Warning>,
    pub sticks: usize,
    pub coins: usize,
    pub feathers: usize,
    pub score: usize,
    pub hatch: Option<f32>,
    pub south: bool,
    pub snow: f32,
    pub last_snow: f32,
    pub year: usize,
    pub lesson: usize,
    pub time: f64,
    pub select: usize,
    pub sound: Sound,
    pub message: (&'static str, f32),
    pub guide: bool,
    pub classic: bool,
    pub hit: f32,
    pub tumble: f32,
    pub beats: usize,
    pub raining: bool,
    storm_rng: Rng,
    rng: Rng,
    fx: Rng,
    shark_timer: f32,
    shark_path: V,
    pub(crate) at_store: bool,
    flap: f32,
}
// Map y increases southward. Keep the winter refuge on the warm side.
pub(crate) const SUMMER: f32 = -420.;
const HAVEN: f32 = 290.;
impl Game {
    pub fn new(id: usize, seed: u64, sound: Sound) -> Self {
        let mut rng = Rng(seed);
        let map = Map::new(id, &mut rng);
        let r = &ROUTES[id];
        let start = if id == 0 {
            v(900., r.h - 550.)
        } else {
            flyway::nearest(map.store + v(-179., -48.))
        };
        // The tutorial finishes its lessons at the northern cliffs.
        let snow = if id == 0 { SUMMER } else { map.store.y - HAVEN };
        let mut hazards = Vec::new();
        let mut sizes = Rng(seed ^ 0xab346f);
        for (kind, count) in r.dangers.into_iter().enumerate() {
            let offset = sizes.unit();
            for i in 0..count {
                // Stratify within each family without changing route spawns.
                let size = (offset + i as f32 / count as f32).fract();
                hazards.push(Hazard {
                    scale: match kind {
                        0 => 0.76 + 0.5 * size,
                        1 => 0.68 + 0.72 * size,
                        2 => 0.68 + 0.54 * size,
                        _ => 1.,
                    },
                    pos: v(rng.unit() * r.w, 1100. + rng.unit() * (r.h - 2200.)),
                    speed: [60., 100., 145., 475., 340.][kind]
                        * if rng.unit() < 0.5 { 1. } else { -1. },
                    kind,
                });
            }
        }
        let touch_controls = cfg!(any(target_os = "ios", target_os = "android"));
        let mut g = Self {
            story: Default::default(),
            zoom: FlightZoom::new(touch_controls),
            touch_controls,
            track: flyway::Track {
                next: 1,
                points: vec![start],
                ..Default::default()
            },
            meter: 1.,
            previous_meter: 1.,
            last_gain: -1.,
            charge_started: -1.,
            impulses: [-1.; 3],
            coin_flights: Vec::new(),
            recovery: None,
            sky_offset: 0.,
            id,
            mode: Mode::Fly,
            landed_at: -1.,
            launch: None,
            last_beat: -1.,
            soaring: false,
            beat_rng: Rng(seed ^ 0x405),
            leaving: vec![],
            terrain: crate::terrain::Terrain::new(&map, r),
            map,
            birds: vec![Bird::at(start)],
            hazards,
            particles: vec![],
            angle: 0.,
            last_angle: 0.,
            resting: true,
            energy: 1.,
            warning: None,
            sticks: 0,
            coins: 10,
            feathers: 3,
            score: 0,
            hatch: None,
            south: false,
            snow,
            last_snow: snow,
            year: 1,
            lesson: if id == 0 { 0 } else { 4 },
            time: 0.,
            select: 0,
            sound,
            message: ("", 0.),
            guide: true,
            classic: false,
            hit: 0.,
            tumble: 0.,
            beats: 0,
            raining: false,
            storm_rng: Rng(seed ^ 716),
            rng,
            fx: Rng(seed ^ 1234),
            shark_timer: 0.,
            shark_path: V::zeros(),
            at_store: false,
            flap: 0.,
        };
        g.grow([0, 4, 6, 6][id]);
        g
    }
    pub fn pos(&self) -> V {
        self.birds[0].p
    }
    pub fn route(&self) -> &'static Route {
        &ROUTES[self.id]
    }
    pub(crate) fn grow(&mut self, n: usize) {
        for _ in 0..n {
            let i = self.birds.len();
            let anchor = self.birds[i.saturating_sub(2)].p;
            let mut b = Bird::at(anchor + wing_link(i, self.angle));
            b.facing = self.angle;
            b.last_facing = self.angle;
            b.confine(self.route());
            b.last = b.p;
            self.birds.push(b);
        }
    }
    fn update_flock(&mut self, dt: f32) {
        let r = self.route();
        let lead_v = self.birds[0].velocity;
        if self.resting {
            // bird.js relaxJoints. Paddling is a shared drift, not a turn.
            for b in &mut self.birds[1..] {
                b.velocity = lead_v;
                b.p += lead_v * dt;
                b.confine(r);
            }
            return;
        }

        // Cocos bird.js joinBird: unit masses, cp.DampedSpring(100, 6, 0.9).
        // Apply axial impulses both ways, keeping the pilot input-controlled.
        // Use pre-step positions since the leader already advanced in fly().
        for i in 1..self.birds.len() {
            let j = i.saturating_sub(2);
            let (before, after) = self.birds.split_at_mut(i);
            let parent = &mut before[j];
            let b = &mut after[0];
            let link = wing_link(i, parent.facing);
            let delta = b.last - parent.last;
            let distance = delta.norm();
            let axis = delta
                .try_normalize(0.001)
                .unwrap_or_else(|| link.normalize());
            let speed = (b.velocity - parent.velocity).dot(&axis);
            let stretch = distance - link.norm();
            // Catch a stretched link gradually when the inside wing brakes
            // on a hairpin. Leave slack and normal cruising springs alone.
            let excess = (stretch - 19.).max(0.);
            let tension = 6. * stretch
                + 0.9 * speed
                + excess * 95.
                + (excess / 20.).min(1.) * speed.max(0.) * 12.;
            let impulse = -axis * (tension * dt);
            b.velocity += impulse;
            if j != 0 {
                parent.velocity -= impulse;
            }
            // Each bird steers off the one ahead, with a shared drive from
            // the player's flaps. The outside wing can trail through a turn.
            let drive = parent.velocity.lerp(&lead_v, 0.30);
            b.velocity += ((drive - b.velocity) * 8.6 + (link - delta) * 19.) * dt;
        }
        for b in &mut self.birds[1..] {
            b.p += b.velocity * dt;
        }
        // Cocos circle bodies kept neighbours apart. Remove only closing
        // velocity at contact so crossing birds slide past one another.
        for i in 1..self.birds.len() {
            let (before, after) = self.birds.split_at_mut(i);
            let b = &mut after[0];
            for (j, other) in before.iter_mut().enumerate() {
                let gap = if j == 0 { 70. } else { 53. };
                let delta = b.p - other.p;
                if delta.norm_squared() >= gap * gap {
                    continue;
                }
                let axis = delta
                    .try_normalize(0.001)
                    .unwrap_or_else(|| wing_link(i, other.facing).normalize());
                let share = if j == 0 { 1. } else { 0.5 };
                let push = axis * ((gap - delta.norm()) * share);
                let stop = axis * ((other.velocity - b.velocity).dot(&axis).max(0.) * share);
                b.p += push;
                b.velocity += stop;
                if j != 0 {
                    other.p -= push;
                    other.velocity -= stop;
                }
            }
        }
        for b in &mut self.birds[1..] {
            b.confine(r);
            b.turn(dt);
        }
    }
    pub fn use_touch_controls(&mut self) {
        self.touch_controls = true;
        self.zoom.touch_default();
    }
    pub fn start(&mut self, id: usize) {
        let guide = self.guide;
        let classic = self.classic;
        let zoom = self.zoom;
        let touch_controls = self.touch_controls;
        let mut story = std::mem::take(&mut self.story);
        story.active = false;
        *self = Self::new(id, self.rng.0, self.sound.clone());
        self.story = story;
        self.guide = guide;
        self.classic = classic;
        self.zoom = zoom;
        self.touch_controls = touch_controls;
        self.sound.play(Cue::Land);
    }
    pub fn menu(&mut self) {
        // Back returns to the control that opened the screen.
        self.select = match self.mode {
            Mode::Settings => 3,
            Mode::Info => 4,
            Mode::Arcade => 1,
            _ if self.story.active => 0,
            Mode::Pause | Mode::Won if self.id == 0 => 2,
            _ => usize::from(self.id > 0),
        };
        self.story.active = false;
        self.story.reel = None;
        self.mode = Mode::Menu
    }
    pub const INFO_LINK: bool = cfg!(any(target_os = "ios", target_arch = "wasm32"));
    pub fn choices(&self) -> usize {
        match self.mode {
            Mode::Menu => 5,
            Mode::Story if self.story.reel.is_some() => 1,
            Mode::Story => 2,
            Mode::Shop => 4,
            Mode::Pause => 5,
            Mode::Arcade => 4,
            Mode::Settings => 3,
            Mode::Info => 1 + usize::from(Self::INFO_LINK),
            Mode::Won => 2,
            Mode::Fly => 0,
        }
    }
    pub fn back(&mut self) {
        match self.mode {
            Mode::Fly => {
                self.select = 0;
                self.mode = Mode::Pause
            }
            Mode::Pause | Mode::Shop => self.mode = Mode::Fly,
            _ => self.menu(),
        }
    }
    pub fn activate(&mut self) {
        match self.mode {
            Mode::Story => self.turn_page(),
            Mode::Menu => {
                match self.select {
                    0 => self.resume_story(),
                    1 => self.mode = Mode::Arcade,
                    2 => self.start(0),
                    3 => self.mode = Mode::Settings,
                    _ => self.mode = Mode::Info,
                }
                self.select = 0;
            }
            Mode::Arcade => {
                if self.select < 3 {
                    self.start(self.select + 1)
                } else {
                    self.menu()
                }
            }
            Mode::Info if self.select == 1 => {
                #[cfg(target_os = "ios")]
                {
                    unsafe extern "C" {
                        fn featherman_open_privacy();
                    }
                    // SAFETY: menu input runs on the main UIKit event loop.
                    unsafe { featherman_open_privacy() };
                }
                #[cfg(target_arch = "wasm32")]
                if let Some(window) = web_sys::window() {
                    let _ = window.open_with_url_and_target_and_features(
                        "../privacy/",
                        "_blank",
                        "noopener,noreferrer",
                    );
                }
            }
            Mode::Info => self.menu(),
            Mode::Settings => match self.select {
                0 => {
                    self.sound
                        .music
                        .fetch_xor(true, std::sync::atomic::Ordering::Relaxed);
                }
                1 => {
                    self.sound
                        .effects
                        .fetch_xor(true, std::sync::atomic::Ordering::Relaxed);
                }
                _ => self.menu(),
            },
            Mode::Fly => {
                if self.tumble <= 0. && self.recovery.is_none() {
                    self.land()
                }
            }
            Mode::Pause => match self.select {
                0 => self.back(),
                1 => self.retry(),
                3 => {
                    self.sound
                        .music
                        .fetch_xor(true, std::sync::atomic::Ordering::Relaxed);
                }
                4 => {
                    self.sound
                        .effects
                        .fetch_xor(true, std::sync::atomic::Ordering::Relaxed);
                }
                _ => self.menu(),
            },
            Mode::Shop => {
                if self.select == 0 {
                    self.back();
                    return;
                }
                let (cost, n) = DEALS[self.select - 1];
                if self.coins >= cost {
                    self.coins -= cost;
                    self.feathers += n;
                    self.sound.play(Cue::Coin)
                } else {
                    self.sound.play(Cue::Hit)
                }
            }
            Mode::Won => {
                if self.select == 1 {
                    self.menu()
                } else {
                    self.start((self.id + 1).min(3))
                }
            }
        }
    }
    fn lesson_area(&self) -> &Area {
        let name = ["tut1", "tut2", "tut3", "tut4"][self.lesson];
        self.map.areas.iter().find(|a| a.name == name).unwrap()
    }
    // Story reuses Arcade maps. Keep its compass independent of difficulty.
    pub fn direction_arrows(&self) -> bool {
        self.id == 0 || self.story.active
    }
    pub fn objective(&self) -> (&'static str, V) {
        let p = self.pos();
        if let Some(goal) = self.story_objective() {
            return goal;
        }
        if self.lesson < 4 {
            return (
                [
                    "Fly over the wetland",
                    "Fly over the mountain",
                    "Fly over the next wetland",
                    "Fly over the breeding grounds",
                ][self.lesson],
                self.lesson_area().pos,
            );
        }
        if self.south {
            return (
                if self.resting && self.on("store") {
                    "Rest here until spring"
                } else if self.id != 0 {
                    "Land at Deep Bay"
                } else {
                    "Land at the winter store"
                },
                self.map.store,
            );
        }
        // Point across the world to the bay. Only choose individual
        // pickups once the flock is close enough to forage there.
        if self.id != 0 {
            let bay = flyway::stop(flyway::END);
            if self.sticks == 3 {
                return ("Land at Gyeonggi Bay", bay);
            }
            if (p - bay).norm() > 650. {
                return ("Fly to Gyeonggi Bay", bay);
            }
        }
        if self.sticks < 3 {
            let target = self
                .map
                .items
                .iter()
                .filter(|i| i.art.starts_with("sticks") && i.cooldown <= 0.)
                .min_by_key(|i| (i.pos - p).norm_squared() as u32)
                .unwrap();
            ("Gather three sticks", target.pos)
        } else {
            let cliff = self
                .map
                .areas
                .iter()
                .filter(|a| a.kind == "cliff")
                .min_by_key(|a| (a.pos - p).norm_squared() as u32)
                .unwrap();
            ("Land on a cliff", cliff.pos)
        }
    }
    pub fn on(&self, kind: &str) -> bool {
        self.map
            .areas
            .iter()
            .any(|a| a.kind == kind && a.contains(self.pos()))
    }
    fn burst(&mut self, p: V, tint: u32, count: usize) {
        for _ in 0..count {
            let angle = self.fx.unit() * TAU;
            let velocity = v(angle.cos(), angle.sin()) * (30. + self.fx.unit() * 150.);
            self.particles.push(Particle {
                pos: p,
                velocity,
                life: 0.35 + self.fx.unit() * 0.55,
                tint,
            });
        }
    }
    fn advance_lesson(&mut self) -> bool {
        if self.lesson < 4
            && (self.lesson_area().contains(self.pos())
                || self.resting && self.flock_reaches_wetland(self.lesson_area()))
        {
            self.lesson += 1;
            self.message = (
                [
                    "Land at wetlands to recharge",
                    "A new bird joined you!",
                    "Food also restores energy",
                    "Fly over sticks to collect them",
                ][self.lesson - 1],
                2.2,
            );
            if self.lesson == 2 {
                self.grow(1);
                self.sound.play(Cue::Hatch)
            } else {
                self.sound.play(Cue::Coin);
            }
            self.burst(self.pos(), 0xffca53, 12);
            return true;
        }
        false
    }
    fn land(&mut self) {
        if self.hatch.is_some() || self.story.arriving() {
            return;
        }
        if !self.resting {
            self.landed_at = self.time;
            self.burst(
                self.pos(),
                if self.land_rate() > 0. {
                    0xffe591
                } else {
                    0xd1ffff
                },
                16,
            );
        }
        self.flap = 0.;
        self.soaring = false;
        self.resting = true;
        for b in &mut self.birds {
            b.velocity = V::zeros();
        }

        if self.story_landing() || self.advance_lesson() {
            return;
        }
        if self.on("store") {
            self.at_store = true;
            if self.birds.len() >= self.route().goal {
                self.mode = Mode::Won;
                self.select = 0;
                self.sound.play(Cue::Win);
                self.burst(self.pos(), 0xffdb72, 80);
                return;
            }
            self.mode = Mode::Shop;
            self.select = 0;
        } else if self.on("cliff") && !self.south && self.lesson >= 4 {
            if self.sticks == 3 {
                self.hatch = Some(0.);
                self.sound.play(Cue::Nest);
                return;
            }
            self.message = ("Collect three sticks first", 1.5);
        }
        self.sound.play(if self.land_rate() > 0. {
            Cue::Land
        } else {
            Cue::Water
        })
    }
    // The store pier and nesting ledges extend into the tidal cell. A
    // successful landing there is safe even on a low-resolution coastline.
    fn dry(&self, p: V) -> bool {
        flyway::land(p)
            || self
                .map
                .areas
                .iter()
                .any(|a| matches!(a.kind.as_str(), "store" | "cliff") && a.contains(p))
    }
    fn flock_reaches_wetland(&self, area: &Area) -> bool {
        area.kind == "wetland" && self.birds.iter().any(|b| area.near(b.p, WETLAND_MARGIN))
    }
    pub fn nearby_wetland(&self) -> Option<&Area> {
        self.map
            .areas
            .iter()
            .find(|a| self.flock_reaches_wetland(a))
    }
    pub fn land_rate(&self) -> f32 {
        let p = self.pos();
        // Wetlands straddle the waterline. Keep dry ground and each bird's
        // pose independent of whether the flock can rest together.
        let wetland = self.nearby_wetland().map_or(0., Area::recovery_rate);
        if self.id != 0 && !self.dry(p) {
            return wetland;
        }
        self.map
            .areas
            .iter()
            .filter(|a| !matches!(a.kind.as_str(), "ocean" | "wetland") && a.contains(p))
            .map(Area::recovery_rate)
            .fold(if self.id != 0 { 0.18 } else { 0. }, f32::max)
            .max(wetland)
    }
    // Select the pose per bird. Keep the swim animation until an exhausted
    // bird has actually reached its recovery point.
    pub fn floating(&self, p: V) -> bool {
        if self.id != 0 {
            return self.resting
                && !self.dry(p)
                && (self.recovery.is_some() || !flyway::in_wading_range(p));
        }
        self.resting
            && !self
                .map
                .areas
                .iter()
                .any(|a| a.kind != "ocean" && a.contains(p))
    }
    fn collect(&mut self) {
        let mut bursts = Vec::new();
        for it in &mut self.map.items {
            if it.cooldown > 0. {
                it.cooldown -= STEP as f32;
                continue;
            }
            if !self
                .birds
                .iter()
                .any(|b| (b.p - it.pos).norm_squared() < 74. * 74.)
            {
                continue;
            }
            let cue = match it.art {
                "gold" => {
                    self.coin_flights.push((it.pos, self.time));
                    self.coins += 1;
                    self.score += 10;
                    it.cooldown = f32::INFINITY;
                    Cue::Coin
                }
                "sticks1" | "sticks2" | "sticks3" => {
                    if self.lesson < 4 || self.south || self.sticks >= 3 {
                        continue;
                    }
                    self.sticks += 1;
                    self.score += 10;
                    it.cooldown = f32::INFINITY;
                    Cue::Food
                }
                _ => {
                    if it.art == "feather" {
                        self.feathers += 1
                    } else {
                        self.energy = (self.energy + 0.055).min(1.)
                    }
                    it.cooldown = 12.;
                    self.score += 50;
                    Cue::Food
                }
            };
            self.sound.play(cue);
            let tint = match it.art {
                "gold" => 0xffcc46,
                "feather" => 0xf4bcff,
                "fish" | "shrimp" | "crab" | "insect" => 0x98ffda,
                _ => 0xffda61,
            };
            bursts.push((it.pos, tint))
        }
        for (p, tint) in bursts {
            self.burst(p, tint, 22)
        }
    }
    pub fn season_name(&self) -> &'static str {
        if self.south {
            "Winter"
        } else if self.snow <= SUMMER {
            "Summer"
        } else {
            "Spring"
        }
    }
    fn season(&mut self, dt: f32) {
        let r = self.route();
        if !self.south {
            // A strong northbound thaw opens the route. Even a slow flock
            // can forage or wait out a storm without winter racing it north.
            self.snow = (self.snow - dt * r.winter * 2.25).max(SUMMER);
            return;
        }
        let refuge = self.map.store.y - HAVEN;
        let speed = if self.at_store { r.h * 0.4 } else { r.winter };
        self.snow = (self.snow + dt * speed).min(refuge);
        if self.at_store && self.snow >= refuge {
            self.year += 1;
            self.south = false;
            self.map.restock(self.id, &mut self.rng);
            self.message = ("Spring! Head north", 2.);
        }
    }
    pub fn approaching_storm(&self) -> Option<&Hazard> {
        if self.resting || self.hit > 0. {
            return None;
        }
        self.hazards
            .iter()
            .filter(|h| matches!(h.kind, 1 | 2))
            .find(|h| {
                let delta = h.pos - self.pos();
                let relative = self.birds[0].velocity - v(h.speed, 0.);
                let closest = delta.dot(&relative) / relative.norm_squared().max(1.);
                closest > 0. && (delta - relative * closest.min(1.35)).norm() < h.radius() + 30.
            })
    }
    fn dangers(&mut self, dt: f32) -> bool {
        let mut rain = false;
        let r = self.route();
        let p = self.pos();
        self.hit = (self.hit - dt).max(0.);
        if self.recovery.is_none()
            && self.resting
            && self.deep_water(p)
            && self.nearby_wetland().is_none()
        {
            if self.shark_timer == 0. {
                self.shark_path = self.shark_approach(p);
            }
            self.shark_timer += dt;
        } else {
            self.shark_timer = 0.;
        }
        let mut strike = None;
        for h in &mut self.hazards {
            let pad = h.radius().max(180.);
            h.pos.x = (h.pos.x + h.speed * dt + pad).rem_euclid(r.w + 2. * pad) - pad;
            let distance = (h.pos - p).norm();
            // Keep crossings on their seeded latitude so resting and
            // waiting out traffic are viable on long migrations.
            if distance < h.radius() {
                if h.kind == 0 {
                    rain = true
                } else if !self.resting {
                    strike = Some(&*h);
                }
            }
        }
        if self.hit <= 0. {
            if self.shark_timer > 3. {
                self.hit = 3.;
                self.energy -= 0.2;
                if self.birds.len() > 1 {
                    self.scatter();
                }
                self.sound.play(Cue::Hit);
                self.burst(p, 0xff7947, 30);
                self.message = ("Shark attack! Take off", 1.5);
            } else if let Some(h) = strike {
                let k = h.kind;
                // Cocos obstacle.js: storm, cyclone, aircraft and UFO each
                // have a distinct impulse and energy cost. Shields absorb cost.

                let cost = [0., 0.2, 0.3, 0., 0.4][k];
                let kick = h.impulse(p, &mut self.storm_rng);
                self.birds[0].velocity += kick;
                self.hit = 3.;
                self.tumble = 0.6;
                self.soaring = false;
                self.sound.play(Cue::Danger);
                self.burst(p, 0xffcf61, 38);
                if self.feathers > 0 && cost > 0. {
                    self.feathers -= 1;
                    self.message = ("A feather saved your energy", 1.5);
                } else {
                    self.energy -= cost;
                    self.message = (
                        [
                            "",
                            "Lightning strike!",
                            "Caught in a typhoon!",
                            "Plane strike!",
                            "UFO strike!",
                        ][k],
                        1.5,
                    );
                }
            }
        }
        rain
    }
    fn spin(&mut self, dt: f32) {
        let r = self.route();
        let b = &mut self.birds[0];
        b.velocity *= 0.7f32.powf(dt);
        b.p += b.velocity * dt;
        b.p.x = b.p.x.clamp(32., r.w - 32.);
        b.p.y = b.p.y.clamp(32., r.h - 32.);
        self.angle += TAU * 5. * dt;
        self.tumble -= dt;
        if self.tumble < 0.0001 {
            self.tumble = 0.;
            self.land();
        }
    }
    fn deep_water(&self, p: V) -> bool {
        if p.x < 0. || p.y < 0. || p.x > self.route().w || p.y > self.route().h {
            return false;
        }
        if self.id == 0 {
            // The painted tutorial has polygons but no bathymetry.
            return self
                .map
                .areas
                .iter()
                .all(|a| a.kind == "ocean" || !a.near(p, 150.));
        }
        flyway::deep_water(p)
    }
    fn shark_approach(&self, p: V) -> V {
        // Pick a clear approach once per encounter. Keep the shark off sandbars.
        let mut best = V::zeros();
        for i in 0..8 {
            let angle = i as f32 * TAU / 8.;
            let stride = v(angle.sin(), angle.cos()) * 6.;
            for step in 1..=46 {
                let offset = stride * step as f32;
                if !self.deep_water(p + offset) {
                    break;
                }
                if offset.norm_squared() > best.norm_squared() {
                    best = offset;
                }
                if step == 46 {
                    return best;
                }
            }
        }
        best
    }
    pub fn shark(&self) -> Option<V> {
        (self.shark_timer > 0.7)
            .then(|| self.pos() + self.shark_path * ((3. - self.shark_timer).max(0.) / 2.3))
    }
    // Project onto the nearest point of a real landing polygon, including
    // coast tiles whose TMX origin can be outside the playable map.
    pub fn nearest_shore(&self, p: V) -> V {
        if self.id != 0 {
            return if self.dry(p) { p } else { flyway::nearest(p) };
        }
        self.map
            .areas
            .iter()
            .filter(|a| a.kind != "ocean")
            .flat_map(|a| a.shore(p))
            .min_by(|a, b| (a - p).norm_squared().total_cmp(&(b - p).norm_squared()))
            .unwrap()
    }
    fn scatter(&mut self) {
        let bird = self.birds.pop().unwrap();
        let shore = self.nearest_shore(bird.p);
        self.leaving.push(Departing {
            bird,
            shore,
            fade: 1.,
        });
    }
    pub fn stop(&self, goal: V) -> Option<V> {
        let p = self.pos();
        let budget = self.energy * 2350.;
        self.map
            .areas
            .iter()
            .filter(|a| {
                matches!(
                    a.kind.as_str(),
                    "wetland" | "forest" | "mountain" | "city" | "store" | "cliff"
                ) && a.contains(a.pos)
            })
            .map(|a| a.pos)
            .min_by_key(|&q| {
                let d = (q - p).norm();
                ((q - goal).norm() + 0.55 * d + 4. * (d - budget).max(0.)) as u32
            })
    }
    fn fly(&mut self, dir: Option<V>, rain: bool, dt: f32) {
        let r = self.route();
        let cold = crate::terrain::frost(self.pos(), self.snow);
        let power = if self.lesson < 4 {
            30.
        } else {
            [35., 45., 55., 65.][self.id]
        };
        let limit = [250., 300., 400., 500.][self.id];
        let load = 1. + (self.birds.len().min(20) - 1) as f32 * 0.012;
        let lead = &mut self.birds[0];
        let speed = lead.velocity.norm();
        self.flap -= dt;
        self.soaring = dir.is_none();
        if let Some(aim) = dir {
            if self.flap <= 0. && speed < limit {
                // First Cocos build, bird.js receiveImpulse + speed-dependent cooldown.
                let impulse = power + speed / 3.;
                lead.velocity += aim * impulse;
                self.flap = dt + speed / (limit * 3.) * (0.8 + 0.4 * self.beat_rng.unit());
                // Sustained flight costs less than repeatedly launching.
                let cruise = if self.id != 0 && speed > limit * 0.62 {
                    0.73
                } else {
                    1.
                };
                self.energy -=
                    impulse * 0.005 * load / 8.8 * [1., 0.65, 0.72, 0.77][self.id] * cruise;
                if self.time - self.last_beat > 0.11 {
                    self.sound.play(Cue::Flap);
                }
                self.impulses[self.beats % 3] = self.time;
                self.beats += 1;
                self.last_beat = self.time;
            } else if speed > 0.01 {
                let side = v(-lead.velocity.y, lead.velocity.x) / speed;
                let turn = aim.dot(&side);
                // Break a perfectly head-on reversal out of the zero projection.
                let steer = if turn.abs() < 0.01 && aim.dot(&lead.velocity) < 0. {
                    1.
                } else {
                    turn
                };
                lead.velocity =
                    (lead.velocity + side * steer * (20. * 60. * dt)).cap_magnitude(speed);
            }
        } else if speed < 130. && self.time - self.last_beat > 0.30 {
            self.land();
            return;
        }
        let damping = if rain { 0.55 } else { 0.70 - 0.13 * cold };
        lead.velocity *= damping.powf(dt);
        if speed > 2. {
            let delta = lead.velocity.x.atan2(-lead.velocity.y) - self.angle;
            self.angle += delta.sin().atan2(delta.cos()) * (dt * 13.);
        }
        lead.p += lead.velocity * dt;
        for axis in 0..2 {
            let x = lead.p[axis].clamp(32., [r.w, r.h][axis] - 32.);
            if x != lead.p[axis] {
                lead.velocity[axis] = 0.;
                lead.p[axis] = x;
            }
        }
        let exposure = if rain { 0.022 } else { 0.021 * cold };
        self.energy -= dt * load * (0.009 + exposure);
        if self.fx.unit() < 0.32 {
            self.particles.push(Particle {
                pos: lead.p + v(self.fx.unit() * 64. - 32., 0.),
                velocity: lead.velocity * (-0.15),
                life: 0.38,
                tint: 0xf2ffff,
            })
        }
    }
    // Track real gains rather than the smoothed meter, which can still be
    // falling during the first frames after a hard landing.
    fn record_charge(&mut self, before: f32) {
        if self.energy > before {
            if self.time - self.last_gain > 2. * STEP {
                self.charge_started = self.time;
            }
            self.last_gain = self.time;
        } else if self.last_beat == self.time || self.hit == 3. {
            // A new flap or impact takes visual priority over the afterglow.
            self.last_gain = -1.;
        }
    }
    // Only the practice flight and solo journey teach the link between
    // the meter and the wings. This is independent of the current flock size.
    pub fn wing_hints(&self) -> bool {
        self.guide && (self.id == 0 || self.story.solo())
    }
    pub fn charge_age(&self, t: f64) -> f32 {
        (t - self.charge_started).max(0.) as f32
    }
    pub fn charge_spark(&self, t: f64) -> Option<(f32, f32)> {
        // Alternating wings send a spark every beat, only for beats that
        // started before the last real gain. A spark in transit finishes.
        const BEAT: f64 = 0.61;
        let age = (t - self.charge_started).max(0.);
        let beat = (age / BEAT).floor();
        let phase = (age - beat * BEAT) / 0.45;
        let side = if beat % 2. == 0. { -1. } else { 1. };
        (phase < 1. && self.charge_started + beat * BEAT <= self.last_gain)
            .then_some((phase as f32, side))
    }
    pub fn charge_glow(&self, t: f64) -> f32 {
        // A brief afterglow lets the fill catch up after the last gain.
        let fade = ((t - self.last_gain - 0.08) / 0.38).clamp(0., 1.) as f32;
        1. - fade * fade * (3. - 2. * fade)
    }
    fn energy_warning(&mut self, dt: f32) {
        if self.warning.is_none() && self.energy >= LOW_ENERGY {
            return;
        }
        let safe = self.resting && self.land_rate() > 0.;
        if self.mode != Mode::Fly || self.energy >= LOW_ENERGY || safe || self.recovery.is_some() {
            if self.warning.take().is_some() && safe && self.mode == Mode::Fly {
                self.sound.play(Cue::Recovered);
            }
            return;
        }
        let critical = self.energy <= CRITICAL_ENERGY;
        let interval = 0.68 + 0.95 * (self.energy / LOW_ENERGY).clamp(0., 1.);
        if let Some(warning) = &mut self.warning {
            warning.age += dt;
            let escalate = critical && !warning.critical;
            warning.critical = critical;
            if warning.age < interval && !escalate {
                return;
            }
        }
        self.warning = Some(Warning { critical, age: 0. });
        self.sound
            .play(if critical { Cue::Critical } else { Cue::Low });
    }
    pub fn tick(&mut self, input: V, held: bool) {
        if self.mode == Mode::Story {
            self.story.age += STEP as f32;
            return;
        }
        if self.mode != Mode::Fly || self.track.open {
            return;
        }
        self.last_snow = self.snow;
        let before = self.energy;
        self.previous_meter = self.meter;
        self.meter += (self.energy.clamp(0., 1.) - self.meter) * (1. - (-STEP as f32 * 10.).exp());
        self.coin_flights.retain(|(_, t)| self.time - *t < 0.72);
        self.last_angle = self.angle;
        self.time += STEP;
        let dt = STEP as f32;
        for b in &mut self.birds {
            b.last_facing = b.facing;
            b.last = b.p
        }
        for a in &mut self.particles {
            a.life -= dt;
            a.pos += a.velocity * dt;
            a.velocity *= 0.98;
        }
        self.particles.retain(|a| a.life > 0.);
        if self.story.arriving() {
            self.finish_arrival(dt);
            return;
        }
        self.leaving.retain_mut(|out| {
            let b = &mut out.bird;
            b.last = b.p;
            let delta = out.shore - b.p;
            if delta.norm() <= 3. {
                out.fade -= dt * 3.;
                return out.fade > 0.;
            }
            b.velocity = delta.normalize() * 295.;
            b.p += b.velocity * dt;
            true
        });
        self.message.1 -= dt;
        if let Some(t) = self.hatch.as_mut() {
            self.energy = (self.energy + 0.45 * dt).min(1.);
            if held {
                *t += dt
            }
            if *t >= INCUBATION {
                let r = self.route();
                self.grow(r.brood);
                self.sticks = 0;
                self.south = true;
                self.hatch = None;
                self.score += 100 * r.brood;
                self.burst(self.pos(), 0xffca53, 54);
                self.message = ("New chicks! Fly south", 2.);
                if self.story.active && self.birds.len() >= crate::story::KEEP {
                    self.milestone(crate::story::Stage::Home);
                } else {
                    self.sound.play(Cue::Hatch);
                }
            }
            self.record_charge(before);
            self.energy_warning(dt);
            return;
        }
        let dir = if self.recovery.is_some() {
            None
        } else {
            input.try_normalize(0.1)
        };
        if dir.is_some() {
            if self.resting && self.story.active {
                self.story.lifted_at = Some(self.time);
            }
            if self.resting && (self.floating(self.pos()) || self.land_rate() == 0.) {
                self.launch = Some((self.pos(), self.time));
            }
            self.resting = false;
            self.at_store = false;
        }
        self.season(dt);
        self.raining = self.dangers(dt);
        for b in &mut self.birds {
            b.wet = wetness(b.wet, b.p, &self.hazards, dt);
        }
        if let Some(target) = self.recovery {
            let delta = target - self.pos();
            if delta.norm() > 0.01 {
                let paddle = delta.cap_magnitude(106. * dt);
                self.birds[0].p += paddle;
                self.birds[0].velocity = paddle / dt;
                self.angle = delta.x.atan2(-delta.y);
            } else {
                self.birds[0].velocity = V::zeros();
                self.energy = (self.energy + self.land_rate() * dt).min(1.);
                if self.energy >= LOW_ENERGY {
                    self.recovery = None;
                    self.sound.play(Cue::Recovered);
                    self.message = ("Ready to fly", 1.5);
                    if self.story.active
                        && self.story.stage() == crate::story::Stage::Legacy
                        && self.birds.len() == 1
                    {
                        self.grow(1);
                        self.message = ("Your companion caught up", 2.);
                    }
                }
            }
        } else if self.tumble > 0. {
            self.spin(dt);
        } else if self.resting {
            self.energy = (self.energy + self.land_rate() * dt).min(1.);
        } else {
            self.fly(dir, self.raining, dt);
        }
        // The leader's tumble is a visual spin, not a steering command.
        if self.tumble > 0. {
            self.birds[0].turn(dt);
        } else {
            self.birds[0].facing = self.angle;
        }
        self.update_flock(dt);
        if self.id != 0 {
            self.track.record(self.birds[0].last, self.pos());
            if self.story.solo() {
                self.track.guide(self.pos(), self.south);
            }
        } else if !self.resting && self.tumble <= 0. {
            self.advance_lesson();
        }
        self.collect();
        let exhausted = self.energy <= 0. && self.recovery.is_none() && self.mode == Mode::Fly;
        if exhausted && self.nearby_wetland().is_some() {
            // Count the last flap as a normal landing, including Story goals.
            // Hold position until there is enough energy to take off again.
            self.energy = 0.;
            self.tumble = 0.;
            self.land();
            self.recovery = Some(self.pos());
        } else if exhausted {
            let p = self.pos();
            let shore = self.nearest_shore(p);
            let swim = (shore - p).norm() > 0.01;
            self.energy = 0.;
            self.resting = true;
            self.soaring = false;
            self.flap = 0.;
            self.tumble = 0.;
            self.shark_timer = 0.;
            self.landed_at = self.time;
            self.birds[0].velocity = V::zeros();
            self.recovery = Some(shore);
            self.burst(p, if swim { 0xb0faff } else { 0xffda85 }, 24);
            self.sound.play(if swim { Cue::Water } else { Cue::Land });
            if self.birds.len() > 1 {
                self.scatter();
                self.message = ("A tired bird left for land", 2.);
            } else if self.feathers > 0 {
                self.feathers -= 1;
                self.energy = 1.;
                if !swim {
                    self.recovery = None;
                }
                self.message = ("A feather restored your energy", 2.);
                self.burst(p, 0xffe9fa, 36);
                self.sound.play(Cue::Food);
            }
        }
        if self.story.solo() {
            self.update_escort(dt);
        }
        self.record_charge(before);
        self.energy_warning(dt);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flight_zoom_follows_touch_until_the_player_chooses_a_view() {
        let mut g = Game::new(0, 745, Sound::new());
        assert_eq!(g.zoom.scale(), 1.);
        g.use_touch_controls();
        assert_eq!(g.zoom.scale(), 1.3);
        g.zoom.cycle();
        g.zoom.animate(1. / 60.);
        assert!(g.zoom.scale() > 1.3 && g.zoom.scale() < 1.6);
        for _ in 0..60 {
            g.zoom.animate(1. / 60.);
        }
        assert_eq!(g.zoom.scale(), 1.6);
        g.start(1);
        assert!(g.touch_controls);
        assert_eq!(g.zoom.label(), "1.6x");
        g.zoom.cycle();
        g.use_touch_controls();
        g.retry();
        assert!(g.touch_controls);
        g.zoom.animate(1.);
        assert_eq!(g.zoom.scale(), 1.);
        assert_eq!(g.zoom.label(), "1x");
    }

    #[test]
    fn camera_preferences_leave_the_migration_unchanged() {
        let mut wide = Game::new(2, 745, Sound::new());
        let mut close = Game::new(2, 745, Sound::new());
        close.zoom.touch_default();
        for i in 0..360 {
            if i % 77 == 0 {
                close.zoom.cycle();
            }
            close.zoom.animate(STEP as f32);
            for g in [&mut wide, &mut close] {
                g.tick(v(0.5, -1.), false);
            }
            assert_eq!(wide.pos(), close.pos());
            assert_eq!(wide.energy, close.energy);
            assert_eq!(wide.objective(), close.objective());
        }
    }

    #[test]
    fn tutorial_flyovers_count_once_without_landing() {
        let mut g = Game::new(0, 745, Sound::new());
        g.hazards.clear();
        let initial = g.birds.len();
        for lesson in 1..=4 {
            g.birds[0].p = g.lesson_area().pos;
            for _ in 0..2 {
                g.tick(v(0., -1.), false);
                assert!(!g.resting);
                assert_eq!(g.lesson, lesson);
            }
        }
        assert_eq!(g.birds.len(), initial + 1);
    }

    #[test]
    fn arrows_follow_the_game_mode_even_on_shared_maps() {
        let mut g = Game::new(0, 745, Sound::new());
        assert!(g.direction_arrows());
        for id in 1..=3 {
            g.start(id);
            assert!(!g.direction_arrows());
            g.guide = false;
            assert!(!g.direction_arrows());
            g.guide = true;
            g.story.active = true;
            assert!(g.direction_arrows());
        }
    }

    #[test]
    fn arcade_keeps_the_destination_on_any_route() {
        for id in 1..=3 {
            let mut g = Game::new(id, 745, Sound::new());
            for i in [0, 7, 2, 9] {
                g.birds[0].p = flyway::stop(i);
                g.south = false;
                assert_eq!(g.objective().1, flyway::stop(flyway::END));
                g.south = true;
                assert_eq!(g.objective().1, g.map.store);
            }
        }
    }

    #[test]
    fn turns_travel_down_a_compact_flock() {
        let mut g = Game::new(3, 745, Sound::new());
        g.hazards.clear();
        g.map.items.clear();
        g.birds.truncate(1);
        g.birds[0] = Bird::at(v(3700., 6200.));
        g.grow(19);
        let width = |g: &Game| {
            let xs = g.birds.iter().map(|b| b.p.x);
            xs.clone().fold(f32::MIN, f32::max) - xs.fold(f32::MAX, f32::min)
        };
        let mut lag = 0_f32;
        let mut max_link = 0_f32;
        let mut min_gap = f32::MAX;
        let mut max_speed = 0_f32;
        for tick in 0..1320 {
            let aim = match tick {
                0..240 => v(0., -1.),
                240..360 => v(1., 0.),
                360..600 => v(-1., 0.),
                _ => v(0., 1.),
            };
            g.energy = 1.;
            g.tick(aim, false);
            assert!(!g.resting);
            if tick == 239 {
                assert!(width(&g) < 570.);
            }
            if (240..360).contains(&tick) {
                lag = lag.max(g.birds[1].facing - g.birds[19].facing);
            }
            for (i, b) in g.birds.iter().enumerate().skip(1) {
                assert!((b.facing - b.last_facing).abs() <= 7.01 * STEP as f32);
                max_link = max_link.max((b.p - g.birds[i.saturating_sub(2)].p).norm());
                max_speed = max_speed.max(b.velocity.norm());
                for c in &g.birds[..i] {
                    min_gap = min_gap.min((b.p - c.p).norm());
                }
            }
        }
        assert!(lag > 0.12, "turn should reach the tip last");
        assert!(max_link < 185. && min_gap > 43. && max_speed < 1000.);
        assert!(width(&g) < 570.);
        for (i, b) in g.birds.iter().enumerate().skip(1) {
            let delta = b.p - g.birds[i.saturating_sub(2)].p;
            assert!(
                delta.y < 0. && (delta.x > 0.) == (i % 2 == 1),
                "lost the V on the return leg"
            );
        }
    }
    #[test]
    fn grounded_links_relax_and_do_not_pivot_with_the_leader() {
        let mut g = Game::new(2, 745, Sound::new());
        g.hazards.clear();
        g.map.items.clear();
        g.birds[1].p += v(-20., 20.);
        let feet = g.birds[1].p;
        g.angle = 2.;
        for _ in 0..90 {
            g.tick(V::zeros(), false);
        }
        assert_eq!(g.birds[1].p, feet);
        assert_eq!(g.birds[1].velocity, V::zeros());
        g.tick(v(1., 0.), false);
        assert!(g.birds[1].velocity.norm() > 0.);
    }
    #[test]
    fn warmth_leads_the_flock_until_hatching() {
        for id in 1..=3 {
            let mut g = Game::new(id, 745, Sound::new());
            let first = g.snow;
            assert_eq!(crate::terrain::frost(g.pos(), first), 0.);
            assert_eq!(crate::terrain::frost(flyway::stop(flyway::END), first), 1.);
            g.season(1.);
            assert!(g.snow < first);
            g.season(3600.);
            assert_eq!(g.season_name(), "Summer");
            assert_eq!(g.year, 1);
            g.hatch = Some(INCUBATION);
            g.tick(V::zeros(), true);
            assert!(g.south);
            g.season(1.);
            assert!(g.snow > SUMMER);
            g.season(3600.);
            assert_eq!(g.year, 1);
            assert_eq!(g.snow, first);
            g.at_store = true;
            g.season(0.01);
            assert_eq!(g.year, 2);
            assert!(!g.south);
            g.season(1.);
            assert!(g.snow < first);
        }
    }
    // Fly every route with normal inputs, including detours, rests and hatching.
    fn pilot_leg(game: &mut Game) -> usize {
        let r = game.route();
        let mut returns = 0;
        let mut via: Option<V> = None;
        for frame in 0..(120 * 1800) {
            match game.mode {
                Mode::Won | Mode::Story => break,
                Mode::Shop => {
                    returns += 1;
                    while game.coins >= 10 {
                        game.select = if game.coins >= 40 {
                            3
                        } else if game.coins >= 25 {
                            2
                        } else {
                            1
                        };
                        game.activate();
                    }
                    game.select = 0;
                    game.activate();
                    continue;
                }
                Mode::Fly => (),
                m => panic!(
                    "{} {m:?} after {frame} ticks, {returns} returns, year {}, {:?}, {:?}",
                    r.name,
                    game.year,
                    game.pos(),
                    game.objective()
                ),
            }
            if game.story.arriving()
                || game.tumble > 0.
                || game.hatch.is_some()
                || game.at_store && game.south
            {
                game.tick(V::zeros(), true);
                continue;
            }
            let (objective, target) = game.objective();
            if via.is_none()
                && !game.resting
                && game.energy < 0.54
                && (target - game.pos()).norm() > game.energy * 1700.
                && game.land_rate() == 0.
            {
                via = game.stop(target).filter(|q| {
                    (*q - game.pos()).norm() < 1350.
                        && (*q - game.pos()).norm() > 70.
                        && (*q - target).norm() > 150.
                        && (*q - target).norm() < (game.pos() - target).norm() - 100.
                });
            }
            if via.is_some_and(|q| (q - game.pos()).norm() < 45. || game.land_rate() > 0.) {
                via = None;
                if game.land_rate() > 0. {
                    game.activate();
                    continue;
                }
            }
            let d = via.unwrap_or(target) - game.pos();
            if d.norm() < 28. && !objective.starts_with("Gather") {
                game.activate();
            } else {
                // Stop at islands en route when running low.
                if game.energy < 0.64
                    && !game.resting
                    && game.land_rate() >= 0.12
                    && !game.on("store")
                {
                    game.activate()
                }
                if game.resting && game.energy < 0.98 && game.land_rate() > 0. {
                    game.tick(V::zeros(), false)
                } else {
                    // Brake before doubling back for a missed pickup.
                    if game.birds[0].velocity.dot(&d) < 0. && game.birds[0].velocity.norm() > 220. {
                        game.activate();
                    } else {
                        let mut aim = (d / 72.).cap_magnitude(1.);
                        let v0 = game.birds[0].velocity;
                        for h in &game.hazards {
                            if h.kind == 0 {
                                continue;
                            }
                            let q = h.pos - game.pos();
                            let rel = v0 - v(h.speed, 0.);
                            let t = q.dot(&rel) / (rel.norm_squared() + 1.);
                            if !(0.0..1.25).contains(&t) {
                                continue;
                            }
                            let near = q - rel * t;
                            if near.norm() < h.radius() + 90. && q.norm() < d.norm() + 130. {
                                let turn = v(-aim.y, aim.x);
                                aim = aim * 0.22 - turn * turn.dot(&near).signum();
                            }
                        }
                        game.tick(aim, false)
                    }
                }
            }
        }

        returns
    }

    #[test]
    fn story_round_trip_and_succession() {
        use crate::story::Stage::*;
        for seed in [745, 16, 6108] {
            let mut game = Game::new(0, seed, Sound::new());
            game.menu();
            game.activate();
            for stage in [First, Return, Gift, Lead, Home, Legacy, Ending] {
                assert_eq!((game.mode, game.story.stage()), (Mode::Story, stage));
                let count = game.story.pages().len();
                for i in 0..count {
                    assert_eq!(game.story.page, i);
                    game.activate();
                }
                if stage == Gift || stage == Ending {
                    continue;
                }
                assert_eq!(game.mode, Mode::Fly);
                assert_eq!(game.south, matches!(stage, Return | Home));
                let n = game.birds.len();
                if matches!(stage, First | Return) {
                    assert_eq!(n, 1);
                }
                if stage == Lead {
                    assert_eq!(n, 7);
                }
                if stage == Legacy {
                    assert_eq!(n, 2);
                }
                game.back();
                game.select = 1;
                game.activate();
                assert!(game.story.active);
                assert_eq!(game.birds.len(), n);
                pilot_leg(&mut game);
                println!(
                    "{seed} {stage:?} {:.1} km, {} birds, {:?}",
                    game.track.total,
                    game.birds.len(),
                    game.objective().0
                );
                assert_eq!(
                    game.mode,
                    Mode::Story,
                    "{stage:?} {:?} {:?}",
                    game.pos(),
                    game.objective()
                );
                assert!(game.track.total > 250.);
            }
            assert_eq!(game.mode, Mode::Menu);
            game.activate();
            assert_eq!(game.story.stage(), First);
            game.back();
            game.select = 2;
            game.activate();
            assert!(!game.story.active && game.id == 0);
        }
    }

    #[test]
    fn migrations() {
        for seed in [745, 16, 6108] {
            for id in 0..4 {
                let mut game = Game::new(id, seed, Sound::new());
                let r = game.route();
                assert_eq!(game.birds.len(), [1, 5, 7, 7][id]);
                assert!(game
                    .map
                    .areas
                    .iter()
                    .filter(|a| a.kind == "cliff")
                    .all(|a| a.contains(a.pos)));
                let returns = pilot_leg(&mut game);
                println!(
                    "{} {:.1}s {} birds {} returns",
                    r.name,
                    game.time,
                    game.birds.len(),
                    returns + 1
                );
                assert_eq!(
                    game.mode,
                    Mode::Won,
                    "{:?} {:?} {:?}",
                    game.objective(),
                    game.pos(),
                    game.hatch
                );
                assert!(game.birds.len() >= r.goal && game.on("store"));
            }
        }
    }
    #[test]
    fn pause_shop_and_exhaustion() {
        let mut g = Game::new(0, 3, Sound::new());
        g.back();
        g.tick(v(0., -1.), true);
        assert_eq!(g.time, 0.);
        g.back();
        g.mode = Mode::Shop;
        g.select = 1;
        g.activate();
        g.activate();
        assert_eq!((g.coins, g.feathers), (0, 4));
        g.back();
        g.energy = 0.;
        g.tick(v(0., -1.), false);
        assert_eq!((g.energy, g.feathers), (1., 3));
        g.energy = 0.;
        g.feathers = 0;
        g.tick(v(0., -1.), false);
        assert_eq!(g.mode, Mode::Fly);
        assert!(g.resting && g.recovery.is_some());
        for _ in 0..160 {
            g.tick(V::zeros(), false);
        }
        assert!(g.energy >= LOW_ENERGY && g.recovery.is_none());
    }
    #[test]
    fn a_wingtip_at_the_wetland_shelters_the_whole_flock() {
        for id in 1..=3 {
            let mut g = Game::new(id, 745, Sound::new());
            g.hazards.clear();
            g.map.items.clear();
            let site = flyway::stop(1);
            let offshore = (0..36)
                .map(|i| {
                    let (s, c) = (i as f32 * TAU / 36.).sin_cos();
                    site + v(c, s) * 320.
                })
                .find(|&p| g.deep_water(p))
                .expect("deep water off Shantou");
            for b in &mut g.birds {
                *b = Bird::at(offshore);
            }
            g.energy = 0.08;
            g.resting = false;
            assert_eq!(g.land_rate(), 0.);
            // Only the trailing bird is close, 58 units past the 82-unit shore.
            g.birds.last_mut().unwrap().p = site + (offshore - site).normalize() * 140.;
            assert_eq!(g.land_rate(), 0.4);
            g.activate();
            let flock = g.birds.len();
            g.tick(V::zeros(), false);
            assert!(g.resting && g.floating(g.pos()));
            assert!(g.energy > 0.08 && g.charge_glow(g.time) > 0.);
            assert!(g.warning.is_none());
            for _ in 0..480 {
                g.tick(V::zeros(), false);
                assert!(g.shark().is_none());
            }
            assert_eq!((g.energy, g.birds.len(), g.pos()), (1., flock, offshore));
        }
    }

    #[test]
    fn the_last_flap_at_a_wetland_costs_no_bird_or_feather() {
        for count in [1, 2] {
            let mut g = Game::new(1, 745, Sound::new());
            g.hazards.clear();
            g.map.items.clear();
            g.birds.truncate(count);
            let site = flyway::stop(1);
            for (i, b) in g.birds.iter_mut().rev().enumerate() {
                *b = Bird::at(site + v(0.8, 0.6) * (140. + i as f32 * 100.));
                assert!(!flyway::land(b.p));
            }
            let feathers = g.feathers;
            g.energy = 0.001;
            g.tick(v(1., 0.), false);
            let landed = g.pos();
            assert!(g.resting);
            for _ in 0..120 {
                g.tick(V::zeros(), false);
            }
            assert_eq!(
                (g.birds.len(), g.feathers, g.pos()),
                (count, feathers, landed)
            );
            assert!(g.recovery.is_none() && g.energy >= LOW_ENERGY && g.energy < 0.5);
        }
    }

    #[test]
    fn tutorial_wetland_accepts_a_water_landing_just_outside_the_polygon() {
        let mut g = Game::new(0, 745, Sound::new());
        g.hazards.clear();
        g.map.items.clear();
        let edge = g.lesson_area().shore(v(1300., 2980.)).next().unwrap();
        g.birds[0] = Bird::at(edge + v(50., 0.));
        assert!(!g.on("wetland"));
        g.energy = 0.1;
        g.resting = false;
        g.activate();
        g.tick(V::zeros(), false);
        assert!(g.energy > 0.1 && g.floating(g.pos()));
        assert_eq!(g.lesson, 1);
    }

    #[test]
    fn exhausted_flock_swims_and_recovers_without_input_or_feathers() {
        for id in 0..4 {
            let mut g = Game::new(id, 745, Sound::new());
            g.hazards.clear();
            g.map.items.clear();
            g.birds.truncate(1);
            let p = if id == 0 {
                v(1070., 2400.)
            } else {
                flyway::project(124., 34.)
            };
            g.birds[0] = Bird::at(p);
            g.resting = false;
            g.energy = 0.0001;
            g.feathers = 0;
            g.tick(v(1., 0.), false);
            let target = g.recovery.unwrap();
            assert!(g.resting && g.floating(g.pos()));
            assert!(g.meter > g.energy);
            assert!((target - g.pos()).norm() > 10.);
            for _ in 0..4800 {
                g.tick(v(1., 0.), false);
                assert_eq!(g.mode, Mode::Fly);
                assert!(g.shark().is_none());
                if g.recovery.is_none() {
                    break;
                }
                assert!(g.resting);
            }
            assert!(g.recovery.is_none() && g.energy >= LOW_ENERGY);
            assert!(!g.floating(g.pos()));
            assert!((g.pos() - target).norm() < 0.02);
            g.tick(v(1., 0.), false);
            assert!(!g.resting);
        }
    }
    #[test]
    fn map_pauses_flight_and_feedback() {
        let mut g = Game::new(1, 745, Sound::new());
        g.map.items.push(Pickup {
            pos: g.pos(),
            art: "gold",
            cooldown: 0.,
        });
        g.tick(v(0., -1.), false);
        assert!(g.impulses.contains(&g.time));
        assert_eq!(g.coins, 11);
        assert_eq!(g.coin_flights.len(), 1);
        let state = (g.time, g.pos(), g.energy, g.track.total);
        g.track.open = true;
        for _ in 0..120 {
            g.tick(v(0., -1.), false);
        }
        assert_eq!(state, (g.time, g.pos(), g.energy, g.track.total));
        g.track.open = false;
        for _ in 0..120 {
            g.tick(v(0., -1.), false);
        }
        assert!(g.coin_flights.is_empty() && g.track.total > state.3);
    }
    #[test]
    fn short_taps_build_speed_and_glide_to_a_landing() {
        let mut g = Game::new(1, 745, Sound::new());
        g.hazards.clear();
        g.map.items.clear();
        for _ in 0..4 {
            g.tick(v(0., -1.), false);
            for _ in 0..21 {
                g.tick(V::zeros(), false);
            }
        }
        assert_eq!(g.beats, 4);
        assert!(g.soaring && g.birds[0].velocity.norm() > 180.);
        let energy = g.energy;
        let y = g.pos().y;
        for _ in 0..120 {
            g.tick(V::zeros(), false);
        }
        assert!(y - g.pos().y > 145. && energy - g.energy < 0.012);
        for _ in 0..560 {
            g.tick(V::zeros(), false);
        }
        assert!(g.resting && g.birds[0].velocity.norm() == 0.);
    }
    #[test]
    fn birds_break_off_and_reach_shore() {
        let mut g = Game::new(1, 745, Sound::new());
        g.hazards.clear();
        g.map.items.clear();
        for b in &mut g.birds {
            b.p = flyway::project(124., 34.);
        }
        g.energy = 0.04;
        for _ in 0..2400 {
            g.tick(v(0., -1.), false);
            if !g.leaving.is_empty() {
                break;
            }
        }
        assert_eq!(g.birds.len(), 4);
        let shore = g.leaving[0].shore;
        assert!(flyway::land(shore));
        let start = (g.leaving[0].bird.p - shore).norm();
        g.tick(V::zeros(), false);
        if !g.leaving.is_empty() {
            assert!((g.leaving[0].bird.p - shore).norm() < start);
        }
        for _ in 0..((start / 295. + 0.5) * 120.) as usize {
            g.tick(V::zeros(), false);
        }
        assert!(g.leaving.is_empty());
        assert_eq!(g.feathers, 3);
    }
    #[test]
    fn each_bird_uses_its_own_surface() {
        let mut g = Game::new(0, 16, Sound::new());
        g.grow(1);
        g.birds[0].p = g.map.store;
        g.birds[1].p = v(1070., 2400.);
        assert!(!g.floating(g.birds[0].p));
        assert!(g.floating(g.birds[1].p));
        g.birds.swap(0, 1);
        assert!(g.floating(g.birds[0].p));
        assert!(!g.floating(g.birds[1].p));
        g.resting = false;
        assert!(!g.floating(g.birds[0].p));
    }
    #[test]
    fn warning_tracks_risk_pause_and_recovery() {
        let mut g = Game::new(0, 16, Sound::new());
        g.hazards.clear();
        g.map.items.clear();
        g.birds[0].p = v(1070., 2400.);
        g.energy = 0.29;
        g.tick(V::zeros(), false);
        assert!(!g.warning.unwrap().critical);
        for _ in 0..40 {
            g.tick(V::zeros(), false);
        }
        let age = g.warning.unwrap().age;
        assert!(age > 0.3);
        g.back();
        g.tick(V::zeros(), false);
        assert_eq!(g.warning.unwrap().age, age);
        g.back();
        g.energy = 0.12;
        g.tick(V::zeros(), false);
        assert!(g.warning.unwrap().critical);
        assert_eq!(g.warning.unwrap().age, 0.);
        g.birds[0].p = g.lesson_area().pos;
        g.tick(V::zeros(), false);
        assert!(g.warning.is_none() && g.energy < LOW_ENERGY);
    }
    #[test]
    fn charge_feedback_tracks_real_gains_and_finishes_at_full() {
        let mut g = Game::new(0, 745, Sound::new());
        g.map.items.clear();
        g.hazards.clear();
        g.birds[0].p = v(1070., 2400.);
        g.energy = 0.56;
        g.tick(V::zeros(), false);
        assert_eq!(g.charge_glow(g.time), 0.);
        assert!(g.charge_spark(g.time).is_none());

        g.birds[0].p = g.lesson_area().pos;
        g.tick(V::zeros(), false);
        assert!(g.energy > 0.56 && g.meter < g.previous_meter);
        assert_eq!(g.charge_glow(g.time), 1.);
        assert_eq!(g.charge_spark(g.time), Some((0., -1.)));
        for _ in 0..80 {
            g.tick(V::zeros(), false);
        }
        assert_eq!(g.charge_spark(g.time).unwrap().1, 1.);
        g.track.open = true;
        let phase = g.charge_age(g.time);
        g.tick(V::zeros(), false);
        assert_eq!(phase, g.charge_age(g.time));
        g.track.open = false;
        for _ in 0..140 {
            g.tick(V::zeros(), false);
        }
        assert_eq!(g.energy, 1.);
        assert_eq!(g.charge_glow(g.time), 0.);
        assert!(g.charge_spark(g.time).is_none());
    }
    #[test]
    fn a_pickup_can_light_the_meter_without_a_rest_stop() {
        let mut g = Game::new(1, 745, Sound::new());
        g.map.items.clear();
        g.hazards.clear();
        g.birds[0].p = flyway::project(125., 24.);
        assert_eq!(g.land_rate(), 0.);
        g.map.items.push(Pickup {
            art: "fish",
            pos: g.pos(),
            cooldown: 0.,
        });
        g.energy = 0.64;
        g.tick(V::zeros(), false);
        assert!(g.energy > 0.64 && g.charge_glow(g.time) > 0.);
        g.tick(v(0., -1.), false);
        assert_eq!(g.charge_glow(g.time), 0.);
    }
    #[test]
    fn sharks_only_approach_and_strike_in_deep_water() {
        for id in 0..=3 {
            let mut g = Game::new(id, 745, Sound::new());
            g.hazards.clear();
            g.map.items.clear();
            let ocean = if id == 0 {
                v(1070., 2400.)
            } else {
                flyway::project(125., 24.)
            };
            assert!(g.deep_water(ocean), "route {id}");
            let shore = g.nearest_shore(ocean);
            let shallow = shore + (ocean - shore).normalize() * 48.;
            g.birds[0].p = shallow;
            assert_eq!(g.land_rate(), 0., "route {id}: {shallow:?}");
            assert!(!g.deep_water(shallow));
            g.birds[0].p = ocean;
            g.resting = true;
            for _ in 0..110 {
                g.tick(V::zeros(), false);
            }
            let shark = g.shark().expect("offshore approach");
            assert!(g.deep_water(shark));
            g.birds[0].p = shallow;
            let energy = g.energy;
            let flock = g.birds.len();
            for _ in 0..540 {
                g.tick(V::zeros(), false);
                assert!(g.shark().is_none());
            }
            assert_eq!((g.energy, g.birds.len(), g.hit), (energy, flock, 0.));
            g.birds[0].p = ocean;
            for _ in 0..370 {
                g.tick(V::zeros(), false);
            }
            assert!(g.hit > 0. && g.energy < energy);
        }
    }

    #[test]
    fn a_storm_only_soaks_exposed_birds_and_they_dry_out() {
        let mut g = Game::new(2, 16, Sound::new());
        g.hazards = vec![Hazard {
            pos: g.pos(),
            kind: 0,
            scale: 1.,
            speed: 0.,
        }];
        for kind in 0..=2 {
            g.hazards[0].kind = kind;
            for _ in 0..60 {
                g.tick(V::zeros(), false);
            }
            assert_eq!(g.birds[0].wet, 1.);
            assert_eq!(wetness(0., g.pos() + v(400., 0.), &g.hazards, 0.1), 0.);
            g.hazards[0].kind = 3;
            for _ in 0..120 {
                g.tick(V::zeros(), false);
            }
            assert!((0.5..0.8).contains(&g.birds[0].wet));
            for _ in 0..300 {
                g.tick(V::zeros(), false);
            }
            assert_eq!(g.birds[0].wet, 0.);
        }
    }

    #[test]
    fn water_is_not_a_rest_stop() {
        let mut g = Game::new(0, 16, Sound::new());
        g.hazards.clear();
        g.map.items.clear();
        g.birds[0].p = v(1070., 2400.);
        g.energy = 0.35;
        g.resting = false;
        g.land();
        for _ in 0..100 {
            g.tick(V::zeros(), false);
        }
        assert!(g.shark().is_some());
        assert_eq!(g.energy, 0.35);
        g.tick(v(0., -1.), false);
        assert_eq!(g.launch, Some((v(1070., 2400.), g.time)));
        g.birds[0].p = g.lesson_area().pos;
        g.land();
        for _ in 0..240 {
            g.tick(V::zeros(), false);
        }
        assert_eq!(g.energy, 1.);
    }
    #[test]
    fn storm_size_controls_warning_contact_and_displacement() {
        let mut g = Game::new(3, 745, Sound::new());
        assert_ne!(g.hazards[1].scale, g.hazards[2].scale);
        g.resting = false;
        g.birds[0].velocity = v(200., 0.);
        g.hazards = vec![Hazard {
            pos: g.pos() + v(180., 0.),
            speed: 0.,
            scale: 0.7,
            kind: 1,
        }];
        assert!(g.approaching_storm().is_some());
        g.dangers(0.);
        assert_eq!(g.tumble, 0.);
        let small = g.hazards[0].impulse(g.pos(), &mut Rng(0));
        g.hazards[0].scale = 1.3;
        g.dangers(0.);
        assert!(g.tumble > 0. && g.birds[0].velocity.x < small.x);
    }
    #[test]
    fn wind_rain_and_three_revolutions() {
        for kind in 0..5 {
            let mut g = Game::new(1, 745, Sound::new());
            g.map.items.clear();
            g.feathers = 0;
            g.hazards = vec![Hazard {
                pos: g.pos(),
                speed: 0.,
                scale: 1.,
                kind,
            }];
            g.tick(v(1., 0.), false);
            if kind == 0 {
                assert!(g.raining && g.tumble == 0.);
                continue;
            }
            assert!(g.tumble > 0. && g.birds[0].velocity.norm() > 100.);
            let after = g.energy;
            g.activate();
            assert!(!g.resting);
            for _ in 1..72 {
                g.tick(v(1., 0.), false);
            }
            assert!(g.resting && g.tumble == 0.);
            assert!((g.angle - 3. * TAU).abs() < 0.001);
            assert!(g.birds[1..].iter().all(|b| b.facing.abs() < TAU));
            assert!((after - [1., 0.8, 0.7, 1., 0.6][kind]).abs() < 0.001);
        }
    }
}
