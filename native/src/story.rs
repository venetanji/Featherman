// The 2015 storyboard passes the glowing headdress to a new guide.
// Save at natural breaks, never partway through a flight or a transformation.
use crate::{
    audio::Cue,
    flyway,
    game::{Game, Mode},
    v, V,
};
#[cfg(not(target_arch = "wasm32"))]
use std::fs;
use std::path::PathBuf;
#[cfg(target_arch = "wasm32")]
const KEY: &str = "featherman.story-v1";
#[cfg(target_arch = "wasm32")]
fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum Stage {
    #[default]
    First,
    Return,
    Gift,
    Lead,
    Home,
    Legacy,
    Ending,
    Complete,
}
use Stage::*;
pub const KEEP: usize = 6;
impl Stage {
    pub fn chapter(self) -> (&'static str, &'static str) {
        match self {
            First | Return => ("I", "The Little Spoonbill"),
            Gift => ("II", "The Gift"),
            Lead | Home => ("III", "The Leader"),
            Legacy | Ending | Complete => ("IV", "The Legacy"),
        }
    }
    fn key(self) -> &'static str {
        match self {
            First => "first",
            Return => "return",
            Gift => "gift",
            Lead => "lead",
            Home => "home",
            Legacy => "legacy",
            Ending => "ending",
            Complete => "complete",
        }
    }
}

#[derive(Default, Clone, Copy)]
struct Checkpoint {
    stage: Stage,
    flock: usize,
    coins: usize,
    feathers: usize,
}
impl Checkpoint {
    fn encode(self) -> String {
        format!(
            "FM1 {} {} {} {}\n",
            self.stage.key(),
            self.flock,
            self.coins,
            self.feathers
        )
    }
    fn parse(s: &str) -> Option<Self> {
        let parts: Vec<_> = s.split_whitespace().collect();
        let ["FM1", name, birds, coins, feathers] = parts.as_slice() else {
            return None;
        };
        let stage = [First, Return, Gift, Lead, Home, Legacy, Ending, Complete]
            .into_iter()
            .find(|s| s.key() == *name)?;
        let mark = Self {
            stage,
            flock: birds.parse().ok()?,
            coins: coins.parse().ok()?,
            feathers: feathers.parse().ok()?,
        };
        (mark.flock <= 32
            && (stage != Home || mark.flock >= KEEP)
            && mark.coins <= 1_000_000
            && mark.feathers <= 1_000_000)
            .then_some(mark)
    }
}

// Fly towards a point ahead of the player, but face the direction of
// travel. A bearing to a waypoint is not the bird's own heading.
#[derive(Clone, Copy, Default)]
pub struct Escort {
    pub angle: f32,
    pub offset: V,
    velocity: V,
    pub landed: f32,
    pub floating: bool,
}

impl Escort {
    pub const FEET: f32 = 27.;
    pub const CHANGE: f32 = 0.48;
    fn perch(player: V, from: V) -> (V, bool) {
        // Favour the near side of the player. Never stand on open water.
        let mut nearest = None;
        let mut water = None;
        let mut distance = f32::MAX;
        let mut swim_distance = f32::MAX;
        for step in [0., -1., 1., -2., 2., -3., 3.] {
            for side in [-1., 1.] {
                let angle = side * std::f32::consts::FRAC_PI_2 + step * std::f32::consts::PI / 8.;
                let offset = v(angle.sin(), -angle.cos()) * 93.;
                let feet = player + offset + v(0., Self::FEET);
                let gap = (offset - from).norm_squared();
                let surface = player + offset + v(0., 25.);
                if gap < swim_distance && !flyway::land(surface) {
                    water = Some(offset);
                    swim_distance = gap;
                }
                if gap < distance
                    && [-9., 0., 9.].into_iter().all(|x| {
                        let p = feet + v(x, 0.);
                        p.x >= 0.
                            && p.y >= 0.
                            && p.x < flyway::WIDTH
                            && p.y < flyway::HEIGHT
                            && flyway::land(p)
                    })
                {
                    nearest = Some(offset);
                    distance = gap;
                }
            }
        }
        match nearest {
            Some(spot) => (spot, false),
            None => (water.unwrap_or(from), true),
        }
    }
}
#[derive(Default)]
pub struct Story {
    #[cfg(not(target_arch = "wasm32"))]
    path: Option<PathBuf>,
    mark: Checkpoint,
    // The screening cursor is independent of the player's save.
    pub reel: Option<Stage>,
    pub active: bool,
    pub page: usize,
    pub age: f32,
    pub saved: bool,
    arrival: Option<Stage>,
    perch: Option<V>,
    escort: Escort,
    last_escort: Escort,
    pub guide_wet: f32,
    pub lifted_at: Option<f64>,
}
impl Story {
    pub fn arriving(&self) -> bool {
        self.active && self.arrival.is_some()
    }
    pub fn escort(&self, alpha: f32) -> Escort {
        let prev = self.last_escort;
        Escort {
            angle: prev.angle + (self.escort.angle - prev.angle) * alpha,
            offset: prev.offset.lerp(&self.escort.offset, alpha),
            ..self.escort
        }
    }

    pub fn load(dir: Option<PathBuf>) -> Self {
        #[cfg(target_arch = "wasm32")]
        let _ = dir;
        #[cfg(not(target_arch = "wasm32"))]
        let path = dir.map(|d| d.join("story-v1"));
        #[cfg(target_arch = "wasm32")]
        let mark = storage()
            .and_then(|s| s.get_item(KEY).ok().flatten())
            .and_then(|s| Checkpoint::parse(&s))
            .unwrap_or_default();
        #[cfg(not(target_arch = "wasm32"))]
        let mark = path
            .as_ref()
            .and_then(|p| fs::read_to_string(p).ok())
            .and_then(|s| Checkpoint::parse(&s))
            .unwrap_or_default();
        Self {
            #[cfg(not(target_arch = "wasm32"))]
            path,
            mark,
            saved: true,
            ..Default::default()
        }
    }
    fn save(&mut self, mark: Checkpoint) {
        self.mark = mark;
        #[cfg(target_arch = "wasm32")]
        {
            self.saved = storage().is_some_and(|s| s.set_item(KEY, &mark.encode()).is_ok());
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.saved = self.path.as_ref().is_some_and(|path| {
                let tmp = path.with_extension("tmp");
                fs::create_dir_all(path.parent().unwrap())
                    .and_then(|_| fs::write(&tmp, mark.encode()))
                    .and_then(|_| fs::rename(tmp, path))
                    .is_ok()
            });
        }
    }
    pub fn stage(&self) -> Stage {
        self.reel.unwrap_or(self.mark.stage)
    }
    pub fn solo(&self) -> bool {
        self.active && matches!(self.stage(), First | Return)
    }
    pub fn leader(&self) -> bool {
        self.active && matches!(self.stage(), Lead | Home | Legacy)
    }
    pub fn label(&self) -> &'static str {
        match self.stage() {
            First => "Story",
            Complete => "Replay",
            _ => "Continue",
        }
    }
}

#[cfg(target_arch = "wasm32")]
pub fn directory() -> Option<PathBuf> {
    None
}
#[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
pub fn directory() -> Option<PathBuf> {
    use std::env::var_os;
    if cfg!(target_os = "windows") {
        var_os("LOCALAPPDATA").map(PathBuf::from)
    } else if cfg!(target_vendor = "apple") {
        var_os("HOME").map(|h| PathBuf::from(h).join("Library/Application Support"))
    } else {
        var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
    }
    .map(|d| d.join("Featherman"))
}

impl Game {
    pub fn watch_story(&mut self) {
        self.story.reel = Some(First);
        self.open_book();
    }
    pub fn resume_story(&mut self) {
        if self.story.stage() == Complete {
            self.story.save(Checkpoint::default());
        }
        self.story.active = true;
        self.open_book();
    }
    fn open_book(&mut self) {
        self.select = 0;
        self.mode = Mode::Story;
        self.story.page = 0;
        self.story.age = 0.;
    }
    pub fn milestone(&mut self, stage: Stage) {
        self.story.save(Checkpoint {
            stage,
            flock: self.birds.len(),
            coins: self.coins,
            feathers: self.feathers,
        });
        self.open_book();
    }
    pub fn turn_page(&mut self) {
        if self.select == 1 {
            self.menu();
            return;
        }
        if self.story.page + 1 < self.story.pages().len() {
            self.story.page += 1;
            self.story.age = 0.;
            return;
        }
        if let Some(stage) = self.story.reel {
            self.story.reel = match stage {
                First => Some(Return),
                Return => Some(Gift),
                Gift => Some(Lead),
                Lead => Some(Home),
                Home => Some(Legacy),
                Legacy => Some(Ending),
                Ending | Complete => return self.menu(),
            };
            return self.open_book();
        }
        match self.story.stage() {
            Gift => {
                // A restored ceremony has no live flight behind it. Carry
                // the saved supplies forward even after leaving for Arcade.
                self.story.save(Checkpoint {
                    stage: Lead,
                    ..self.story.mark
                });
                self.open_book();
            }
            Ending => {
                self.story.save(Checkpoint {
                    stage: Complete,
                    ..self.story.mark
                });
                self.menu()
            }
            _ => self.story_flight(),
        }
    }
    pub fn retry(&mut self) {
        if self.story.active {
            self.story_flight()
        } else {
            self.start(self.id)
        }
    }
    fn story_flight(&mut self) {
        let mark = self.story.mark;
        let stage = mark.stage;
        self.start(if matches!(stage, Lead | Home) { 2 } else { 1 });
        self.story.active = true;
        self.story.arrival = None;
        self.story.lifted_at = None;
        self.story.guide_wet = 0.;
        self.year = if self.story.solo() { 1 } else { 2 };
        self.south = matches!(stage, Return | Home);
        if stage != First {
            self.coins = mark.coins;
            self.feathers = mark.feathers;
        }
        if self.south {
            let p = flyway::stop(flyway::END);
            for b in &mut self.birds {
                b.last = p;
                b.p = p;
            }
            self.track.next = flyway::END - 1;
            self.track.points = vec![p];
            self.angle = std::f32::consts::PI;
            self.last_angle = self.angle;
            self.snow = crate::game::SUMMER;
            self.last_snow = self.snow;
        }
        if self.story.solo() {
            let (offset, floating) = Escort::perch(self.pos(), v(-93., 0.));
            self.story.perch = Some(offset);
            self.story.escort = Escort {
                offset,
                floating,
                angle: self.angle,
                landed: 1.,
                ..Escort::default()
            };
            self.story.last_escort = self.story.escort;
        }
        let n = match stage {
            First | Return => 1,
            Lead => 7,
            Home => mark.flock,
            Legacy => 2,
            _ => unreachable!(),
        };
        self.birds.truncate(1);
        self.grow(n - 1);
        if self.story.solo() || stage == Legacy {
            self.map.items.retain(|i| !i.art.starts_with("sticks"));
        }
        if stage == Legacy {
            self.hazards.clear();
            self.sky_offset = 12.;
        }
        self.message = (
            match stage {
                First => "Steer to flap. Release to soar. Tap to land.",
                Return => "Follow the coast back to Deep Bay",
                Lead => "Choose your own route to the cliffs",
                Home => "Bring at least six birds to Deep Bay",
                Legacy => "Take the young bird to the first wetland",
                _ => unreachable!(),
            },
            4.,
        );
    }

    pub fn update_escort(&mut self, dt: f32) {
        let player = self.pos();
        let drift = self.birds[0].velocity;
        if !self.resting || self.recovery.is_some() {
            self.story.perch = None;
        } else if self.story.perch.is_none() {
            let (spot, floating) = Escort::perch(player, self.story.escort.offset);
            self.story.perch = Some(spot);
            self.story.escort.floating = floating;
        }
        let perch = self.story.perch;
        let forward = (self.objective().1 - player)
            .try_normalize(20.)
            .unwrap_or_else(|| v(self.angle.sin(), -self.angle.cos()));
        let target = perch.unwrap_or(forward * 175.);
        let guide = &mut self.story.escort;
        self.story.last_escort = *guide;
        let gap = target - guide.offset;
        if perch.is_some() && gap.norm_squared() <= 1. {
            guide.offset = target;
            guide.velocity = V::zeros();
            guide.landed += dt;
        } else {
            // Lift off on the first beat. Brake over the perch without
            // overshooting it or dragging the standing figure along the ground.
            let desired = (gap * 14.).cap_magnitude(420.);
            guide.velocity += (desired - guide.velocity) * (dt * 26.);
            let mut next = guide.offset + guide.velocity * dt;
            if next.norm_squared() < 72. * 72. {
                // Bank around the player on a reversal.
                let normal = guide.offset.normalize();
                let tangent = v(-normal.y, normal.x);
                let side = if tangent.dot(&gap) < 0. { -1. } else { 1. };
                next = (normal * 72. + tangent * (side * 320. * dt)).normalize() * 72.;
                guide.velocity = (next - guide.offset) / dt;
            }
            let motion = drift + guide.velocity;
            guide.angle = if guide.landed > 0. {
                motion.x.atan2(-motion.y)
            } else {
                crate::game::flight_heading(guide.angle, motion, dt)
            };
            guide.landed = 0.;
            guide.offset = next;
        }
        self.story.guide_wet = crate::game::wetness(
            self.story.guide_wet,
            player + guide.offset,
            &self.hazards,
            dt,
        );
    }

    // Keep the landing visible at the end of a leg before opening the book.
    fn arrive(&mut self, next: Stage) {
        self.story.arrival = Some(next);
        self.landed_at = self.time;
        self.sound.play(Cue::Land);
    }
    pub fn finish_arrival(&mut self, dt: f32) {
        let elapsed = (self.time - self.landed_at) as f32;
        if self.story.solo() {
            self.update_escort(dt);
            if self.guide
                && self.story.perch.is_some()
                && self.story.escort.landed < Escort::CHANGE + 0.15
                && elapsed < 1.6
            {
                return;
            }
        }
        if elapsed >= Escort::CHANGE + 0.18 {
            if let Some(next) = self.story.arrival.take() {
                self.milestone(next);
            }
        }
    }

    pub fn story_objective(&self) -> Option<(&'static str, V)> {
        if !self.story.active {
            return None;
        }
        if self.story.stage() == Legacy {
            return Some(("Land together at Shantou", flyway::stop(1)));
        }
        if self.story.solo() && self.track.next != 0 && self.track.next != flyway::END {
            let i = self.track.next;
            return Some((flyway::STOPS[i].0, flyway::stop(i)));
        }
        match self.story.stage() {
            First => Some(("Land at Gyeonggi Bay", flyway::stop(flyway::END))),
            Return => Some(("Meet Featherman at Deep Bay", self.map.store)),
            Home | Lead if self.south && self.at_store => {
                Some(("Rest here until spring", self.map.store))
            }
            Home | Lead if self.south && self.birds.len() < KEEP => {
                Some(("Return to try next spring", self.map.store))
            }
            Home | Lead if self.south => Some(("Bring six home to Deep Bay", self.map.store)),
            _ => None,
        }
    }
    // Reaching a waypoint in the air is enough to navigate, but the story
    // advances only on landing. The child cannot hatch or win by visiting the shop.
    pub fn story_landing(&mut self) -> bool {
        if !self.story.active {
            return false;
        }
        match self.story.stage() {
            First if self.on("cliff") => self.arrive(Return),
            Return if self.on("store") => self.arrive(Gift),
            Home | Lead if self.south && self.on("store") => {
                if self.birds.len() >= KEEP {
                    self.arrive(Legacy)
                } else {
                    self.at_store = true;
                    self.message = ("Gather more chicks next spring", 3.);
                    self.mode = Mode::Shop;
                    self.select = 0;
                }
            }
            Legacy
                if self
                    .nearby_wetland()
                    .is_some_and(|a| a.pos == flyway::stop(1)) =>
            {
                self.arrive(Ending)
            }
            Lead | Home if !self.south && self.on("store") => {
                self.mode = Mode::Shop;
                self.select = 0;
                self.sound.play(Cue::Land);
            }
            _ if self.on("store") || self.on("cliff") && self.story.solo() => {
                self.sound.play(Cue::Land);
            }
            _ => return false,
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reloading_the_gift_and_return_flights_preserves_supplies() {
        use crate::audio::Sound;
        let dir = std::env::temp_dir().join(format!("featherman-test-{}", std::process::id()));
        let mut book = Story::load(Some(dir.clone()));
        book.save(Checkpoint {
            stage: Gift,
            flock: 1,
            coins: 67,
            feathers: 4,
        });
        assert!(book.saved);
        let mut g = Game::new(0, 16, Sound::new());
        g.story = Story::load(Some(dir.clone()));
        g.resume_story();
        g.activate();
        g.activate();
        g.activate();
        assert_eq!(
            (g.mode, g.story.stage(), g.coins, g.feathers),
            (Mode::Fly, Lead, 67, 4)
        );
        g.grow(2);
        g.milestone(Home);
        g.start(0);
        g.story = Story::load(Some(dir.clone()));
        g.resume_story();
        for _ in 0..3 {
            g.activate();
        }
        assert!(g.south && g.on("cliff"));
        assert_eq!((g.birds.len(), g.coins, g.feathers), (9, 67, 4));
        g.birds.truncate(5);
        g.birds[0].p = g.map.store;
        g.activate();
        assert_eq!(g.mode, Mode::Shop);
        assert_eq!(g.story.stage(), Home);
        fs::remove_file(dir.join("story-v1")).unwrap();
        fs::remove_dir(dir).unwrap();
    }
    #[test]
    fn shortcuts_still_require_landing_at_each_story_destination() {
        use crate::audio::Sound;
        for (stage, end, next) in [(First, flyway::END, Return), (Return, 0, Gift)] {
            let mut g = Game::new(0, 16, Sound::new());
            g.story.mark.stage = stage;
            g.story_flight();
            assert!(g.wing_hints());
            g.birds[0].p = flyway::stop(end);
            assert_ne!(g.track.next, end);
            assert!(!g.story.arriving());
            g.activate();
            assert!(g.story.arriving());
            for _ in 0..210 {
                g.tick(V::zeros(), false);
            }
            assert_eq!((g.mode, g.story.stage()), (Mode::Story, next));
        }
    }

    #[test]
    fn legacy_accepts_the_young_bird_landing_at_the_right_wetland() {
        let mut g = Game::new(0, 745, crate::audio::Sound::new());
        g.story.mark.stage = Legacy;
        g.story_flight();
        g.map.items.clear();
        for i in [3, 1] {
            g.resting = false;
            g.birds[0].p = flyway::stop(i) + v(200., 0.);
            g.birds[1].p = flyway::stop(i) + v(100., 0.);
            if i == 1 {
                g.energy = 0.001;
                g.tick(v(1., 0.), false);
            } else {
                g.activate();
            }
            assert_eq!(g.story.arriving(), i == 1);
        }
    }

    #[test]
    fn a_leader_can_nest_and_bring_the_flock_home_by_any_route() {
        use crate::audio::Sound;
        let mut g = Game::new(0, 16, Sound::new());
        g.story.mark.stage = Lead;
        g.story_flight();
        assert!(!g.wing_hints());
        let bay = flyway::stop(flyway::END);
        assert_eq!(g.objective().1, bay);
        g.birds[0].p = bay;
        g.activate();
        assert!(g.hatch.is_none());
        g.sticks = 3;
        g.activate();
        assert!(g.hatch.is_some());

        g.story.mark.stage = Home;
        g.story.mark.flock = 7;
        g.story_flight();
        assert!(!g.wing_hints());
        assert_eq!(g.objective().1, g.map.store);
        g.birds[0].p = g.map.store;
        g.activate();
        assert!(g.story.arriving());
    }

    #[test]
    fn guide_banks_over_cities_and_settles_only_after_landing() {
        use crate::audio::Sound;
        let mut g = Game::new(0, 16, Sound::new());
        for stage in [First, Return] {
            g.story.mark.stage = stage;
            for city in [2, 5, 9] {
                g.story_flight();
                g.hazards.clear();
                g.map.items.clear();
                g.track.next = city;
                let goal = flyway::stop(city);
                let next = if g.south { city - 1 } else { city + 1 };
                let dir = crate::v(1., 0.);
                g.birds[0].p = goal - dir * 340.;
                g.birds[0].velocity = dir * 270.;
                let mut passed = false;
                let mut approach = false;
                for _ in 0..180 {
                    g.tick(dir, false);
                    let guide = g.story.escort(1.);
                    let before = g.story.escort(0.).offset;
                    let after = guide.offset;
                    assert!((after - before).norm() < 9., "guide jumped at {city}");
                    let distance = (g.pos() - goal).norm();
                    if distance < 202. {
                        approach |= distance > 142.;
                        assert_eq!(guide.landed, 0.);
                    }
                    if distance < 3. {
                        passed = true;
                        break;
                    }
                }
                assert!(passed && approach && g.track.next == next);
                g.birds[0].p = goal;
                g.activate();
                assert!(g.resting && g.land_rate() > 0.);
                for _ in 0..12 {
                    g.tick(V::zeros(), false);
                    assert_eq!(g.story.escort(1.).landed, 0.);
                }
                for _ in 0..180 {
                    g.tick(V::zeros(), false);
                }
                let landed = g.story.escort(1.);
                assert!(landed.landed >= Escort::CHANGE);
                assert!(flyway::land(goal + landed.offset + v(0., Escort::FEET)));
            }
        }
    }

    #[test]
    fn guide_flies_on_first_beat_and_finishes_changing_before_the_cut() {
        let mut g = Game::new(0, 745, crate::audio::Sound::new());
        for (stage, end, next) in [(First, flyway::END, Return), (Return, 0, Gift)] {
            g.story.mark.stage = stage;
            g.story_flight();
            g.hazards.clear();
            let start = g.story.escort(1.);
            assert!(
                start.landed >= Escort::CHANGE && !start.floating,
                "{stage:?}"
            );
            let dir = v(0., if g.south { 1. } else { -1. });
            g.tick(dir, false);
            let air = g.story.escort(1.);
            assert_eq!(air.landed, 0.);
            let motion = g.birds[0].velocity + air.velocity;
            assert!(
                motion
                    .normalize()
                    .dot(&v(air.angle.sin(), -air.angle.cos()))
                    > 0.99
            );
            for _ in 0..90 {
                g.tick(dir, false);
            }
            g.track.next = end;
            g.birds[0].p = if end == 0 {
                g.map.store
            } else {
                flyway::stop(end)
            };
            g.activate();
            assert!(g.story.arriving());
            let mut planted = None;
            let mut standing_frames = 0;
            for _ in 0..210 {
                g.tick(dir, false);
                if g.mode == Mode::Story {
                    break;
                }
                let guide = g.story.escort(1.);
                if guide.landed > 0. {
                    assert_eq!(guide.offset, *planted.get_or_insert(guide.offset));
                    if guide.landed <= 0.16 {
                        standing_frames += 1;
                    }
                }
            }
            assert!(standing_frames >= 18, "{stage:?} skipped touchdown");
            assert!(g.story.escort(1.).landed >= Escort::CHANGE);
            assert!(!g.story.escort(1.).floating);
            assert_eq!((g.mode, g.story.stage()), (Mode::Story, next));
        }
    }
    #[test]
    fn guide_chooses_its_own_surface() {
        let mut g = Game::new(0, 745, crate::audio::Sound::new());
        g.story_flight();
        for (p, floating) in [(flyway::project(124., 30.), true), (flyway::stop(2), false)] {
            g.resting = false;
            g.update_escort(crate::game::STEP as f32);
            g.birds[0].p = p;
            g.resting = true;
            for _ in 0..180 {
                g.update_escort(crate::game::STEP as f32);
            }
            let guide = g.story.escort(1.);
            assert!(guide.landed >= Escort::CHANGE);
            assert_eq!(guide.floating, floating);
            assert_ne!(
                flyway::land(p + guide.offset + v(0., Escort::FEET)),
                floating
            );
        }
    }
    #[test]
    fn screening_preserves_the_saved_journey() {
        let mut game = Game::new(0, 745, crate::audio::Sound::new());
        game.story.mark = Checkpoint::parse("FM1 home 7 34 4").unwrap();
        game.watch_story();
        game.back();
        assert_eq!(game.story.stage(), Home);
        game.watch_story();
        for slot in 0..15 {
            assert_eq!(game.mode, Mode::Story);
            assert_eq!(game.story.sound_slot(), slot);
            assert!(game.story.auto_turn());
            game.turn_page();
        }
        assert_eq!(game.mode, Mode::Menu);
        assert_eq!(game.story.mark.encode().trim(), "FM1 home 7 34 4");
        game.resume_story();
        assert_eq!(game.story.stage(), Home);
        assert!(game.story.auto_turn());
        game.turn_page();
        game.turn_page();
        assert!(!game.story.auto_turn());
    }

    #[test]
    fn checkpoint_roundtrip() {
        for stage in [First, Return, Gift, Lead, Home, Legacy, Ending, Complete] {
            let c = Checkpoint {
                stage,
                flock: 7,
                coins: 28,
                feathers: 5,
            };
            assert_eq!(Checkpoint::parse(&c.encode()).unwrap().encode(), c.encode());
        }
        for bad in [
            "",
            "FM1 home 0 0 0",
            "FM1 unknown 5 0 1",
            "FM1 home 6 4",
            "FM1 lead 99 0 0",
        ] {
            assert!(Checkpoint::parse(bad).is_none());
        }
    }
}
