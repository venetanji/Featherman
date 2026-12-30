// Page numbers follow the final watercolours in the 2015 project report,
// p. 22. The last three return with the player in the other role.
use crate::{
    game::Game,
    gpu::{Draw, WHITE},
    scene,
    story::{Stage::*, Story},
    v, V,
};

pub const PAINTINGS: [&[u8]; 12] = include!(concat!(env!("OUT_DIR"), "/paintings.rs"));
pub struct Page(usize, &'static str, &'static str, &'static str);
impl Story {
    pub fn sound_slot(&self) -> usize {
        let start = match self.stage() {
            First => 0,
            Return => 4,
            Gift => 6,
            Lead => 8,
            Home => 9,
            Legacy => 12,
            Ending | Complete => 13,
        };
        start + self.page
    }
    pub fn auto_turn(&self) -> bool {
        // Leave the mask exchange and every flight in the player's hands.
        self.reel.is_some()
            || (matches!(self.stage(), First | Return | Home) && self.page + 1 < self.pages().len())
    }
    pub fn pages(&self) -> &'static [Page] {
        match self.stage() {
            First => &[
                Page(
                    1,
                    "My first sky was a circle",
                    "of twigs and white feathers.",
                    "Next",
                ),
                Page(
                    2,
                    "When the flock rose,",
                    "I rose too. For a little while.",
                    "Next",
                ),
                Page(
                    3,
                    "By the time I found my rhythm,",
                    "the sky was empty.",
                    "Next",
                ),
                Page(
                    4,
                    "A child in a spoonbill mask waved.",
                    "I followed him north from Deep Bay.",
                    "Follow him",
                ),
            ],
            Return => &[
                Page(
                    5,
                    "We reached the cliffs in Korea.",
                    "I knew every pool on the way.",
                    "Next",
                ),
                Page(
                    6,
                    "Then the wind turned.",
                    "Could I find the way home?",
                    "Fly south",
                ),
            ],
            Gift => &[
                Page(
                    10,
                    "Back at the bay, he lifted his mask.",
                    "Underneath, he was half child, half bird.",
                    "Take the mask",
                ),
                Page(
                    11,
                    "Black feathers grew over my arms.",
                    "I could feel every wingbeat in the flock.",
                    "Spread your wings",
                ),
            ],
            Lead => &[Page(
                12,
                "This spring they waited for me.",
                "Seven of us. One long flight north.",
                "Lead the flock",
            )],
            Home => &[
                Page(
                    7,
                    "On the way home, a ribbon of smoke",
                    "curled over a feeding pool.",
                    "Next",
                ),
                Page(
                    8,
                    "The youngest flew straight up",
                    "into the roar of an engine.",
                    "Next",
                ),
                Page(
                    9,
                    "I called her down. We turned together.",
                    "At least six of us must reach Deep Bay.",
                    "Guide them home",
                ),
            ],
            Legacy => &[Page(
                10,
                "One chick kept looking north.",
                "We set out for the pools at Shantou.",
                "Fly together",
            )],
            Ending | Complete => &[
                Page(
                    11,
                    "She knew the way.",
                    "I lifted the mask from my head.",
                    "Pass it on",
                ),
                Page(
                    12,
                    "A child in a spoonbill mask waved.",
                    "This time, I followed her.",
                    "The end",
                ),
            ],
        }
    }
}
const GOLD: u32 = 0xffdc83;
const INK: u32 = 0x163443;
const IVORY: u32 = 0xfffae8;
pub fn guide(d: &mut Draw, p: V, k: f32, t: f32, opacity: f32) {
    for j in 0..10 {
        let a = j as f32 * 2.4 + t;
        let f = (j as f32 * 0.37 + t * 0.55).fract();
        let q = p + v(63. * a.sin(), -162. * f) * k;
        d.dot(q, 4. * k, GOLD, (1. - f) * 0.85 * opacity);
    }
    for mut part in scene::sample("featherman", (t * 60.) % 100., p, k, 0.) {
        part.alpha *= opacity;
        part.paint(d)
    }
}

pub fn sparks(d: &mut Draw, p: V, k: f32, age: f32) {
    let fade = (1. - age).max(0.);
    for j in 0..28 {
        let a = j as f32 * 2.39996 + age * 0.65;
        let r = age.sqrt() * (70. + (j % 7) as f32 * 17.) * k;
        let q = p + v(a.cos(), a.sin()) * r - v(0., age * 52. * k);
        if j % 4 == 0 {
            d.pic("loose", q, 32. * k, a, fade);
        }
        d.dot(q, 7. * k, GOLD, 0.38 * fade);
        d.dot(q, 3. * k, WHITE, fade);
    }
}

struct Layout {
    picture: V,
    size: V,
    text: V,
    k: f32,
}
impl Layout {
    fn new(s: V) -> Self {
        let c = s * 0.5;
        if s.y > s.x * 1.24 {
            let k = (s.y / 1450.).min(s.x / 760.);
            Self {
                picture: c - v(0., 309.) * k,
                size: v(495.04, 700.) * k,
                text: c + v(0., 400.) * k,
                k,
            }
        } else {
            let k = (s.y / 800.).min(s.x / 1160.);
            Self {
                picture: c - v(292., 0.) * k,
                size: v(480.896, 680.) * k,
                text: c + v(251., 0.) * k,
                k,
            }
        }
    }
    fn action(&self) -> V {
        self.text + v(0., 166.) * self.k
    }
    fn exit(&self) -> V {
        self.text + v(0., 256.) * self.k
    }
}
// Keep the lower corners free for the two existing controller targets.
// In portrait the film stays uncropped and the caption sits below the image.
struct Theater {
    k: f32,
    heading: V,
    exit: V,
    next: V,
    caption: V,
    caption_width: f32,
}
impl Theater {
    fn new(s: V) -> Self {
        let k = (s.x / 1040.).min(s.y / 800.);
        let y = s.y - 62. * k;
        let border = ((s.y - s.x * 9. / 16.) * 0.5).max(0.);
        let wide = s.x >= 1220. * k;
        Self {
            k,
            heading: if wide {
                v(207. * k, 32. * k)
            } else {
                v(s.x * 0.5, (border * 0.5 - 19. * k).max(39. * k))
            },
            exit: v(115. * k, y),
            next: v(s.x - 156. * k, y),
            caption: v(
                s.x * 0.5,
                if wide {
                    y - 20. * k
                } else {
                    s.y - (155. * k).max(border * 0.5 + 74. * k)
                },
            ),
            caption_width: if wide {
                (s.x / k - 602.).min(842.)
            } else {
                880.
            },
        }
    }
    fn hit(&self, p: V) -> usize {
        if ((p - self.exit).abs() - v(97., 42.) * self.k).max() <= 0. {
            1
        } else {
            0
        }
    }
    fn overlay(&self, d: &mut Draw, g: &Game) {
        let s = d.size;
        let k = self.k;
        let pages = g.story.pages();
        let Page(index, a, b, action) = pages[g.story.page];
        let (number, title) = g.story.stage().chapter();
        let center = self.heading;
        let text = |d: &mut Draw, words: &str, p: V, w: f32, h: f32, color: u32| {
            for (dy, tint) in [(2., 0x102d32), (0., color)] {
                d.text(
                    crate::gpu::Face::Vanilla,
                    words,
                    p + v(0., dy) * k,
                    v(w, h) * k,
                    tint,
                );
            }
        };
        let tall = s.y > s.x;
        let scale = if tall { 1.24 } else { 1. };
        text(
            d,
            &format!("CHAPTER {number}"),
            center,
            350.,
            22. * scale,
            GOLD,
        );
        text(
            d,
            title,
            center + v(0., 32. * scale) * k,
            365. * scale,
            32. * scale,
            IVORY,
        );
        // The chick takes off from the very bottom of the second painting.
        let caption = if index == 2 && s.x >= 1220. * k {
            v(s.x - 320. * k, 44. * k)
        } else {
            self.caption
        };
        for (j, line) in [a, b].iter().enumerate() {
            text(
                d,
                line,
                caption + v(0., j as f32 * 39. * scale) * k,
                self.caption_width,
                33. * scale,
                IVORY,
            );
        }
        if g.story.reel.is_some() {
            return;
        }
        for j in 0..pages.len() {
            let q = v(
                center.x + (j as f32 - (pages.len() - 1) as f32 * 0.5) * 37. * k,
                center.y + 61. * k * scale,
            );
            let width = 13. * k;
            let l = q - v(width, 0.);
            d.line(l, q + v(width, 0.), 4. * k, IVORY, 0.36);
            let fill = if j < g.story.page {
                1.
            } else if j == g.story.page {
                d.film_progress()
            } else {
                0.
            };
            if fill > 0. {
                d.line(l, l + v(width * 2. * fill, 0.), 4. * k, GOLD, 1.);
            }
        }
        crate::controls::button(d, self.exit, v(168., 53.) * k, "Main menu", g.select == 1);
        crate::controls::button(d, self.next, v(255., 66.) * k, action, g.select == 0);
        if !g.story.saved {
            d.label(
                "Progress kept for this session only",
                v(s.x * 0.5, s.y - 21. * k),
                17. * k,
                GOLD,
            );
        }
    }
}
pub fn cinematic(story: &Story) -> bool {
    crate::film::available(story.pages()[story.page].0 - 1)
}
pub fn choice(s: V, story: &Story, p: V) -> Option<usize> {
    if story.reel.is_some() {
        Some(0)
    } else if cinematic(story) {
        Some(Theater::new(s).hit(p))
    } else {
        book_choice(s, p)
    }
}
fn book_choice(s: V, p: V) -> Option<usize> {
    let l = Layout::new(s);
    let inside = |q: V, size: V| ((q - p).abs() - size * 0.5).max() <= 0.;
    if inside(l.exit(), v(215., 70.) * l.k) {
        Some(1)
    } else if inside(l.action(), v(360., 94.) * l.k) || inside(l.picture, l.size) {
        Some(0)
    } else {
        None
    }
}
fn ceremony(d: &mut Draw, p: V, k: f32, t: f32, accepted: bool) {
    let u = if accepted { (t / 1.12).min(1.) } else { 0. };
    let left = p - v(77., 0.) * k;
    let right = p + v(77., 0.) * k;
    let (mentor, chick) = if u < 0.8 {
        (left, right)
    } else {
        (right, left)
    };
    d.soft_shadow(
        mentor,
        v(22., 6.) * k,
        V::zeros(),
        crate::gpu::Shadow::Contact,
        0.8,
    );
    d.soft_shadow(
        chick + v(2., 14.) * k,
        v(23., 6.) * k,
        V::zeros(),
        crate::gpu::Shadow::Contact,
        0.8,
    );
    guide(d, mentor, k * 0.64, t, 1.);
    for part in scene::sample(
        "bird",
        424. + (t * 60.) % 100.,
        chick - v(0., 33.) * k,
        k,
        0.,
    ) {
        part.paint(d);
    }
    if accepted {
        if u < 1. {
            let q = left.lerp(&right, u) - v(0., 56. + 64. * (u * std::f32::consts::PI).sin()) * k;
            d.dot(q, 25. * k, GOLD, 0.28);
            d.pickup("feather", q, 19. * k, t);
        }
        if t > 0.74 && t < 1.88 {
            sparks(d, right - v(0., 52.) * k, k * 0.8, (t - 0.74) / 1.14);
        }
    }
}
pub fn paint(d: &mut Draw, g: &Game) {
    let s = d.size;
    let l = Layout::new(s);
    let k = l.k;
    let c = l.text;
    let t = g.story.age;
    let pages = g.story.pages();
    let Page(index, line1, line2, action) = pages[g.story.page];
    if cinematic(&g.story) && d.show_film(index - 1, t, g.select == 0 && g.story.auto_turn()) {
        Theater::new(s).overlay(d, g);
        return;
    }
    let (numeral, title) = g.story.stage().chapter();
    let u = (t / 0.46).min(1.);
    let fade = u * u * (3. - 2. * u);
    let gold = matches!(g.story.stage(), Gift | Ending | Lead);
    d.tinted(
        "horizon",
        s * 0.5,
        s,
        0.,
        1.,
        if gold { 0x8b5650 } else { 0x295675 },
    );
    d.panel(s * 0.5, s, 0., INK, 0.56);
    for i in 0..72 {
        let n = i as f32;
        let p = v(
            (n * 0.618 + t * 0.005).fract() * s.x,
            (n * 0.752 - t * 0.025).rem_euclid(1.) * s.y,
        );
        let a = (t * 1.8 + n * 5.).sin().max(0.);
        d.dot(p, 6. * k, GOLD, 0.11 * a);
        d.dot(p, 2. * k, IVORY, 0.8 * a);
    }
    let art = l.picture + v(0., (1. - fade) * 18.) * k;
    d.panel(
        art + v(4., 11.) * k,
        l.size + V::repeat(18. * k),
        5.,
        0x061a22,
        0.48,
    );
    d.panel(art, l.size + V::repeat(16. * k), 4., IVORY, 1.);
    d.illustration = Some(index - 1);
    d.tinted("painting", art, l.size, 0., fade, WHITE);
    if gold {
        sparks(d, art, k * 2., (t / 1.55).min(1.));
    }
    if matches!(g.story.stage(), Gift | Ending) {
        // At the handoff the young bird takes the guide's place. Keep the
        // illustration intact and animate the original rigs in the margin.
        let anchor = c - v(0., 206.) * k;
        ceremony(d, anchor, k, t, g.story.page == 1);
    }
    let cap = c - v(0., 154.) * k;
    for sign in [-1., 1.] {
        d.line(
            cap + v(sign * 92., 0.) * k,
            cap + v(sign * 168., 0.) * k,
            1.6 * k,
            GOLD,
            0.68,
        );
        d.dot(cap + v(sign * 92., 0.) * k, 3. * k, GOLD, 0.95);
    }
    d.label(&format!("CHAPTER   {numeral}"), cap, 23. * k, GOLD);
    d.label(title, c - v(0., 92.) * k, 55. * k, IVORY);
    for (j, line) in [line1, line2].iter().enumerate() {
        let p = c + v(0., j as f32 * 39. + (1. - fade) * 10.) * k;
        d.text(crate::gpu::Face::Vanilla, line, p, v(548., 29.) * k, IVORY);
    }
    if pages.len() > 1 {
        for j in 0..pages.len() {
            let q = c + v((j as f32 - (pages.len() - 1) as f32 * 0.5) * 23., 94.) * k;
            d.dot(
                q,
                if j == g.story.page { 5. } else { 3. } * k,
                GOLD,
                if j == g.story.page { 1. } else { 0.5 },
            );
        }
    }
    crate::controls::button(d, l.action(), v(348., 78.) * k, action, g.select == 0);
    crate::controls::button(d, l.exit(), v(196., 52.) * k, "Main menu", g.select == 1);
    if !g.story.saved {
        d.label(
            "Progress kept for this session only",
            l.exit() + v(0., 36.) * k,
            18. * k,
            GOLD,
        );
    }
}

#[test]
fn film_controls_clear_the_captions() {
    for s in [
        v(3840., 2160.),
        v(1280., 800.),
        v(1040., 800.),
        v(720., 1600.),
        v(2560., 1080.),
    ] {
        let layout = Theater::new(s);
        assert_eq!(layout.hit(layout.next), 0);
        assert_eq!(layout.hit(layout.exit), 1);
        let right = layout.caption.x + 0.5 * layout.caption_width * layout.k;
        let bottom = layout.caption.y + 56. * layout.k;
        assert!(bottom < s.y);
        assert!(right < layout.next.x - 130. * layout.k || bottom < layout.next.y - 33. * layout.k);
    }
}

#[test]
fn book_hit_targets_follow_the_art() {
    for s in [
        v(1040., 1849.),
        v(1040., 1120.),
        v(1040., 800.),
        v(1920., 800.),
    ] {
        let l = Layout::new(s);
        for (p, half, id) in [
            (l.picture, l.size * 0.5, 0),
            (l.action(), v(166., 42.) * l.k, 0),
            (l.exit(), v(107., 35.) * l.k, 1),
        ] {
            assert_eq!(book_choice(s, p), Some(id));
            assert!((p - half).min() > 0. && (s - p - half).min() > 0.);
        }
    }
}
