use crate::{
    controls::{self, Icon, CREAM, GOLD, INK},
    game::*,
    gpu::{Draw, Face, WHITE},
    scene::{sample, Part},
    v, V,
};
use std::sync::atomic::Ordering::Relaxed;
const DARK: u32 = 0x23322c;
const BUTTONS: &[&str] = &["story", "arcade", "tutorial", "setting", "info"];
fn layout(s: V, mode: Mode, t: f32) -> impl Iterator<Item = Part> {
    let c = s * 0.5;
    let k = (s.y / 1280.).min(s.x / 800.);
    let (name, center, scale) = match mode {
        Mode::Menu | Mode::Story => ("lobby", c + v(-400., 640.) * k, k),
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
    sample(name, t, center, scale, 0.)
        .flat_map(move |part| {
            let story = (mode == Mode::Menu && part.name == "tutorial").then(|| {
                let mut button = part;
                button.name = "story";
                button
            });
            [Some(part), story].into_iter().flatten()
        })
        // The two Cocos knob positions are now a single touch target.
        .filter(|part| !matches!(part.name, "m-off" | "s-off"))
        .map(move |mut part| {
            if matches!(part.name, "m-on" | "s-on") {
                let k = part.size.y / 50.;
                let travel = if mode == Mode::Pause { 97. } else { 106. };
                part.p.x += 0.5 * travel * k;
                part.size = v(travel + 50., 56.) * k;
            }
            if mode == Mode::Menu {
                crate::title::Layout::new(s).place(s, &mut part);
            }
            // Reuse the old support button beside the credits on platforms
            // where the policy can open in the system browser.
            if mode == Mode::Info {
                let k = (s.y / 800.).min(s.x / 760.);
                let y = match part.name {
                    "feathermangame" => -315.,
                    "hagao" => -280.,
                    "logo_hagao_1" => -215.,
                    "Thanks to" => -155.,
                    "people" => -33.,
                    "team" => 155.,
                    "coco" => 293.,
                    _ => 0.,
                };
                part.p = c + v(0., y) * k;
                part.size *= k;
                if Game::INFO_LINK {
                    match part.name {
                        "coco" => part.p = c + v(-149., 300.) * k,
                        "support" => {
                            part.p = c + v(140., 300.) * k;
                            part.size = v(284., 80.) * k;
                        }
                        _ => (),
                    }
                }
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
        Mode::Info if Game::INFO_LINK => &["back", "support"],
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
    if g.mode == Mode::Story {
        return crate::storybook::choice(s, &g.story, p);
    }
    if g.mode == Mode::Fly {
        if (p - pause_center(s)).norm() < 45. * hud_scale(s) {
            return Some(0);
        }
        if ((p - zoom_center(s)).abs() - ZOOM_SIZE * (0.5 * map_scale(s))).max() <= 4. {
            return Some(2);
        }
        return (g.id != 0
            && ((p - map_center(s)).abs() - MAP_SIZE * (0.5 * map_scale(s))).max() <= 3.)
            .then_some(1);
    }
    layout(s, g.mode, 35.).find_map(|part| {
        let id = action(g.mode, part.name)?;
        let offset = (p - part.p).abs() - part.size.abs() * 0.5;
        if g.mode == Mode::Menu && id < 3 {
            // Share the gap at its midpoint, even on narrow displays.
            let padding = v(10., 6.5) * (part.size.y / 101.);
            return ((offset - padding).max() <= 0.).then_some(id);
        }
        (offset.max() <= 6.).then_some(id)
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
    for part in layout(s, Mode::Menu, 35.) {
        let Some(index) = action(Mode::Menu, part.name) else {
            continue;
        };
        let selected = g.mode == Mode::Menu && index == g.select;
        let (p, size) = (part.p, part.size);
        match part.name {
            "setting" => controls::icon(d, p, size, Icon::Settings, selected),
            "info" => controls::icon(d, p, size, Icon::Info, selected),
            _ => {
                let label = match part.name {
                    "story" => g.story.label(),
                    "arcade" => "Arcade",
                    _ => "Tutorial",
                };
                controls::button(d, p, size, label, selected);
            }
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
    let credit_scale = (d.size.y / 800.).min(d.size.x / 760.);
    if g.mode == Mode::Info {
        d.panel(
            c,
            v(666., 732.) * credit_scale,
            38. * credit_scale,
            0x9fcbbe,
            1.,
        );
        d.panel(
            c,
            v(660., 726.) * credit_scale,
            35. * credit_scale,
            0x143441,
            1.,
        );
        for y in [69., 243.] {
            let p = c + v(0., y) * credit_scale;
            let end = v(117., 0.) * credit_scale;
            d.line(p - end, p + end, 2. * credit_scale, 0x9fcbbe, 0.6);
        }
    }
    let tick = if g.mode == Mode::Won && age > 0.25 {
        15. + (age * 60. - 15.) % 60.
    } else {
        age * 60.
    };
    for part in layout(d.size, g.mode, tick) {
        let n = part.name;
        let p = part.p;
        if n == "support" && !Game::INFO_LINK {
            continue;
        }
        if let Some(index) = action(g.mode, n) {
            let selected = g.select == index;
            let size = part.size.abs();
            match n {
                "m-on" | "s-on" => {
                    let enabled = if n == "m-on" {
                        &g.sound.music
                    } else {
                        &g.sound.effects
                    };
                    controls::toggle(d, p, size, enabled.load(Relaxed), selected);
                }
                "support" => controls::button(d, p, size, "Privacy Policy", selected),
                "feather1" | "feather2" | "feather3" => {
                    controls::feather_pack(d, p, size, DEALS[index - 1], selected)
                }
                "hatching" | "juvenile" | "aviator" => {
                    let label = crate::routes::ROUTES[index + 1].name;
                    controls::button(d, p, size, label, selected);
                }
                _ => {
                    let symbol = match n {
                        "back" => Icon::Back,
                        "play" => Icon::Resume,
                        "retry" => Icon::Retry,
                        "home" => Icon::Home,
                        "go" if g.id < 3 => Icon::Resume,
                        "go" => Icon::Retry,
                        _ => Icon::Close,
                    };
                    controls::icon(d, p, size, symbol, selected);
                }
            }
            continue;
        }
        if g.mode == Mode::Settings && n == "Sprite_1" {
            controls::audio_panel(d, p, part.size, false);
        } else {
            part.paint(d);
            if g.mode == Mode::Pause && n == "pause" {
                controls::audio_panel(d, p, part.size, true);
            }
        }
        if tick < 13. && g.mode != Mode::Info {
            continue;
        }
        match (g.mode, n) {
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
                let heading = matches!(n, "Thanks to" | "hagao");
                let h = match n {
                    "hagao" => 35.,
                    "Thanks to" => 27.,
                    "coco" => 18.,
                    _ => 21.,
                };
                for (i, line) in lines.iter().enumerate() {
                    d.text(
                        part.font,
                        line,
                        p + v(0., (i as f32 - (lines.len() - 1) as f32 * 0.5) * 23.) * credit_scale,
                        v(590., h) * credit_scale,
                        if heading { 0xffdc83 } else { WHITE },
                    );
                }
            }
            _ => (),
        }
    }
    if g.mode == Mode::Shop {
        let wallet = c + v(40., 248.);
        controls::plaque(d, wallet, v(347., 54.), 24., RIM);
        d.text(
            Face::Vanilla,
            &format!("{} coins    /    {} feathers", g.coins, g.feathers),
            wallet,
            v(304., 25.),
            CREAM,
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

const MAP_SIZE: V = V::new(192., 84.);
const ZOOM_SIZE: V = V::new(158., 88.);
const RIM: u32 = 0xa4dcca;
pub fn hud_scale(s: V) -> f32 {
    (s.y / 1000.).clamp(1., 1.36)
}
fn pause_center(s: V) -> V {
    v(s.x, 0.) + v(-58., 58.) * hud_scale(s)
}
fn map_scale(s: V) -> f32 {
    hud_scale(s).min(1.1)
}
fn tall(s: V) -> bool {
    s.y > s.x
}
fn map_center(s: V) -> V {
    if tall(s) {
        pause_center(s) - v(58. * hud_scale(s) + MAP_SIZE.x * 0.5 * map_scale(s), 0.)
    } else {
        v(18. + MAP_SIZE.x * 0.5, s.y - 60.)
    }
}

fn zoom_center(s: V) -> V {
    if tall(s) {
        v(s.x - 102. * map_scale(s), 171. * hud_scale(s))
    } else {
        v(s.x - 108. * map_scale(s), s.y - 60.)
    }
}

fn zoom_button(d: &mut Draw, zoom: FlightZoom) {
    let p = zoom_center(d.size);
    d.ui_group(p, map_scale(d.size), |d| {
        controls::plaque(d, p, ZOOM_SIZE, 26., RIM);
        let lens = p - v(42., 5.);
        d.line(lens + v(12., 12.), lens + v(24., 24.), 8., RIM, 1.);
        d.dot(lens, 19., RIM, 1.);
        d.dot(lens, 14., 0x153b40, 1.);
        d.label(zoom.label(), p + v(24., 0.), 34., CREAM);
    });
}

fn map_button(d: &mut Draw, g: &Game, zoom: f32) {
    let p = map_center(d.size);
    let units = zoom / map_scale(d.size) / crate::flyway::km(g.pos(), g.pos() + v(1., 0.));
    let (scale, distance) = if units * 20. <= MAP_SIZE.x - 24. {
        (units * 20., "20 km")
    } else {
        (units * 10., "10 km")
    };
    controls::plaque(d, p, MAP_SIZE, 26., RIM);
    let label = p - v(0., 15.);
    if g.touch_controls {
        d.label("Map", label, 30., CREAM);
    } else {
        d.label("Map", label - v(25., 0.), 30., CREAM);
        let key = label + v(36., 0.);
        d.panel(key, v(45., 24.), 7., RIM, 1.);
        d.label("Tab", key, 21., INK);
    }
    let center = p + v(0., 18.);
    for sign in [-1., 1.] {
        let end = center + v(sign * scale * 0.5, 0.);
        d.line(end, end - v(0., 6.), 2.5, RIM, 1.);
        d.line(end, center, 2.5, RIM, 1.);
    }
    d.panel(center, v(58., 20.), 5., 0x153b40, 1.);
    d.label(distance, center - v(0., 2.), 19., RIM);
}

// Each paid wingbeat lights the meter briefly. Take the brightest pulse
// so the quick beats on takeoff blend without adding up to a white flash.
fn drain_pulse(g: &Game, t: f64) -> f32 {
    if g.wing_hints()
        || g.resting
        || g.tumble > 0.
        || g.mode != Mode::Fly
        || g.warning.is_some()
        || g.charge_glow(t) > 0.
    {
        return 0.;
    }
    g.impulses
        .iter()
        .map(|start| {
            let age = (t - start) as f32;
            let f = (age / 0.04).min((0.27 - age) / 0.23).clamp(0., 1.);
            f * f * (3. - 2. * f)
        })
        .fold(0., f32::max)
}

// Return the actual end of the animated fill, so flaps originate there.
fn energy(d: &mut Draw, g: &Game, meter: f32, warning: Option<Warning>, accent: u32, t: f64) -> V {
    let glow = g.charge_glow(t);
    let beat = drain_pulse(g, t);
    let age = g.charge_age(t);
    let pulse = 0.5 - 0.5 * (age * std::f32::consts::TAU * 1.65).cos();
    let origin = v(194., 50.);
    let width = 193.;
    let center = origin + v(width * 0.5, 0.);
    let fill = width * meter.clamp(0., 1.);
    let tip = origin + v(fill, 0.);
    if beat > 0. {
        for pad in [12., 22.] {
            d.panel(
                center,
                v(width + pad, 28. + pad),
                14. + pad * 0.5,
                GOLD,
                0.22 * beat,
            );
        }
    }
    if glow > 0. && warning.is_none() {
        for pad in [10., 18., 26.] {
            d.panel(
                center,
                v(width + pad, 28. + pad),
                14. + pad * 0.5,
                0x53ffbd,
                glow * (0.08 + pulse * 0.11),
            );
        }
    }
    let color = if let Some(alert) = warning {
        for pad in [8., 16., 24.] {
            d.panel(
                center,
                v(width + pad, 28. + pad),
                14. + pad * 0.5,
                accent,
                0.09 + 0.16 * alert.pulse(),
            );
        }
        accent
    } else if g.energy < LOW_ENERGY {
        0x85edb2
    } else {
        0xffcf45
    };
    d.panel(
        center,
        v(width + 6., 34.),
        17.,
        if warning.is_some() { accent } else { RIM },
        1.,
    );
    d.panel(center, v(width + 2., 30.), 15., 0x09282f, 1.);
    if let Some(alert) = warning {
        // Keep the warning readable even at zero fill.
        d.panel(
            center,
            v(width + 2., 30.),
            15.,
            accent,
            0.08 + 0.24 * alert.pulse(),
        );
    }
    if fill > 1. {
        let mid = origin + v(fill * 0.5, 0.);
        d.panel(mid, v(fill, 26.), 13f32.min(fill * 0.5), color, 1.);
        if beat > 0. {
            d.panel(mid, v(fill, 26.), 13f32.min(fill * 0.5), CREAM, 0.27 * beat);
            let edge = tip - v(10f32.min(fill * 0.5), 0.);
            d.dot(edge, 12. + 6. * beat, GOLD, 0.36 * beat);
            d.dot(edge, 7. * beat, WHITE, 0.85 * beat);
        }
        if glow > 0. {
            d.charge_fill(mid, fill, age, glow);
        }
        if fill > 14. {
            d.panel(mid - v(0., 6.), v(fill - 10., 8.), 4., 0xfffcde, 0.47);
        }
    }
    for i in 1..4 {
        let q = origin + v(width * i as f32 * 0.25, 0.);
        d.line(q - v(0., 12.), q + v(0., 12.), 2., INK, 0.34);
    }
    if glow > 0. {
        let q = tip - v(6f32.min(fill * 0.5), 0.);
        d.dot(q, 12. + 6. * pulse, 0x76ffd7, 0.32 * glow);
        d.tinted(
            "star",
            q,
            v(32., 52.) * (0.78 + 0.25 * pulse),
            0.,
            glow,
            WHITE,
        );
    }
    let active = glow > 0.25 && warning.is_none();
    let bolt = origin - v(16., 0.);
    if let Some(alert) = warning.filter(|_| !g.wing_hints()) {
        d.dot(bolt, 14. + 2. * alert.pulse(), accent, 1.);
        d.label(if alert.critical { "!!" } else { "!" }, bolt, 24., INK);
    } else {
        controls::bolt(d, bolt, if active { 0x92ffca } else { color });
    }
    d.text(
        Face::Vanilla,
        &format!("{:.0}%", 100. * g.energy),
        v(428., 50.),
        v(66., 28. + 2. * glow * pulse),
        if warning.is_some() {
            accent
        } else if active {
            0x99ffda
        } else {
            CREAM
        },
    );
    tip
}

fn counters(d: &mut Draw, g: &Game, pop: f32) -> V {
    let chapter = if g.story.active {
        format!("Story {}", g.story.stage().chapter().0)
    } else {
        g.route().name.to_owned()
    };
    d.flock_portrait(v(85., 44.), 112.);
    d.panel(v(85., 72.), v(112., 28.), 13., RIM, 1.);
    d.text(Face::Vanilla, &chapter, v(85., 72.), v(102., 23.), INK);
    let n = g.birds.len();
    d.text(
        Face::Vanilla,
        &format!("{n} {}", if n == 1 { "bird" } else { "birds" }),
        v(85., 106.),
        v(107., 27.),
        CREAM,
    );
    d.line(v(151., 36.), v(151., 112.), 2., RIM, 0.5);
    let feather = v(187., 100.);
    let coin = v(337., 100.);
    for (p, value, pulse) in [(feather, g.feathers, 0.), (coin, g.coins, pop)] {
        let center = p + v(49., 0.);
        d.panel(center, v(138., 40.), 20., 0x0b2a31, 1.);
        d.panel(center, v(134., 36.), 18., 0xe7f4e9, 1.);
        d.text(
            Face::Vanilla,
            &value.to_string(),
            p + v(65., 0.),
            v(84., 29. + 4. * pulse),
            INK,
        );
    }
    controls::feather(d, feather, 1., -0.4);
    d.dot(coin, 24. + 10. * pop, GOLD, pop * 0.50);
    d.pic(controls::COIN, coin, 49. + 8. * pop, 0., 1.);
    coin
}

pub fn hud(d: &mut Draw, g: &Game, fx: Feedback) {
    let meter = g.previous_meter + (g.meter - g.previous_meter) * fx.alpha;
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
    let rim = if warning.is_some() { accent } else { RIM };
    let k = hud_scale(s);
    let (tip, bag) = d.ui_group(V::zeros(), k, |d| {
        controls::plaque(d, v(248., 74.), v(460., 116.), 34., rim);
        (
            energy(d, g, meter, warning, accent, fx.t) * k,
            counters(d, g, pop) * k,
        )
    });
    controls::icon(d, pause_center(s), V::repeat(78. * k), Icon::Pause, false);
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
    // Reverse the flap trail while resting. Stop emitting once full, but
    // let the final spark reach the moving end of the fill.
    if g.wing_hints()
        && g.resting
        && g.hatch.is_none()
        && g.charge_glow(fx.t) > 0.
        && g.land_rate() > 0.
    {
        if let Some((f, side)) = g.charge_spark(fx.t) {
            let from = fx.lead + v(38. * side, 6.) * fx.zoom;
            let elbow = from.lerp(&tip, 0.46) + v(82. * side, -54.);
            let p = ribbon(d, from, elbow, tip, f * f, 0x78ffbd);
            d.tinted("star", p, v(28., 40.), 0., 1., WHITE);
        }
    }
    if g.wing_hints() && !g.resting && g.tumble <= 0. {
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
    zoom_button(d, g.zoom);
    if g.id != 0 {
        d.ui_group(map_center(s), map_scale(s), |d| map_button(d, g, fx.zoom));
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
    // A rest stop can be far from the current objective.
    let rest;
    let status = if let Some(target) = g.recovery {
        if (target - g.pos()).norm() > 0.01 {
            "Exhausted! Swimming ashore"
        } else {
            "Resting until 30% energy"
        }
    } else if g.tumble > 0. {
        "Caught! Regain your bearings"
    } else if g.hatch.is_some() {
        if g.touch_controls {
            "Touch and hold to hatch"
        } else {
            "Hold Space or A to hatch"
        }
    } else if g.shark().is_some() {
        "Shark! Take off now"
    } else if g.message.1 > 0. {
        g.message.0
    } else if g.south && g.resting && g.on("store") {
        "Stay here until spring"
    } else if g.resting && g.nearby_wetland().is_some() {
        if g.energy < 0.99 {
            "Recharging at the wetland"
        } else {
            "Resting at the wetland"
        }
    } else if g.resting && g.land_rate() == 0. {
        if g.floating(g.pos()) {
            "Open water. Find land or wetlands"
        } else {
            "Wading. Move inland to recharge"
        }
    } else if g.resting && g.id != 0 && g.guide && g.landed_at >= 0. {
        let city = g
            .map
            .areas
            .iter()
            .find(|area| area.kind == "city" && area.contains(g.pos()))
            .and_then(|area| area.name.strip_prefix("geo-"));
        rest = city.map_or_else(
            || "Resting on land".to_owned(),
            |name| format!("Resting in {name}"),
        );
        &rest
    } else if g.resting && g.energy < 0.99 {
        "Resting on land"
    } else if warning.is_some() && g.land_rate() > 0. {
        if g.touch_controls {
            "Lift your finger, then tap to land"
        } else {
            "Release direction and tap Space or A"
        }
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
        if g.touch_controls {
            "Soaring    /    Swipe to flap"
        } else {
            "Soaring    /    Tap X to flap"
        }
    } else if g.energy < 0.54 && g.guide {
        "Plan a stop at the green +"
    } else if g.lesson < 4 {
        if g.touch_controls {
            "Drag to fly    /    Lift to glide    /    Tap to land"
        } else {
            "Tap arrows to flap    /    Release to soar    /    Space to land"
        }
    } else {
        ""
    };
    if g.guide || !status.is_empty() {
        let scale = if tall(s) {
            (s.y / 960.).clamp(1., 1.54)
        } else {
            1.
        };
        let p = v(
            s.x * 0.5,
            if g.pos().y > g.route().h - 125. {
                s.y - 162. * scale
            } else {
                s.y - 60. * scale
            },
        );
        d.ui_group(p, scale, |d| {
            if let Some(w) = warning {
                d.panel(p, v(568., 94.), 31., accent, 0.42 + 0.55 * w.pulse());
            }
            controls::plaque(d, p, v(558., 84.), 26., rim);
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
                task.to_owned()
            } else {
                status.to_owned()
            };
            let route = g.guide && warning.is_none() && g.recovery.is_none() && g.hatch.is_none();
            let head = p - v(0., 16.);
            if route {
                let bearing = (goal - g.pos())
                    .try_normalize(24.)
                    .filter(|_| g.direction_arrows());
                if let Some(dir) = bearing {
                    let size = if g.story.leader() { 0.5 } else { 0.62 };
                    controls::bearing(d, head - v(234., 0.), dir, size);
                }
                let inset = if bearing.is_some() { 42. } else { 0. };
                d.text(
                    Face::Vanilla,
                    &title,
                    head - v(72. - inset * 0.5, 0.),
                    v(360. - inset, 28.),
                    CREAM,
                );
                d.line(head + v(116., -8.), head + v(116., 8.), 2., RIM, 0.65);
                d.text(
                    Face::Vanilla,
                    &extra,
                    head + v(189., 0.),
                    v(130., 25.),
                    GOLD,
                );
            } else {
                d.text(
                    Face::Vanilla,
                    &title,
                    head,
                    v(510., 28.),
                    if warning.is_some() { accent } else { CREAM },
                );
            }
            let stats = if g.story.solo() {
                format!("Follow Featherman    /    {}", g.season_name())
            } else if g.story.active && g.story.stage() == crate::story::Stage::Legacy {
                "Pass the mask on at the wetland".to_owned()
            } else if g.story.active {
                format!(
                    "{}    /    Bring {} birds home",
                    g.season_name(),
                    crate::story::KEEP
                )
            } else {
                format!(
                    "{}    /    Year {}    /    Flock {} of {}",
                    g.season_name(),
                    g.year,
                    g.birds.len(),
                    g.route().goal
                )
            };
            d.text(
                crate::gpu::Face::Vanilla,
                if status.is_empty() || (!g.guide && warning.is_none()) {
                    &stats
                } else {
                    status
                },
                p + v(0., 16.),
                v(517., 22.),
                RIM,
            );
        });
    }
}
#[test]
fn energy_feedback_follows_the_flight_and_actual_beats() {
    let mut g = Game::new(0, 745, crate::audio::Sound::new());
    g.tick(v(0., -1.), false);
    assert!(g.wing_hints());
    assert_eq!(drain_pulse(&g, g.time + 0.04), 0.);
    g.guide = false;
    assert!(!g.wing_hints());
    assert!(drain_pulse(&g, g.time + 0.04) > 0.99);
    g.guide = true;
    for id in 1..=3 {
        g.start(id);
        assert!(!g.wing_hints());
        assert_eq!(drain_pulse(&g, g.time), 0.);
        g.tick(v(0., -1.), false);
        assert!(drain_pulse(&g, g.time + 0.04) > 0.99);
        assert_eq!(drain_pulse(&g, g.time + 0.28), 0.);
        g.warning = Some(Warning {
            age: 0.,
            critical: true,
        });
        assert_eq!(drain_pulse(&g, g.time + 0.04), 0.);
        g.warning = None;
        g.activate();
        assert_eq!(drain_pulse(&g, g.time + 0.04), 0.);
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
                if id < 3 {
                    for sign in [-1., 1.] {
                        let edge = part.p + v(0., sign * part.size.y * 0.5325);
                        assert_eq!(choice(s, &game, edge), Some(id));
                    }
                }
                count += 1;
            }
        }
        assert_eq!(count, 5);
    }
}

#[test]
fn backing_out_restores_the_selected_button() {
    let mut g = Game::new(0, 745, crate::audio::Sound::new());
    g.menu();
    for id in 0..g.choices() {
        g.select = id;
        g.activate();
        if g.mode == Mode::Fly {
            g.back();
            g.select = 2; // Home in the pause menu
            g.activate();
        } else {
            g.back();
        }
        assert_eq!((g.mode, g.select), (Mode::Menu, id));
    }
}

#[test]
fn flight_targets_follow_the_layout() {
    let mut g = Game::new(1, 745, crate::audio::Sound::new());
    for size in [
        v(1040., 800.),
        v(1422., 800.),
        v(1731., 800.),
        v(1040., 1040.),
        v(1040., 1050.),
        v(1040., 1849.),
    ] {
        let map = map_center(size);
        let pause = pause_center(size);
        let half = MAP_SIZE * (map_scale(size) * 0.5);
        assert_eq!(choice(size, &g, pause), Some(0));
        assert_eq!(choice(size, &g, map), Some(1));
        let zoom = zoom_center(size);
        let bounds = ZOOM_SIZE * (0.5 * map_scale(size));
        assert_eq!(choice(size, &g, zoom), Some(2));
        assert!((zoom - bounds).min() > 0. && (size - zoom - bounds).min() > 0.);
        if tall(size) {
            assert!(zoom.y - bounds.y > map.y + half.y);
        } else {
            assert!(zoom.x - bounds.x > size.x * 0.5 + 279.);
        }
        assert_eq!(choice(size, &g, size * 0.5), None);
        for sign in [-1., 1.] {
            let edge = map + v(sign * half.x, 0.);
            assert_eq!(choice(size, &g, edge), Some(1));
        }
        assert!((map - half).min() > 0. && (size - map - half).min() > 0.);
        if tall(size) {
            assert!(map.x - half.x > 478. * hud_scale(size));
            assert!(map.x + half.x < pause.x - 45. * hud_scale(size));
        } else {
            assert!(map.x + half.x < size.x * 0.5 - 279.);
        }
    }
    g.start(0);
    let s = v(1040., 1849.);
    assert_eq!(choice(s, &g, map_center(s)), None);
    assert_eq!(choice(s, &g, zoom_center(s)), Some(2));
}

#[test]
fn audio_switches_are_one_target_each() {
    let mut g = Game::new(0, 745, crate::audio::Sound::new());
    for mode in [Mode::Settings, Mode::Pause] {
        g.mode = mode;
        let s = v(1280., 800.);
        let switches: Vec<_> = layout(s, mode, 35.)
            .filter(|part| part.name.ends_with("-on"))
            .collect();
        assert_eq!(switches.len(), 2);
        for part in switches {
            for side in [-0.39, 0., 0.39] {
                assert_eq!(
                    choice(s, &g, part.p + v(side * part.size.x, 0.)),
                    action(mode, part.name)
                );
            }
        }
    }
}
