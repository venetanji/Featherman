// The coordinates in the phone scene include large transparent sprite margins.
// Work in terms of the visible wordmark and each character's planted feet.
use crate::{
    gpu::{Draw, WHITE},
    scene::Part,
    v, V,
};
pub struct Layout {
    island: V,
    scale: f32,
    logo: V,
    logo_width: f32,
    buttons: V,
    button_scale: f32,
}
impl Layout {
    pub fn new(s: V) -> Self {
        let center = s.x * 0.5;
        if s.x >= 1.23 * s.y {
            let span = s.x.min(1.88 * s.y);
            let left = center - 0.235 * span;
            let k = (span / 1300.).min(s.y / 800.);
            Self {
                island: v(center + 0.221 * span, s.y * 0.738),
                scale: k,
                logo: v(left, s.y * 0.304),
                logo_width: 0.427 * span,
                buttons: v(left, s.y * 0.515),
                button_scale: k,
            }
        } else {
            let k = (s.x / 850.).min(s.y / 1340.);
            Self {
                island: v(center, s.y * 0.546),
                scale: k,
                logo: v(center, s.y * 0.123),
                logo_width: (s.x * 0.73).min(s.y * 0.48),
                buttons: v(center, s.y * 0.682),
                button_scale: (s.y / 1110.).min(1.43),
            }
        }
    }
    pub fn place(&self, s: V, part: &mut Part) {
        match part.name {
            "tutorial" | "arcade" | "story" => {
                part.p = self.buttons
                    + v(
                        0.,
                        match part.name {
                            "story" => 0.,
                            "arcade" => 114.,
                            _ => 228.,
                        },
                    ) * self.button_scale;
                part.size = v(265., 101.) * self.button_scale;
            }
            "setting" => {
                part.p = v(64., s.y - 64.);
                part.size = V::repeat(72.);
            }
            "info" => {
                part.p = s - v(64., 64.);
                part.size = V::repeat(72.);
            }
            _ => return,
        }
        part.angle = 0.;
        part.alpha = 1.;
    }
    pub fn paint(&self, d: &mut Draw, t: f32) {
        let k = self.scale;
        let island = self.island;
        d.archipelago(island, k, t);
        // A small migrating flock glides through the open sky in echelon.
        for i in 0..7 {
            let n = i as f32;
            let row = ((i + 1) / 2) as f32;
            let x = (t * 39. + d.size.x * 0.49 - row * 40. * k).rem_euclid(d.size.x + 50.) - 25.;
            let y = d.size.y * 0.105
                + (row * if i % 2 == 1 { 15. } else { -12. } + 8. * (t * 1.2 + n * 0.22).sin()) * k;
            let p = v(x, y);
            let flap = (t * 4.7 - n * 1.1).sin();
            for side in [-1., 1.] {
                let wing = p + v(6. * side, -3. - 3. * flap) * k;
                d.line(p, wing, 2.6 * k, 0xfff6da, 0.88);
                d.line(
                    wing,
                    p + v(12. * side, -1. - 7. * flap) * k,
                    1.8 * k,
                    0xfff6da,
                    0.82,
                );
            }
        }
        for (i, (x, y, h, color, spots)) in [
            (-239., -19., 73., 0x429393, 0xffdc51),
            (-201., -38., 104., 0xa9c95e, 0xfff6ac),
            (197., -37., 77., 0xef8161, 0xffe096),
            (241., -23., 109., 0x41acaa, 0xffd169),
        ]
        .into_iter()
        .enumerate()
        {
            let base = island + v(x, y) * k;
            let top = base + v(4. * (t * 1.78 + i as f32).sin(), -h) * k;
            d.line(base, top, 4. * k, 0x723f30, 1.);
            let r = h * 0.33 * k;
            d.dot(top, r, 0x386152, 1.);
            d.dot(top - v(0., 1.8 * k), r - 1.2 * k, color, 1.);
            for j in 0..9 {
                let theta = j as f32 * 2.4 + t * 0.035;
                d.dot(
                    top + v(theta.sin(), theta.cos()) * (r * 0.24 * (j as f32).sqrt()),
                    r * 0.118,
                    spots,
                    1.,
                );
            }
        }
        for (x, y) in [
            (-262., 22.),
            (-185., 33.),
            (165., 44.),
            (249., 19.),
            (-19., 61.),
        ] {
            let base = island + v(x, y) * k;
            for j in -2..=2 {
                let f = j as f32;
                let tip = base + v(f * 9. + 2. * (t * 2.2 + x).sin(), -19. + f * f * 2.) * k;
                d.line(base, tip, 5. * k, 0x387f65, 1.);
                d.dot(
                    tip,
                    3.3 * k,
                    if j % 2 == 0 { 0xfff4bc } else { 0xff8e58 },
                    1.,
                );
            }
        }
        for i in 0..64 {
            let f = i as f32;
            let u = (f * 0.618 + t * 0.005).fract();
            let w = (f * 0.217 - t * (0.015 + 0.004 * (f * 13.).sin())).rem_euclid(1.);
            let pos = d.size.component_mul(&v(u, w)) + v((t + f).sin() * 9., 0.);
            let alpha = (w * (1. - w)) * (1. + (t * 1.6 + f * 41.).sin());
            d.dot(pos, 5. * k, 0xffea96, alpha * 0.26);
            d.dot(pos, 1.85 * k, 0xfffbd7, alpha * 1.6);
        }
        for (art, feet, pivot, scale, angle, jump) in [
            (
                "spritesheets/nonGameUi/lobby/featherman.png",
                v(-96., -3.),
                v(-74., 160.),
                0.97,
                0.019 * (t * 2.1).sin(),
                0.,
            ),
            (
                "spritesheets/nonGameUi/lobby/bird.png",
                v(77., 0.),
                v(44., 141.),
                0.94,
                0.041 * (t * 1.87 + 0.7).sin(),
                (1. - ((t.rem_euclid(6.3) - 3.1) / 0.29).powi(2)).max(0.) * 26.,
            ),
        ] {
            let ground = island + feet * k;
            for i in 1..=6 {
                let size = v(64., 12.) * ((1. + 0.14 * i as f32) * k);
                d.panel(
                    ground + v(0., 3.) * k,
                    size,
                    size.y * 0.5,
                    0x512c20,
                    0.063 - jump * 0.001,
                );
            }
            let (sn, cs) = angle.sin_cos();
            let offset = (pivot * cs + v(-pivot.y, pivot.x) * sn) * (scale * k);
            let center = ground - offset - v(0., jump * k);
            let size = V::repeat(622. * k * scale);
            // Warm shadow separates the white plumage from the bright sky.
            d.tinted(art, center + v(2.5, 3.) * k, size, angle, 0.27, 0x633b39);
            d.tinted(art, center, size, angle, 1., WHITE);
        }
        let scale = self.logo_width / 421.;
        let p = self.logo + v(13.5, 5.5 + 3. * (1.45 * t).sin()) * scale;
        let size = v(622., 175.) * scale;
        let logo = "spritesheets/nonGameUi/lobby/text.png";
        d.tinted(logo, p + v(0., 5.) * scale, size, 0., 0.24, 0x1e3444);
        d.tinted(logo, p, size, 0., 1., WHITE);
    }
}
