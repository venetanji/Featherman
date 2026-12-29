use crate::{
    game::*,
    gpu::{Draw, WHITE},
    scene::{sample, Part},
    v, V,
};
use std::sync::atomic::Ordering::Relaxed;
const DARK: u32 = 0x23322c;
const BUTTONS: &[&str] = &["tutorial", "arcade", "setting", "info"];
fn layout(s: V, mode: Mode, t: f32) -> impl Iterator<Item = Part> {
    let c = s * 0.5;
    let k = (s.y / 1280.).min(s.x / 800.);
    let (name, center, scale) = match mode {
        Mode::Menu => ("lobby", c + v(-400., 640.) * k, k),
        Mode::Info => ("introduction_page", c - v(0., 8.), 0.62),
        Mode::Arcade => ("level_select", c, 0.95),
        Mode::Settings => ("setting-pop", c, 1.),
        Mode::Shop => ("feather_store", c + v(38., 0.), 1.),
        Mode::Pause => ("pause", c, 0.92),
        Mode::Won => ("victory", c, 0.91),
        Mode::Fly => ("ui", V::zeros(), 0.74),
    };
    // lobby.js scales the whole settings node in, bypassing its reverse close track.
    let t = if mode == Mode::Settings {
        (15. - t).max(0.)
    } else {
        t
    };
    sample(name, t, center, scale, 0.).map(move |mut part| {
        if mode == Mode::Menu {
            crate::title::Layout::new(s).place(s, &mut part);
        }
        if part.name == "back" {
            part.p = v(64., 64.);
        }
        part
    })
}
fn action(mode: Mode, name: &str) -> Option<usize> {
    let actions: &[&str] = match mode {
        Mode::Menu => BUTTONS,
        Mode::Info => &["back"],
        Mode::Arcade => &["hatching", "juvenile", "aviator", "close"],
        Mode::Shop => &["close", "feather1", "feather2", "feather3"],
        Mode::Pause => &["play", "retry", "home", "music", "sound"],
        Mode::Settings => &["music", "sound", "close"],
        Mode::Won => &["go", "home"],
        _ => &[],
    };
    actions.iter().position(|&x| {
        x == match name {
            "m-on" | "m-off" => "music",
            "s-on" | "s-off" => "sound",
            other => other,
        }
    })
}
pub fn choice(s: V, g: &Game, p: V) -> Option<usize> {
    if g.mode == Mode::Fly {
        return (p.x > s.x - 93. && p.y < 95.).then_some(0);
    }
    layout(s, g.mode, 35.).find_map(|part| {
        let id = action(g.mode, part.name)?;
        let offset = (p - part.p).abs() - part.size.abs() * 0.5;
        let padding = if part.name == "info" { 22. } else { 6. };
        (offset.max() <= padding).then_some(id)
    })
}
fn ink(d: &mut Draw, text: &str, p: V, h: f32) {
    for offset in [v(1.4, 0.), v(-1.4, 0.), v(0., 1.6), v(0., -1.3)] {
        d.label(text, p + offset, h, DARK);
    }
    d.label(text, p, h, WHITE);
}
pub fn lobby(d: &mut Draw, g: &Game, time: f32) {
    let s = d.size;
    crate::title::Layout::new(s).paint(d, time);
    for mut part in layout(s, Mode::Menu, 35.) {
        let Some(index) = action(Mode::Menu, part.name) else {
            continue;
        };
        let selected = g.mode == Mode::Menu && index == g.select;
        if index >= 2 {
            if selected {
                d.dot(part.p, 42. + 2. * (time * 4.).sin(), 0xffeb82, 0.92);
            }
            if part.name == "info" {
                d.dot(part.p, 35., DARK, 1.);
                d.dot(part.p, 32., 0xa2d3bf, 1.);
            }
        } else if selected {
            focus(d, &mut part);
        }
        part.paint(d)
    }
}
fn focus(d: &mut Draw, part: &mut Part) {
    part.size *= 1.065;
    let p = part.p - v(part.size.x * 0.5 + 14., 0.);
    if p.x > 8. {
        for y in [-7., 7.] {
            d.line(p + v(-5., y), p + v(2., 0.), 4., 0xffef74, 1.);
        }
    }
}
pub fn overlay(d: &mut Draw, g: &Game, age: f32) {
    let c = d.size * 0.5;
    d.panel(
        c,
        d.size,
        0.,
        0x07101a,
        if g.mode == Mode::Info { 0.87 } else { 0.65 },
    );
    let tick = if g.mode == Mode::Won && age > 0.25 {
        15. + (age * 60. - 15.) % 60.
    } else {
        age * 60.
    };
    for mut part in layout(d.size, g.mode, tick) {
        let n = part.name;
        let p = part.p;
        let toggle = if n.starts_with("m-") {
            Some(g.sound.music.load(Relaxed))
        } else if n.starts_with("s-") {
            Some(g.sound.effects.load(Relaxed))
        } else {
            None
        };
        if let Some(on) = toggle {
            if on != n.ends_with("-on") {
                continue;
            }
        }
        if action(g.mode, n) == Some(g.select) {
            focus(d, &mut part);
        }
        if n == "support" {
            continue;
        }
        part.paint(d);
        if tick < 13. && g.mode != Mode::Info {
            continue;
        }
        match (g.mode, n) {
            (Mode::Shop, "price1" | "price2" | "price3") => {
                let i = (n.as_bytes()[5] - b'1') as usize;
                ink(d, &format!("x{}", DEALS[i].0), p - v(8., 0.), 22.)
            }
            (Mode::Won, "flock") => ink(d, &g.birds.len().to_string(), p, 46.),
            (Mode::Won, "total wing") => ink(d, "Total Wing Flaps", p, 26.),
            (Mode::Won, "score") => ink(d, &g.beats.to_string(), p, 30.),
            (Mode::Info, _) if !part.label.is_empty() => {
                let lines: Vec<_> = part
                    .label
                    .lines()
                    .map(str::trim)
                    .filter(|x| !x.is_empty())
                    .collect();
                for (i, line) in lines.iter().enumerate() {
                    d.label(
                        line,
                        p + v(0., (i as f32 - (lines.len() - 1) as f32 * 0.5) * 21.),
                        19.,
                        WHITE,
                    );
                }
            }
            _ => (),
        }
    }
    if g.mode == Mode::Shop {
        ink(
            d,
            &format!("{} coins    /    {} feathers", g.coins, g.feathers),
            c + v(40., 248.),
            25.,
        );
    }
}
pub struct Feedback {
    pub lead: V,
    pub heading: f32,
    pub zoom: f32,
    pub cam: V,
    pub t: f64,
    pub alpha: f32,
}

// A short ribbon follows the same quadratic arc as its travelling spark.
// Compute it at render time so the moving camera never leaves a gap.
fn ribbon(d: &mut Draw, from: V, control: V, to: V, phase: f32, tint: u32) -> V {
    let at = |t: f32| from.lerp(&control, t).lerp(&control.lerp(&to, t), t);
    let head = at(phase);
    for j in 0..11 {
        let f = j as f32 / 11.;
        let q = at((phase - f * 0.32).max(0.));
        d.dot(q, 3.4 * (1. - f) + 0.6, tint, 0.88 * (1. - f));
    }
    d.dot(head, 10., tint, 0.25);
    d.dot(head, 3., WHITE, 0.95);
    head
}

pub fn hud(d: &mut Draw, g: &Game, fx: Feedback) {
    let meter = g.previous_meter + (g.meter - g.previous_meter) * fx.alpha;
    let mut bag = V::zeros();
    let mut tip = V::zeros();
    let pop = g
        .coin_flights
        .iter()
        .map(|(_, start)| {
            let age = (fx.t - start) as f32;
            (1. - (age - 0.52).abs() / 0.16).max(0.)
        })
        .fold(0., f32::max);
    let s = d.size;
    let warning = g.warning.filter(|_| g.mode == Mode::Fly);
    let accent = if warning.is_some_and(|w| w.critical) {
        0xff5552
    } else {
        0xffaa36
    };
    let mut bar = None;
    for part in layout(s, Mode::Fly, 0.) {
        match part.name {
            "staminaBar" => bar = Some(part),
            "staminaUi" => {
                let b = bar.unwrap();
                let w = b.size.x * meter.clamp(0., 1.);
                tip = b.p + v(w - b.size.x * 0.5, 0.);
                let col = if let Some(alert) = warning {
                    let glow = alert.pulse();
                    for width in [12., 24., 36.] {
                        let pad = width * (0.5 + 0.5 * glow);
                        d.panel(
                            b.p,
                            b.size + V::repeat(pad),
                            12. + pad * 0.5,
                            accent,
                            0.12 + 0.14 * glow,
                        );
                    }
                    accent
                } else if g.energy < LOW_ENERGY {
                    0x85edb2
                } else {
                    0xfcee21
                };
                d.panel(
                    b.p - v((b.size.x - w) * 0.5, 0.),
                    v(w, b.size.y),
                    2.,
                    col,
                    1.,
                );
                let spent = (meter - g.energy).max(0.) * b.size.x;
                if spent > 0.4 {
                    d.panel(
                        tip - v(spent * 0.5, 0.),
                        v(spent, b.size.y * 0.86),
                        2.,
                        0xfff8c3,
                        0.72,
                    );
                }
                part.paint(d);
                if warning.is_some() {
                    ink(
                        d,
                        &format!("{:.0}%", g.energy * 100.),
                        b.p + v(b.size.x * 0.39, -1.),
                        23.,
                    );
                }
            }
            "flocksize" => ink(d, &g.birds.len().to_string(), part.p, 21.),
            "level" => ink(d, &format!("LEVEL {}", g.id + 1), part.p, 17.),
            "coinCount" => ink(d, &g.coins.to_string(), part.p, 21. + 5. * pop),
            "featherCount" => ink(d, &g.feathers.to_string(), part.p, 21.),
            "coinUi" => {
                bag = part.p - v(part.size.x * 0.35, 0.);
                d.dot(bag, 26. + 12. * pop, 0xffbf49, pop * 0.37);
                part.paint(d);
            }
            "flockUi" | "featherUi" => part.paint(d),
            _ => (),
        }
    }
    d.pic("pause-07", v(s.x - 47., 47.), 68., 0., 1.);
    if g.mode != Mode::Fly {
        return;
    }
    for &(world, started) in &g.coin_flights {
        let age = (fx.t - started) as f32;
        if !(0. ..0.52).contains(&age) {
            continue;
        }
        let from = (world - fx.cam) * fx.zoom + s * 0.5;
        let control = from.lerp(&bag, 0.45) + v(64., -100.);
        let f = age / 0.52;
        let p = ribbon(d, from, control, bag, f * f, 0xffca43);
        d.pickup("gold", p, 21. - 9. * f, age * 2.8);
    }
    if !g.resting && g.tumble <= 0. {
        let side = v(fx.heading.cos(), fx.heading.sin());
        let color = if warning.is_some() { accent } else { 0xffde4c };
        for start in g.impulses {
            let age = (fx.t - start) as f32;
            if !(0. ..0.36).contains(&age) {
                continue;
            }
            let f = (age / 0.28).min(1.);
            let center = fx.lead - v(0., 25.) * fx.zoom;
            let elbow = tip.lerp(&center, 0.53) + v(83., -32.);
            if f < 0.64 {
                ribbon(d, tip, elbow, center, f, color);
            } else {
                let split = tip
                    .lerp(&elbow, 0.64)
                    .lerp(&elbow.lerp(&center, 0.64), 0.64);
                for sign in [-1., 1.] {
                    let wing = fx.lead + side * sign * 40. * fx.zoom;
                    if f < 1. {
                        ribbon(
                            d,
                            split,
                            center + side * (sign * 48.),
                            wing,
                            (f - 0.64) / 0.36,
                            color,
                        );
                    } else {
                        let fade = (0.36 - age) / 0.08;
                        d.dot(wing, 16. * fx.zoom, color, 0.44 * fade);
                        d.dot(wing, 5. * fx.zoom, WHITE, 0.88 * fade);
                    }
                }
            }
        }
    }
    if g.id != 0 {
        let scale = 20. * fx.zoom / crate::flyway::km(g.pos(), g.pos() + v(1., 0.));
        let p = v(22., s.y - 26.);
        d.panel(
            p + v(scale * 0.5, -18.),
            v(scale + 31., 67.),
            13.,
            0x102c3c,
            0.84,
        );
        d.label("Tab   /   Map", p + v(scale * 0.5, -32.), 16., 0xffe29a);
        d.label("20 km", p + v(scale * 0.5, -12.), 14., WHITE);
        d.line(p, p + v(scale, 0.), 2., WHITE, 1.);
        for x in [0., scale] {
            d.line(p + v(x, 0.), p + v(x, -5.), 2., WHITE, 1.);
        }
    }
    let (task, goal) = g.objective();
    let extra = if g.id != 0 {
        let km = crate::flyway::km(g.pos(), goal);
        if task.starts_with("Gather") {
            format!("{}/3   {:.1} km", g.sticks, km)
        } else {
            format!("{km:.1} km")
        }
    } else if task.starts_with("Gather") {
        format!("{} / 3", g.sticks)
    } else {
        format!("{} m", ((g.pos() - goal).norm() * 0.1).round() as u32)
    };
    let status = if let Some(target) = g.recovery {
        if (target - g.pos()).norm() > 0.01 {
            "Exhausted! Swimming ashore"
        } else {
            "Resting until 30% energy"
        }
    } else if g.tumble > 0. {
        "Caught! Regain your bearings"
    } else if g.hatch.is_some() {
        "Hold Space or A to hatch"
    } else if g.shark().is_some() {
        "Shark! Take off now"
    } else if g.message.1 > 0. {
        g.message.0
    } else if g.south && g.resting && g.on("store") {
        "Stay here until spring"
    } else if g.resting && g.land_rate() == 0. {
        "Water gives no energy. Take off!"
    } else if g.resting && g.energy < 0.99 {
        "Resting on land"
    } else if warning.is_some() && g.land_rate() > 0. {
        "Release direction and tap Space or A"
    } else if g.energy < 0.54 && g.land_rate() > 0. {
        "Land here to recover"
    } else if warning.is_some() {
        if g.birds.len() > 1 {
            "Reach land or a bird will leave"
        } else if g.feathers > 0 {
            "Reach land to save a feather"
        } else {
            "No feathers left! Find land now"
        }
    } else if let Some(storm) = g.approaching_storm() {
        if storm.kind == 2 {
            "Typhoon ahead! Avoid the spiral"
        } else {
            "Lightning ahead! Turn or land"
        }
    } else if g.raining {
        "Rain slows you down"
    } else if g.soaring {
        "Soaring    /    Tap X to flap"
    } else if g.energy < 0.54 && g.guide {
        "Plan a stop at the green +"
    } else if g.lesson < 4 {
        "Tap arrows to flap    /    Release to soar    /    Space to land"
    } else {
        ""
    };
    if g.guide || !status.is_empty() {
        let p = v(
            s.x * 0.5,
            if g.pos().y > g.route().h - 125. {
                s.y - 162.
            } else {
                s.y - 49.
            },
        );
        if let Some(w) = warning {
            d.panel(p, v(539., 73.), 24., accent, 0.75 + 0.25 * w.pulse());
        }
        d.panel(p, v(535., 69.), 22., 0x173640, 0.93);
        let title = if g.recovery.is_some() {
            format!("Recovering   {:.0}%", 100. * g.energy)
        } else if let Some(t) = g.hatch {
            format!("Hatching   {}%", (100. * t / INCUBATION) as usize)
        } else if let Some(w) = warning {
            if g.land_rate() > 0. {
                "Land here to recharge".to_owned()
            } else if w.critical {
                "Energy critical".to_owned()
            } else {
                "Low energy".to_owned()
            }
        } else if g.guide {
            format!("{task}    /    {extra}")
        } else {
            status.to_owned()
        };
        d.label(
            &title,
            p - v(0., 13.),
            24.,
            if warning.is_some() { accent } else { WHITE },
        );
        let stats = format!(
            "{}    /    Year {}    /    Flock {} of {}    /    Energy {}%",
            g.season_name(),
            g.year,
            g.birds.len(),
            g.route().goal,
            (100. * g.energy.max(0.)).round() as u32
        );
        d.label(
            if status.is_empty() || (!g.guide && warning.is_none()) {
                &stats
            } else {
                status
            },
            p + v(0., 14.),
            19.,
            0xffefd5,
        );
    }
}
#[test]
fn original_buttons_and_actions() {
    let mut g = Game::new(0, 745, crate::audio::Sound::new());
    g.menu();
    for mode in [
        Mode::Menu,
        Mode::Arcade,
        Mode::Settings,
        Mode::Info,
        Mode::Shop,
        Mode::Pause,
        Mode::Won,
    ] {
        g.mode = mode;
        for s in [v(1040., 1250.), v(1422., 800.)] {
            let mut seen = vec![false; g.choices()];
            for part in layout(s, mode, 35.) {
                if let Some(i) = action(mode, part.name) {
                    assert_eq!(choice(s, &g, part.p), Some(i), "{mode:?} {}", part.name);
                    seen[i] = true;
                }
            }
            assert!(seen.iter().all(|b| *b));
        }
    }
    g.menu();
    g.select = 1;
    g.activate();
    assert_eq!(g.mode, Mode::Arcade);
    g.select = 2;
    g.activate();
    assert_eq!((g.mode, g.id), (Mode::Fly, 3));
}

#[test]
fn responsive_lobby_controls() {
    let mut game = Game::new(0, 745, crate::audio::Sound::new());
    game.menu();
    for s in [
        v(1040., 1849.),
        v(1040., 1040.),
        v(1040., 850.),
        v(1040., 800.),
        v(1280., 800.),
        v(1422., 800.),
        v(1920., 800.),
        v(2844., 800.),
    ] {
        let mut count = 0;
        for part in layout(s, Mode::Menu, 35.) {
            if let Some(id) = action(Mode::Menu, part.name) {
                let bound = part.size * 0.54;
                assert!((part.p - bound).min() > 0. && (s - part.p - bound).min() > 0.);
                assert_eq!(choice(s, &game, part.p), Some(id));
                count += 1;
            }
        }
        assert_eq!(count, 4);
    }
}
