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
pub struct Bird {
    pub p: V,
    pub last: V,
    pub velocity: V,
}
impl Bird {
    fn at(p: V) -> Self {
        Self {
            p,
            last: p,
            velocity: V::zeros(),
        }
    }
}
pub struct Departing {
    pub bird: Bird,
    pub shore: V,
    pub fade: f32,
}
pub const LOW_ENERGY: f32 = 0.30;
const CRITICAL_ENERGY: f32 = 0.14;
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
pub struct Game {
    pub track: flyway::Track,
    // Cosmetic feedback follows fixed-step events even between renders.
    pub meter: f32,
    pub previous_meter: f32,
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
    wind: f32,
    at_store: bool,
    flap: f32,
}
// Map y increases southward. Keep the winter refuge on the warm side.
const SUMMER: f32 = -420.;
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
        let mut g = Self {
            track: flyway::Track {
                next: 1,
                points: vec![start],
                ..Default::default()
            },
            meter: 1.,
            previous_meter: 1.,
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
            wind: 0.,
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
    fn grow(&mut self, n: usize) {
        for _ in 0..n {
            self.birds.push(Bird::at(self.pos()))
        }
    }
    pub fn start(&mut self, id: usize) {
        let guide = self.guide;
        let classic = self.classic;
        *self = Self::new(id, self.rng.0, self.sound.clone());
        self.guide = guide;
        self.classic = classic;
        self.sound.play(Cue::Land);
    }
    pub fn menu(&mut self) {
        self.select = usize::from(self.id > 0);
        self.mode = Mode::Menu
    }
    pub fn choices(&self) -> usize {
        match self.mode {
            Mode::Menu | Mode::Shop => 4,
            Mode::Pause => 5,
            Mode::Arcade => 4,
            Mode::Settings => 3,
            Mode::Info => 1,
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
            Mode::Menu => {
                match self.select {
                    0 => self.start(0),
                    1 => self.mode = Mode::Arcade,
                    2 => self.mode = Mode::Settings,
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
                1 => self.start(self.id),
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
    pub fn objective(&self) -> (&'static str, V) {
        let p = self.pos();
        if self.lesson < 4 {
            return (
                [
                    "Land on the wetland",
                    "Land on the mountain",
                    "Find the second wetland",
                    "Land on the breeding grounds",
                ][self.lesson],
                self.lesson_area().pos,
            );
        }
        if self.id != 0 && self.track.next > 0 && self.track.next < flyway::END {
            return (
                flyway::STOPS[self.track.next].0,
                flyway::stop(self.track.next),
            );
        }
        if self.south {
            return (
                if self.resting && self.on("store") {
                    "Rest here until spring"
                } else {
                    "Land at the winter store"
                },
                self.map.store,
            );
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
    fn land(&mut self) {
        if self.hatch.is_some() {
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
        self.birds[0].velocity = V::zeros();

        if self.lesson < 4 && self.lesson_area().contains(self.pos()) {
            self.lesson += 1;
            self.message = (
                [
                    "Wetlands restore energy",
                    "A new bird joined you!",
                    "Food also restores energy",
                    "Fly over sticks to collect them",
                ][self.lesson - 1],
                2.2,
            );
            if self.lesson == 2 {
                self.grow(1);
                self.sound.play(Cue::Hatch)
            }
        } else if self.on("store") {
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
    pub fn land_rate(&self) -> f32 {
        let p = self.pos();
        if self.id != 0 && !self.dry(p) {
            return 0.;
        }
        self.map
            .areas
            .iter()
            .filter(|a| a.kind != "ocean" && a.contains(p))
            .map(|a| match a.kind.as_str() {
                "breeding" | "wintering" | "store" | "cliff" => 0.5,
                "wetland" => 0.4,
                "forest" | "mountain" => 0.29,
                "city" => 0.20,
                _ => 0.08,
            })
            .fold(if self.id != 0 { 0.18 } else { 0. }, f32::max)
    }
    // Reward a near-shore landing using the original touch margin. Only
    // show feet when there is solid ground directly under that bird.
    pub fn floating(&self, p: V) -> bool {
        if self.id != 0 {
            return self.resting && !self.dry(p);
        }
        self.resting
            && !self
                .map
                .areas
                .iter()
                .any(|a| a.kind != "ocean" && a.near(p, 0.01))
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
            self.track.next = 1;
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
        self.wind = if self.recovery.is_none() && self.resting && self.land_rate() == 0. {
            self.wind + dt
        } else {
            0.
        };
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
            if self.wind > 3. {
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
    pub fn shark(&self) -> Option<V> {
        (self.wind > 0.7).then(|| self.pos() + v(0., (3. - self.wind).max(0.) * 120.))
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
        if self.mode != Mode::Fly || self.track.open {
            return;
        }
        self.last_snow = self.snow;
        self.previous_meter = self.meter;
        self.meter += (self.energy.clamp(0., 1.) - self.meter) * (1. - (-STEP as f32 * 10.).exp());
        self.coin_flights.retain(|(_, t)| self.time - *t < 0.72);
        self.last_angle = self.angle;
        self.time += STEP;
        let dt = STEP as f32;
        let r = self.route();
        for b in &mut self.birds {
            b.last = b.p
        }
        for a in &mut self.particles {
            a.life -= dt;
            a.pos += a.velocity * dt;
            a.velocity *= 0.98;
        }
        self.particles.retain(|a| a.life > 0.);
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
                self.grow(r.brood);
                self.sticks = 0;
                self.south = true;
                self.track.next = flyway::END - 1;
                self.hatch = None;
                self.score += 100 * r.brood;
                self.sound.play(Cue::Hatch);
                self.burst(self.pos(), 0xffca53, 54);
                self.message = ("New chicks! Fly south", 2.)
            }
            self.energy_warning(dt);
            return;
        }
        let dir = if self.recovery.is_some() {
            None
        } else {
            input.try_normalize(0.1)
        };
        if dir.is_some() {
            if self.resting && self.land_rate() == 0. {
                self.launch = Some((self.pos(), self.time));
            }
            self.resting = false;
            self.at_store = false;
        }
        self.season(dt);
        self.raining = self.dangers(dt);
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
                }
            }
        } else if self.tumble > 0. {
            self.spin(dt);
        } else if self.resting {
            self.energy = (self.energy + self.land_rate() * dt).min(1.);
        } else {
            self.fly(dir, self.raining, dt);
        }
        let forward = v(self.angle.sin(), -self.angle.cos());
        let side = v(-forward.y, forward.x);
        let p = self.pos();
        let lead_vel = self.birds[0].velocity;
        for (i, b) in self.birds.iter_mut().enumerate().skip(1) {
            let row = i.div_ceil(2) as f32;
            let target = p - forward * (row * 45. + 30.)
                + side * (if i % 2 == 0 { 1. } else { -1. }) * (row * 51. + 9.);
            let a = (target - b.p) * 24. + (lead_vel - b.velocity) * 8.;
            b.velocity += a * dt;
            b.p += b.velocity * dt;
            b.p.x = b.p.x.clamp(15., r.w - 15.);
            b.p.y = b.p.y.clamp(15., r.h - 15.);
        }
        if self.id != 0 {
            self.track
                .record(self.birds[0].last, self.birds[0].p, self.south);
        }
        self.collect();
        if self.energy <= 0. && self.recovery.is_none() && self.mode == Mode::Fly {
            let p = self.pos();
            let shore = self.nearest_shore(p);
            let swim = (shore - p).norm() > 0.01;
            self.energy = 0.;
            self.resting = true;
            self.soaring = false;
            self.flap = 0.;
            self.tumble = 0.;
            self.wind = 0.;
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
        self.energy_warning(dt);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
                let mut returns = 0;
                let mut via: Option<V> = None;
                for frame in 0..(120 * 1800) {
                    match game.mode {
                        Mode::Won => break,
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
                    if game.tumble > 0. || game.hatch.is_some() || game.at_store && game.south {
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
                            if game.birds[0].velocity.dot(&d) < 0.
                                && game.birds[0].velocity.norm() > 220.
                            {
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
                                    if near.norm() < h.radius() + 90. && q.norm() < d.norm() + 130.
                                    {
                                        let turn = v(-aim.y, aim.x);
                                        aim = aim * 0.22 - turn * turn.dot(&near).signum();
                                    }
                                }
                                game.tick(aim, false)
                            }
                        }
                    }
                }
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
            assert!((after - [1., 0.8, 0.7, 1., 0.6][kind]).abs() < 0.001);
        }
    }
}
