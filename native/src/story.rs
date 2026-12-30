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

// Keep the guide in player-relative coordinates. A waypoint handoff
// changes his bearing, never his form or his distance from the player.
#[derive(Clone, Copy, Default)]
pub struct Escort {
    pub angle: f32,
    approach: f32,
}

impl Escort {
    pub const FEET: f32 = 27.;
    // Only reveal the standing figure once the bird reaches the landing spot.
    pub fn grounded(self) -> f32 {
        ((self.approach - 0.5) * 2.).clamp(0., 1.)
    }
    pub fn offset(self, time: f32) -> V {
        let dir = v(self.angle.sin(), -self.angle.cos());
        let air = (1. - 2. * self.approach).max(0.);
        dir * (93. + 82. * air) + v(-dir.y, dir.x) * (time * 1.5).sin() * 18. * air
    }
    fn perch(player: V) -> Option<Self> {
        // Check both feet on the actual shoreline, favouring a side-by-side
        // pose. On tiny islands without room for two, keep flying.
        for step in [0., -1., 1., -2., 2., -3., 3.] {
            for side in [-1., 1.] {
                let pose = Self {
                    angle: side * std::f32::consts::FRAC_PI_2 + step * std::f32::consts::PI / 8.,
                    approach: 1.,
                };
                let feet = player + pose.offset(0.) + v(0., Self::FEET);
                if [-9., 0., 9.].into_iter().all(|x| {
                    let p = feet + v(x, 0.);
                    p.x >= 0.
                        && p.y >= 0.
                        && p.x < flyway::WIDTH
                        && p.y < flyway::HEIGHT
                        && flyway::land(p)
                }) {
                    return Some(pose);
                }
            }
        }
        None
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
    escort: Escort,
    last_escort: Escort,
    pub guide_wet: f32,
    pub lifted_at: Option<f64>,
}
impl Story {
    pub fn escort(&self, alpha: f32) -> Escort {
        let prev = self.last_escort;
        Escort {
            angle: prev.angle + (self.escort.angle - prev.angle) * alpha,
            approach: prev.approach + (self.escort.approach - prev.approach) * alpha,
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
            self.story.escort = Escort::perch(self.pos()).unwrap_or_default();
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
                Lead => "Keep six together for the journey home",
                Home => "Bring at least six birds to Deep Bay",
                Legacy => "Take the young bird to the first wetland",
                _ => unreachable!(),
            },
            4.,
        );
    }

    pub fn update_escort(&mut self, dt: f32) {
        let settled = self.resting
            && self.time - self.landed_at >= 0.15
            && self.recovery.is_none()
            && self.land_rate() > 0.;
        let perch = if settled {
            Escort::perch(self.pos())
        } else {
            None
        };
        let delta = self.objective().1 - self.pos();
        let guide = &mut self.story.escort;
        self.story.last_escort = *guide;
        let target = if let Some(spot) = perch {
            spot.angle
        } else if delta.norm_squared() > 20. * 20. {
            delta.x.atan2(-delta.y)
        } else {
            guide.angle
        };
        // Take the short arc even across +/- pi. Keep the feet planted
        // during the transformation, then bank out toward the next stop.
        let turn = target - guide.angle;
        let arc = turn.sin().atan2(turn.cos());
        if guide.approach <= 0.5 {
            guide.angle += arc.clamp(-4. * dt, 4. * dt);
        }
        let land = perch.is_some() && arc.abs() <= 4. * dt;
        guide.approach = (guide.approach + dt * if land { 2. } else { -2.8 }).clamp(0., 1.);
        let offset = guide.offset(self.time as f32);
        self.story.guide_wet =
            crate::game::wetness(self.story.guide_wet, self.pos() + offset, &self.hazards, dt);
    }

    pub fn story_objective(&self) -> Option<(&'static str, V)> {
        if !self.story.active {
            return None;
        }
        if self.story.stage() == Legacy {
            return Some(("Land together at Shantou", flyway::stop(1)));
        }
        if self.track.next != 0 && self.track.next != flyway::END {
            return None;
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
        let end = flyway::END;
        match self.story.stage() {
            First if self.on("cliff") && self.track.next == end => self.milestone(Return),
            Return if self.on("store") && self.track.next == 0 => self.milestone(Gift),
            Home | Lead if self.south && self.on("store") && self.track.next == 0 => {
                if self.birds.len() >= KEEP {
                    self.milestone(Legacy)
                } else {
                    self.at_store = true;
                    self.message = ("Gather more chicks next spring", 3.);
                    self.mode = Mode::Shop;
                    self.select = 0;
                }
            }
            Legacy if (self.pos() - flyway::stop(1)).norm() < 82. && self.land_rate() > 0. => {
                self.milestone(Ending)
            }
            Lead | Home if !self.south && self.on("store") => {
                self.mode = Mode::Shop;
                self.select = 0;
                self.sound.play(Cue::Land);
            }
            _ if self.on("store")
                || self.on("cliff") && (self.story.solo() || self.track.next != end) =>
            {
                self.sound.play(Cue::Land);
                self.message = ("Follow the gold markers along the coast", 2.);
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
        g.track.next = 0;
        g.activate();
        assert_eq!(g.mode, Mode::Shop);
        assert_eq!(g.story.stage(), Home);
        fs::remove_file(dir.join("story-v1")).unwrap();
        fs::remove_dir(dir).unwrap();
    }
    #[test]
    fn a_shortcut_does_not_award_the_mask() {
        use crate::audio::Sound;
        let mut g = Game::new(0, 16, Sound::new());
        g.resume_story();
        for _ in 0..4 {
            g.activate();
        }
        for p in [g.map.store, flyway::stop(flyway::END)] {
            g.birds[0].p = p;
            g.activate();
            assert_eq!(g.story.stage(), First);
            assert_eq!(g.mode, Mode::Fly);
            assert!(g.hatch.is_none());
        }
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
                    let before = g.story.escort(0.).offset(g.time as f32);
                    let after = guide.offset(g.time as f32);
                    assert!((after - before).norm() < 9., "guide jumped at {city}");
                    let distance = (g.pos() - goal).norm();
                    if distance < 202. {
                        approach |= distance > 142.;
                        assert_eq!(guide.grounded(), 0.);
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
                    assert_eq!(g.story.escort(1.).grounded(), 0.);
                }
                for _ in 0..180 {
                    g.tick(V::zeros(), false);
                }
                let landed = g.story.escort(1.);
                assert_eq!(landed.grounded(), 1.);
                assert!(flyway::land(goal + landed.offset(0.) + v(0., Escort::FEET)));
            }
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
