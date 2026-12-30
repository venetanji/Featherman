// One family of enamel controls for the lobby, popups, book and flight HUD.
use crate::{
    gpu::{Draw, Face},
    v, V,
};
use std::f32::consts::TAU;

pub const CREAM: u32 = 0xfff4de;
pub const INK: u32 = 0x123c39;
pub const GOLD: u32 = 0xffda77;
pub const COIN: &str = "spritesheets/collectibles/gold/gold4a.png";

// Two offset ink contours reproduce the original Vanilla lettering.
fn lettering(d: &mut Draw, label: &str, p: V, bounds: V) {
    let pen = bounds.y * 0.027;
    for (offset, color) in [(v(1.1, 1.3), 0x20342c), (V::zeros(), 0x176143)] {
        for j in 0..10 {
            let a = j as f32 * TAU / 10.;
            let q = p + (offset + v(a.cos(), a.sin())) * pen;
            d.text(Face::Vanilla, label, q, bounds, color);
        }
    }
    d.text(Face::Vanilla, label, p, bounds, CREAM);
}

pub fn button(d: &mut Draw, p: V, size: V, label: &str, selected: bool) {
    if size.min() < 2. {
        return;
    }
    d.mint_button(p, size, selected);
    let h = size.y;
    let text = v(size.x - 0.51 * h, 0.66 * h);
    lettering(d, label, p - v(0.009, 0.022) * h, text);
}

pub enum Icon {
    Settings,
    Info,
    Pause,
    Resume,
    Retry,
    Home,
    Back,
    Close,
}
pub fn icon(d: &mut Draw, p: V, size: V, symbol: Icon, selected: bool) {
    if size.min() < 3. {
        return;
    }
    d.mint_button(p, size, selected);
    let k = size.min() / 72.;
    // Round-ended strokes stay legible on the smaller corner controls.
    for (width, color) in [(11., INK), (6., CREAM)] {
        let center = p - v(0., 1.5) * k;
        let mut stroke = |points: &[V]| {
            for edge in points.windows(2) {
                d.line(
                    center + edge[0] * k,
                    center + edge[1] * k,
                    width * k,
                    color,
                    1.,
                );
            }
        };
        match symbol {
            Icon::Info => {
                stroke(&[v(-3., -2.), v(1., -2.), v(1., 15.)]);
                stroke(&[v(-4., 15.), v(6., 15.)]);
                d.dot(center - v(0., 13.) * k, (width * 0.5 + 1.) * k, color, 1.);
            }
            Icon::Pause => {
                for x in [-8., 8.] {
                    stroke(&[v(x, -12.), v(x, 12.)]);
                }
            }
            Icon::Resume => {
                stroke(&[v(-8., -14.), v(14., 0.), v(-8., 14.), v(-8., -14.)]);
                if color == CREAM {
                    stroke(&[
                        v(-6., -9.),
                        v(8., 0.),
                        v(-6., 9.),
                        v(-6., -9.),
                        v(1., 0.),
                        v(-5., 6.),
                        v(-5., 0.),
                        v(3., 0.),
                    ]);
                }
            }
            Icon::Close => {
                for y in [-11., 11.] {
                    stroke(&[v(-11., y), v(11., -y)]);
                }
            }
            Icon::Back => {
                stroke(&[v(-3., -12.), v(-15., 0.), v(-3., 12.)]);
                stroke(&[v(-14., 0.), v(15., 0.)]);
            }
            Icon::Home => {
                stroke(&[v(-17., -1.), v(0., -15.), v(17., -1.)]);
                stroke(&[v(-12., -4.), v(-12., 13.), v(12., 13.), v(12., -4.)]);
                stroke(&[v(0., 13.), v(0., 5.)]);
            }
            Icon::Settings => {
                for i in 0..8 {
                    let a = i as f32 * TAU / 8.;
                    let axis = v(a.sin(), a.cos());
                    stroke(&[axis * 12., axis * 17.]);
                }
                let ring: [V; 29] = std::array::from_fn(|i| {
                    let a = i as f32 * TAU / 28.;
                    v(a.sin(), a.cos()) * 11.
                });
                stroke(&ring);
            }
            Icon::Retry => {
                let arc: [V; 31] = std::array::from_fn(|i| {
                    let a = 0.28 + i as f32 * 0.175;
                    v(a.cos(), a.sin()) * 14.
                });
                stroke(&arc);
                stroke(&[v(12., -17.), v(12., -7.), v(2., -7.)]);
            }
        }
    }
}

pub fn toggle(d: &mut Draw, p: V, size: V, on: bool, selected: bool) {
    if size.min() < 2. {
        return;
    }
    let k = size.y / 56.;
    let side = if on { 1. } else { -1. };
    let edge = size.x * 0.5 - 28. * k;
    if selected {
        d.panel(p, size + V::repeat(9. * k), 32. * k, GOLD, 1.);
    }
    d.panel(p, size, 28. * k, INK, 1.);
    d.panel(
        p,
        size - V::repeat(6. * k),
        25. * k,
        if on { 0x26745c } else { 0x485862 },
        1.,
    );
    let knob = p + v(side * edge, 0.);
    d.dot(knob, 21. * k, if on { GOLD } else { CREAM }, 1.);
    d.dot(knob - v(6., 7.) * k, 5. * k, 0xffffff, 0.6);
    d.label(
        if on { "On" } else { "Off" },
        p - v(side * 20. * k, 0.),
        34. * k,
        CREAM,
    );
}

// The original HUD feather has a pink vane and a white shaft. Use
// strokes here so the store can fan out the actual number being bought.
pub fn feather(d: &mut Draw, p: V, k: f32, angle: f32) {
    let up = v(angle.sin(), -angle.cos()) * k;
    let side = v(-up.y, up.x);
    for (w, tint) in [(33., INK), (29., 0xe598ed)] {
        d.line(p - up * 5., p + up * 6., w * k, tint, 1.);
    }
    d.line(p - up * 22., p - up * 9., 7. * k, INK, 1.);
    d.line(p - up * 22., p + up * 13., 3.3 * k, CREAM, 1.);
    for sign in [-1., 1.] {
        for y in [-6., 4.] {
            d.line(
                p + up * y,
                p + up * (y + 6.) + side * (sign * 10.),
                3. * k,
                CREAM,
                1.,
            );
        }
    }
}

pub fn audio_panel(d: &mut Draw, p: V, size: V, paused: bool) {
    let k = size.x / if paused { 540. } else { 428. };
    if k < 0.02 {
        return;
    }
    let (center, span, x, y) = if paused {
        (p - v(10., 43.) * k, v(354., 194.) * k, 78., 36.)
    } else {
        (p, size, 108., 41.)
    };
    d.panel(center + v(4., 6.) * k, span, 55. * k, 0x182e28, 0.88);
    d.panel(center, span, 55. * k, INK, 1.);
    d.panel(center, span - V::repeat(10. * k), 50. * k, 0x83bfaa, 1.);
    d.panel(
        center - v(0., 3.) * k,
        span - V::repeat(20. * k),
        46. * k,
        0xa4d2c2,
        1.,
    );
    d.panel(
        center - v(0., span.y * 0.22),
        v(span.x - 34. * k, span.y * 0.42),
        41. * k,
        0xc6e4d8,
        1.,
    );
    for (label, offset) in [("Music", -y), ("Sound", y)] {
        lettering(d, label, center + v(-x, offset) * k, v(139., 51.) * k);
    }
}

pub fn feather_pack(d: &mut Draw, p: V, size: V, deal: (usize, usize), selected: bool) {
    if size.min() < 4. {
        return;
    }
    let k = size.x / 110.;
    d.mint_button(p, size, selected);
    let positions: &[(f32, f32, f32)] = match deal.1 {
        1 => &[(0., 0., -0.43)],
        3 => &[(-22., 6., -0.6), (0., -7., -0.2), (22., 5., 0.45)],
        _ => &[
            (-17., -8., -0.47),
            (5., -9., 0.),
            (24., -4., 0.48),
            (-24., 9., -0.58),
            (7., 10., 0.34),
        ],
    };
    let scale = if deal.1 == 1 { 1.06 } else { 0.86 };
    for &(x, y, angle) in positions {
        feather(d, p + v(x, y - 33.) * k, k * scale, angle);
    }
    lettering(
        d,
        &format!("x{}", deal.1),
        p + v(0., 4.) * k,
        v(72., 29.) * k,
    );
    let cost = p + v(0., 37.) * k;
    d.panel(cost, v(85., 34.) * k, 17. * k, INK, 1.);
    d.pic(COIN, cost - v(23., 0.) * k, 31. * k, 0., 1.);
    d.label(&deal.0.to_string(), cost + v(12., 0.) * k, 29. * k, CREAM);
}

// Companion panel for information that stays on screen during flight.
pub fn plaque(d: &mut Draw, p: V, size: V, r: f32, rim: u32) {
    d.panel(p + v(1., 4.), size + V::repeat(3.), r + 1.5, 0x062329, 0.42);
    d.panel(p, size, r, 0x123734, 1.);
    d.panel(p, size - V::repeat(4.), r - 2., rim, 1.);
    d.panel(p, size - V::repeat(10.), r - 5., 0x153b40, 1.);
}

// Use the same north-up bearing on the playfield and beside the goal.
pub fn bearing(d: &mut Draw, p: V, dir: V, k: f32) {
    let along = dir * k;
    let side = v(-along.y, along.x);
    let tip = p + along * 17.;
    for (width, tint) in [(15., 0x102d2e), (9., GOLD)] {
        d.line(p - along * 17., tip, width * k, tint, 1.);
        for sign in [-1., 1.] {
            d.line(tip, p + side * (sign * 15.), width * k, tint, 1.);
        }
    }
    d.line(p - along * 16., tip, k * 2.5, CREAM, 1.);
}

pub fn bolt(d: &mut Draw, p: V, color: u32) {
    let shape = [v(5., -16.), v(-9., 1.), v(8., -1.), v(-5., 16.)];
    for (width, tint) in [(12., 0x102d2e), (7., color)] {
        for edge in shape.windows(2) {
            d.line(p + edge[0], p + edge[1], width, tint, 1.);
        }
    }
}
