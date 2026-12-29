use crate::{
    game::*,
    gpu::{Draw, WHITE},
    scene, ui, v, V,
};

const INK: u32 = 0x102f40;
const CREAM: u32 = 0xfff8e7;
const GOLD: u32 = 0xffc44d;
const MINT: u32 = 0x8de6c3;
const ROSE: u32 = 0xff7065;
fn pose(t: f64) -> usize {
    ((t * 144. + 1e-7).floor() as usize) % 120
}
fn noise(i: usize) -> f32 {
    ((i as f32 * 73.17).sin() * 4375.545).rem_euclid(1.)
}
fn marker(lead: V, target: V, size: V) -> V {
    let margin = v(48., 135.);
    let start = lead
        .zip_map(&margin, f32::max)
        .zip_map(&(size - margin), f32::min);
    let delta = target - start;
    let mut t = 1f32;
    for axis in 0..2 {
        if delta[axis] > 0. {
            t = t.min((size[axis] - margin[axis] - start[axis]) / delta[axis]);
        } else if delta[axis] < 0. {
            t = t.min((margin[axis] - start[axis]) / delta[axis]);
        }
    }
    start + delta * t
}
fn weather(d: &mut Draw, h: &Hazard, center: V, time: f32, zoom: f32, player: V) {
    let radius = h.radius() * zoom;
    let half = d.size * 0.5;
    if ((center - half).abs() - half).max() > radius * 3.2 {
        return;
    }
    let t = time + h.pos.y.rem_euclid(17.);
    let inside = (player - h.pos).norm() < h.radius();
    let storm = h.kind == 1;
    let flash = crate::light::flash(h, time);
    d.squall(center, radius, h.kind, t, flash);
    if h.kind == 2 {
        // Arc bands sweep clockwise, moving debris back toward the eye.
        for i in 0..60 {
            let r = (noise(i + 17) - time * 0.18).rem_euclid(1.);
            let a = time * 2.7 + noise(i) * std::f32::consts::TAU - 3. * r;
            let q = center + v(a.cos(), a.sin()) * radius * r;
            d.line(
                q,
                q + v(-a.sin(), a.cos()) * radius * 0.09,
                2.6 * zoom,
                CREAM,
                (1. - r) * 0.75,
            );
        }
        return;
    }
    let gap = d.light.sunbreak(h, time);
    let sun = d.light.direction[0];
    if gap > 0.001 {
        d.rainbow(
            center + v(-sun * 0.69, 0.56) * radius,
            1.32 * radius,
            gap,
            sun,
        );
    }
    let unit = radius / 170.;
    let anchor = center - v(0., radius * (0.8 + 0.035 * (t * 2.7).sin()));
    let wind = h.speed.signum();
    // Follow the original rainfall and storm rain emitters. Normalise the
    // ballistic arc to the footprint, so even fast drops hit under the cloud.
    let (count, life, velocity, gravity) = if storm {
        (175, 0.7, 487., 1660.)
    } else {
        (18, 2., 130., -40.)
    };
    for i in 0..count {
        let x = (noise(i + 84) * 2. - 1.) * 0.79;
        let phase = (t / life + noise(i)).fract();
        let u = (phase / 0.91).min(1.);
        let speed = velocity + 39. * (2. * noise(i + 450) - 1.);
        let fall = u * (speed + 0.5 * gravity * life * u) / (speed + 0.5 * gravity * life);
        let drift = if storm {
            0.32 * (u * u - 0.44) * wind
        } else {
            0.07 * u
        };
        let landing_x = x + if storm { 0.18 * wind } else { 0.07 };
        let reach = (1. - landing_x.powi(2)).max(0.).sqrt() * (0.26 + noise(i + 17) * 0.64);
        let end = center + v(x + drift, reach) * radius;
        let q = anchor.lerp(&center, fall) + v(x + drift, reach * fall) * radius;
        if phase < 0.91 {
            let size = if storm { 65. } else { 104. };
            let height = (size * (1. - u) + 16. * u) * unit;
            let tint = if storm { 0x91dcff } else { 0xbffaff };
            d.tinted(
                "raindrop",
                q,
                v(height * 0.38, height),
                if storm { -wind * 0.25 } else { -0.047 },
                if storm { 0.72 } else { 0.97 },
                tint,
            );
        } else {
            wake(d, end, unit * 24., (phase - 0.91) / 0.09);
        }
    }
    let name = if storm { "storm" } else { "rain" };
    let frame = match (storm, inside) {
        (true, true) => time * 60. % 15.,
        (true, false) => 0.,
        (false, true) => 20. + time * 60. % 40.,
        _ => time * 60. % 20.,
    };
    // The Cocos cloud layers have different pivots. Align their undersides
    // with the emitter and build volume behind their animated silhouettes.
    let origin = anchor + v(0., if storm { 142. } else { 180. }) * unit;
    for part in scene::sample(name, frame, origin, unit, 0.) {
        if part.name.starts_with("Sprite") {
            d.tinted(
                part.art,
                part.p + v(0., 10.) * unit,
                part.size * 1.05,
                part.angle,
                0.9,
                if storm { 0x303051 } else { 0x679fce },
            );
            part.paint(d);
        }
    }
    for (i, (x, y, size)) in [
        (-107., 8., 57.),
        (95., -4., 66.),
        (38., -36., 74.),
        (-39., -25., 87.),
        (4., 13., 62.),
        (-65., 12., 49.),
        (70., 10., 45.),
    ]
    .into_iter()
    .enumerate()
    {
        let offset = v(x, y + 5. * (t * 2. + i as f32).sin());
        d.cloud(anchor + offset * unit, size * unit, storm, flash, gap);
    }
    if storm {
        let bolt = anchor + v(0., 0.48) * radius;
        d.pic(
            "particles/thunder.png",
            bolt,
            unit * (134. + flash * 45.),
            0.,
            0.95,
        );
        if flash > 0. || inside {
            let mut q = bolt + v(-0.2, 0.25) * radius;
            for offset in [v(0.14, 0.24), v(-0.22, 0.15), v(0.28, 0.14), v(-0.24, 0.38)] {
                let next = q + offset * radius;
                d.line(q, next, 13. * unit, GOLD, 0.46);
                d.line(q, next, 4. * unit, CREAM, 1.);
                q = next;
            }
        }
    }
}
fn wake(d: &mut Draw, p: V, w: f32, age: f32) {
    d.pic(
        "spritesheets/bird/waterframes/1landingwater_00030.png",
        p,
        w * (0.38 + age),
        0.,
        1. - age,
    );
}
fn world(d: &mut Draw, g: &Game, t: f64, alpha: f32) {
    let s = d.size;
    let c = s * 0.5;
    let r = g.route();
    let time = t as f32;
    let player = g.birds[0].last.lerp(&g.pos(), alpha);
    let zoom = (s.x / r.w).max((s.y / 940.).min(1.2)).max(s.y / r.h);
    let half = s * (0.5 / zoom);
    let cam = v(
        player.x.max(half.x).min(r.w - half.x),
        player.y.max(half.y).min(r.h - half.y),
    );
    let screen = |pos: V| (pos - cam) * zoom + c;
    let lead = screen(player);
    let mut light = crate::light::Light::sky(t + g.sky_offset, g.map.store);
    light.weather(cam, half, &g.hazards, time, alpha);
    let shadow = light.shadow();
    light.shop[2] = cam.x;
    light.shop[3] = cam.y;
    let snow = g.last_snow + (g.snow - g.last_snow) * alpha;
    light.climate = [snow, zoom, time, (!g.south) as u8 as f32];
    d.light = light;
    d.weather(cam, zoom, time, g.sound.levels(), false);
    if g.id != 0 {
        crate::flyway::surface(d, cam, zoom, false);
    }
    for tile in &g.map.tiles {
        if tile.art == "STORE" || (tile.art.starts_with("set") && tile.art.ends_with(['c', 'm'])) {
            continue;
        }
        d.terrain_tile(&tile.art, screen(tile.pos), zoom, tile.pos);
    }
    let store = screen(g.map.store);
    let store_scale = if g.id == 0 { zoom } else { zoom * 0.57 };
    for j in 0..4 {
        let q = store + (v(0., 20.) + shadow * (30. + j as f32 * 8.)) * store_scale;
        d.line(
            q - v(96. * store_scale, 0.),
            q + v(96. * store_scale, 0.),
            90. * store_scale,
            0x582d3b,
            0.105,
        );
    }
    g.terrain.draw(d, cam, zoom, time);
    crate::store::draw(d, store, store_scale);
    d.weather(cam, zoom, time, [0.; 2], true);
    // Falling flakes give way to sunlit floating seeds in the warm air.
    // Follow the camera only partially to convey the flock's groundspeed.
    let gust = 45. * (time * 1.3).sin();
    let daylight = 1. - light.ambient[3];
    for i in 0..218 {
        let speed = noise(i + 27);
        let drift = 0.18 + speed * 0.32;
        let cold = i >= 46;
        let vertical = if cold {
            63. + 103. * speed
        } else {
            -18. - 15. * speed
        };
        let x = (noise(i) * s.x + time * (32. + 69. * speed) + gust * speed - cam.x * drift)
            .rem_euclid(s.x);
        let y = (noise(i + 56) * s.y + time * vertical - cam.y * drift).rem_euclid(s.y);
        let q = v(x, y);
        let frost = crate::terrain::frost(cam + (q - c) / zoom, snow);
        if cold && frost > 0. {
            d.pic("snow", q, 4. + 14. * speed, time, 0.82 * frost);
        } else if !cold && frost < 1. {
            let glint = (time * 1.8 + i as f32).sin().max(0.) * (1. - frost) * daylight;
            d.dot(q, 5. + speed * 4., 0xffca52, glint * 0.12);
            d.dot(q, 1. + speed * 2., 0xfff5af, glint * 0.83);
        }
    }
    for a in &g.map.areas {
        if a.kind != "wetland" {
            continue;
        }
        for i in 0..16 {
            let phase = (time * 0.38 + noise(i)).fract();
            let p = screen(a.pos) + v(noise(i + 78) * 156. - 78., 10. - phase * 107.);
            d.dot(p, 3. + 5. * phase, MINT, 0.8 * (1. - phase));
        }
    }
    for it in &g.map.items {
        if it.cooldown > 0. {
            continue;
        }
        let stick = it.art.starts_with("sticks");
        if stick && (g.south || g.lesson < 4 || g.sticks == 3) {
            continue;
        }
        let base = screen(it.pos);
        if ((base - c).abs() - c).max() > 80. {
            continue;
        }
        let phase = time + (it.pos.x * 0.013 + it.pos.y * 0.005).rem_euclid(7.);
        let bob = (phase * 3.6).sin();
        let p = base - v(0., 6. + bob * 6.);
        if stick {
            d.dot(p, 35., CREAM, 0.87);
            d.pic(it.art, p, 53., 0.10 * bob, 1.);
            continue;
        }
        let coin = it.art == "gold";
        let radius = if coin {
            25.
        } else {
            30. + 1.6 * (phase * 5.).sin()
        };
        let shadow = base + v(0., 18.) + light.shadow() * 12.;
        let half = v(radius * 0.36, 0.);
        d.line(
            shadow - half,
            shadow + half,
            11. - bob * 1.8,
            INK,
            0.29 - 0.06 * bob,
        );
        d.pickup(it.art, p, radius, phase);
        let glint = (phase * 1.15).fract();
        if glint < 0.28 {
            let r = 9. * (glint * std::f32::consts::PI / 0.28).sin();
            let q = p + v(0.58, -0.76) * radius;
            for axis in [v(r * 0.63, 0.), v(0., r)] {
                d.line(q - axis, q + axis, 2., CREAM, 0.94);
            }
        }
    }
    for h in &g.hazards {
        let p = screen(h.pos + v(h.speed * (alpha - 1.) * STEP as f32, 0.));
        let k = h.kind;
        if k <= 2 {
            weather(d, h, p, time, zoom, player);
            continue;
        }
        let name = if k == 3 { "airplane" } else { "spaceship" };
        let frame = time * 60. % if k == 3 { 15. } else { 30. };
        let orientation = if k == 3 { h.speed.signum() * 1.57 } else { 0. };
        if k == 4 {
            for i in 0..25 {
                let phase = (noise(i) + time * 0.8).fract();
                d.dot(
                    p + v((noise(i + 9) - 0.5) * phase * 230., phase * 177.),
                    6. * phase,
                    MINT,
                    1. - phase,
                );
            }
        }
        for mut part in scene::sample(name, frame, p, zoom, orientation) {
            if part.name.starts_with("bubble") {
                part.alpha *= 0.24;
            }
            part.paint(d);
        }
    }
    if let Some(p) = g.shark() {
        let frame = if g.hit > 2. {
            105. + (3. - g.hit) * 60.
        } else {
            time * 60. % 100.
        };
        for part in scene::sample("Shark", frame, screen(p), zoom * 0.61, 0.) {
            part.paint(d);
        }
    }
    for a in &g.particles {
        let p = screen(a.pos + a.velocity * (alpha - 1.) * STEP as f32);
        d.dot(p, 4. * a.life + 1.4, a.tint, a.life.min(1.))
    }
    let warning = g.warning.filter(|_| g.mode == Mode::Fly);
    if let Some(w) = warning {
        d.warning_edges(w.critical, w.pulse());
    }
    if g.guide && g.hatch.is_none() && warning.is_none() && g.recovery.is_none() {
        let target = screen(g.objective().1);
        let delta = target - lead;
        // Intersect the bearing with the visible playfield, keeping the HUD clear.
        let p = marker(lead, target, s);
        if (p - target).norm() > 1. {
            let dir = delta.try_normalize(0.01).unwrap_or(v(0., -1.));
            let side = v(dir.y, -dir.x);
            d.dot(p, 26., INK, 0.96);
            for sign in [-1., 1.] {
                d.line(
                    p + dir * 11.,
                    p - dir * 8. + side * sign * 11.,
                    5.,
                    GOLD,
                    1.,
                )
            }
        } else {
            for i in 0..18 {
                let a = i as f32 * 0.349 + time * 0.6;
                d.dot(
                    p + v(a.sin(), a.cos()) * (55. + 3. * (3. * time).sin()),
                    3.5,
                    GOLD,
                    1.,
                );
            }
        }
    }
    if g.guide && (warning.is_some() || g.recovery.is_some()) && g.land_rate() == 0. {
        // An exhausted bird flies to this same point when it breaks away.
        let shore = screen(g.nearest_shore(player));
        let dir = (shore - lead).try_normalize(0.01).unwrap_or(v(0., -1.));
        let aim = marker(lead, shore, s);
        let q = if (aim - lead).norm() < 88. {
            lead + dir * 88.
        } else {
            aim
        };
        let ring = (time * 1.1).fract();
        d.dot(q, 22. + 18. * ring, MINT, (1. - ring) * 0.48);
        d.dot(q, 23., INK, 0.95);
        d.dot(q, 18., MINT, 1.);
        d.label("+", q, 38., INK);
        if (aim - lead).norm() > 160. {
            let side = v(-dir.y, dir.x);
            let tip = aim - dir * 32.;
            for sign in [-1., 1.] {
                d.line(tip, tip - dir * 10. + side * sign * 8., 5., MINT, 1.);
            }
        }
    } else if g.guide && !g.resting && g.energy < 0.54 && g.land_rate() == 0. {
        let goal = g.objective().1;
        if let Some(stop) = g
            .stop(goal)
            .filter(|p| (*p - goal).norm() > 150. && (goal - player).norm() > g.energy * 1700.)
        {
            let mut q = marker(lead, screen(stop), s);
            if (q - marker(lead, screen(goal), s)).norm() < 58. {
                q += (lead - q).try_normalize(0.01).unwrap_or(v(0., 1.)) * 62.;
            }
            d.dot(q, 22., INK, 0.95);
            d.dot(q, 18., MINT, 1.);
            d.label("+", q, 38., INK);
        }
    }
    for out in &g.leaving {
        let b = &out.bird;
        let p = b.last.lerp(&b.p, alpha);
        let fade = out.fade;
        d.bird(
            screen(p),
            zoom * (40. + 40. * fade),
            b.velocity.x.atan2(-b.velocity.y),
            pose(t),
            0xffc49a,
            fade,
        );
    }
    let heading = g.last_angle + (g.angle - g.last_angle) * alpha;
    if let Some((origin, start)) = g.launch {
        let age = ((t - start) as f32).max(0.);
        if age < 0.5 {
            wake(d, screen(origin), 145. * zoom, age * 2.);
        }
    }
    for (i, b) in g.birds.iter().enumerate().rev() {
        let p = screen(b.last.lerp(&b.p, alpha));
        let w = if i == 0 { 124. } else { 77. } * zoom;
        let since = (t - g.last_beat).max(0.);
        let frame = if g.soaring {
            let f = pose(g.last_beat + 0.117 * i as f64);
            (f as f64 + (120 - f) as f64 * (since / 0.26).min(1.)).floor() as usize % 120
        } else {
            pose(t + 0.117 * i as f64)
        };
        if g.floating(b.p) {
            // Both the approach and the exit drawings have legs. Stay in
            // the original seated track and move the body into the water.
            let age = (t - g.landed_at).max(0.) as f32;
            let phase = age * 4.8 + i as f32 * 1.7;
            let dip = -(age * 19.).cos() * (-age * 7.).exp() * 0.16;
            let bob = dip + phase.sin() * 0.026;
            let surface = p + v(0.03, 0.26) * w;
            if g.recovery.is_some() && b.velocity.norm() > 1. {
                let back = -b.velocity.normalize();
                for i in 0..3 {
                    let f = (age * 2.3 + i as f32 / 3.).fract();
                    let trail = surface + back * w * f * 0.51;
                    wake(d, trail, w * 0.76, f);
                    for side in [-1., 1.] {
                        let offset = v(back.y, -back.x) * side * w * (0.10 + f * 0.17);
                        d.dot(trail + offset, 2.9 - 1.9 * f, 0xdffffa, 0.9 * (1. - f));
                    }
                }
            }
            d.line(
                surface - v(w * 0.13, 0.),
                surface + v(w * 0.13, 0.),
                w * 0.2,
                INK,
                0.31,
            );
            if age < 0.65 {
                wake(d, surface, w * 1.45, age / 0.65);
            }
            for mut part in scene::sample("bird", 311. + (age * 60.) % 102., p, w * 0.79 / 128., 0.)
            {
                if part.name == "bird" {
                    part.p.y += bob * w;
                    part.angle = phase.cos() * 0.047;
                }
                part.paint(d);
            }
            d.line(
                surface - v(w * 0.09, 0.),
                surface + v(w * 0.14, 0.),
                w * 0.027,
                0xaaf6ff,
                0.88,
            );
        } else if g.resting {
            let rest = 424. + (((t - g.landed_at).max(0.) * 60.) as f32 + i as f32 * 13.) % 100.;
            for part in scene::sample("bird", rest, p, w * 0.73 / 128., 0.) {
                part.paint(d);
            }
        } else {
            let lift = if g.tumble > 0. {
                (g.tumble * 5.24).sin() * 48.
            } else {
                0.
            };
            d.bird(
                p + v(0., 22.) + shadow * (47. + lift),
                w * 0.92,
                heading,
                frame,
                INK,
                0.31 - 0.13 * light.ambient[3],
            );
            let p = p - v(0., lift);
            let w = w * (1. + lift / 170.);
            if g.classic {
                let tick = if g.soaring {
                    11.
                } else {
                    (since as f32 * 60.).min(11.)
                };
                for part in scene::sample("bird", tick, p, w / 128., heading) {
                    part.paint(d);
                }
                continue;
            }
            d.bird(
                p,
                w,
                heading,
                frame,
                if g.hit > 2.55 { ROSE } else { WHITE },
                1.,
            );
        }
    }
    if let Some(w) = warning {
        // A small warning beside the lead bird follows the same two attacks
        // as the sound. Gold turns red and the silhouette changes at 14%.
        let pulse = w.pulse();
        let tint = if w.critical { ROSE } else { GOLD };
        let side = if lead.x + 100. > s.x { -1. } else { 1. };
        let q = (lead + v(side * 59., -57. - pulse * 6.) * zoom).zip_map(&v(32., 108.), f32::max);
        let r = 15. + pulse * 3.;
        d.dot(q, r + 3., INK, 0.96);
        d.dot(q, r, tint, 1.);
        d.label(if w.critical { "!!" } else { "!" }, q, 27., INK);
        if w.critical && !g.resting {
            for i in 0..4 {
                let age = (time * 1.15 + i as f32 * 0.25).fract();
                let back = v(-heading.sin(), heading.cos());
                let sway = v(back.y, -back.x) * (age * 5. + i as f32 * 2.).sin();
                let offset = back * (16. + 104. * age) + sway * (11. + 24. * age);
                d.tinted(
                    "loose",
                    lead + offset * zoom,
                    v(17., 26.) * zoom,
                    age * 3. + i as f32,
                    (1. - age) * 0.90,
                    0xffdac0,
                );
            }
        }
    }
    if let Some(progress) = g.hatch {
        let c = v(
            lead.x.clamp(250., s.x - 250.),
            lead.y.clamp(300., s.y - 310.),
        );
        let frame = progress / INCUBATION * 85.;
        for part in scene::sample("nest", frame, c, 0.86, 0.) {
            if part.name == "LoadingBar_1" {
                d.panel(part.p, part.size.abs(), 2., GOLD, 1.);
            }
            part.paint(d)
        }
        for part in scene::sample("bird", 25. + time * 60. % 149., c - v(0., 79.), 0.93, 0.) {
            part.paint(d);
        }
    }
    ui::hud(
        d,
        g,
        ui::Feedback {
            lead,
            heading,
            zoom,
            cam,
            t,
            alpha,
        },
    );
}
pub fn render(d: &mut Draw, g: &Game, menu_time: f64, title_time: f32, alpha: f32) {
    if matches!(
        g.mode,
        Mode::Menu | Mode::Settings | Mode::Info | Mode::Arcade
    ) {
        ui::lobby(d, g, title_time);
        if g.mode != Mode::Menu {
            ui::overlay(d, g, menu_time as f32)
        }
        return;
    }
    if g.track.open {
        crate::flyway::chart(d, g);
        return;
    }
    let a = if g.mode == Mode::Fly { alpha } else { 1. };
    let t = (g.time + (a as f64 - 1.) * STEP).max(0.);
    world(d, g, t, a);
    if g.mode != Mode::Fly {
        ui::overlay(d, g, menu_time as f32)
    }
}
#[test]
fn full_wingbeat() {
    for i in 0..360 {
        assert_eq!(pose(i as f64 / 144.), i % 120)
    }
}
#[test]
fn bearing_hits_the_edge_in_line_with_the_goal() {
    let s = v(1280., 800.);
    let goal = v(1550., -14000.);
    let start = s * 0.5;
    let pin = marker(start, goal, s);
    assert!((pin.y - 135.).abs() < 0.001);
    assert!((pin - start).normalize().dot(&(goal - start).normalize()) > 0.99999);
    let close = v(300., 240.);
    assert_eq!(marker(start, close, s), close);
}
