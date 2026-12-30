// Read the original Cocos Studio timelines once. Parent transforms, including
// off-centre pivots, are baked in the scene's native, bottom-up coordinates.
use crate::{gpu::Draw, v, V};
use roxmltree::{Document, Node};
use std::{collections::HashMap, sync::OnceLock};
const SOURCES: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), "/scenes.rs"));
type N = Node<'static, 'static>;
#[derive(Clone, Copy)]
pub struct Part {
    pub name: &'static str,
    pub art: &'static str,
    pub label: &'static str,
    pub font: crate::gpu::Face,
    pub p: V,
    pub size: V,
    pub angle: f32,
    pub alpha: f32,
    pub color: u32,
}
impl Part {
    pub fn paint(&self, d: &mut Draw) {
        if !self.art.is_empty() && self.alpha > 0. {
            d.tinted(
                self.art, self.p, self.size, self.angle, self.alpha, self.color,
            );
        }
    }
}
#[derive(Clone, Copy)]
struct Transform {
    origin: V,
    scale: V,
    angle: f32,
    alpha: f32,
}
fn rot(p: V, a: f32) -> V {
    let (s, c) = a.sin_cos();
    v(c * p.x - s * p.y, s * p.x + c * p.y)
}
fn num(n: N, k: &str, default: f32) -> f32 {
    n.attribute(k)
        .and_then(|x| x.parse().ok())
        .unwrap_or(default)
}
fn xy(n: N, scale: bool, default: f32) -> V {
    if scale {
        v(num(n, "ScaleX", default), num(n, "ScaleY", default))
    } else {
        v(num(n, "X", default), num(n, "Y", default))
    }
}
fn child(n: N, k: &str) -> Option<N> {
    n.children().find(|x| x.has_tag_name(k))
}
fn parts(root: N, parent: Transform, t: f32, tracks: &HashMap<&str, Vec<N>>, out: &mut Vec<Part>) {
    let Some(children) = child(root, "Children") else {
        return;
    };
    for n in children.children().filter(|n| n.is_element()) {
        let name = n.attribute("Name").unwrap_or("");
        let mut pos = child(n, "Position")
            .map(|x| xy(x, false, 0.))
            .unwrap_or_default();
        let sz = child(n, "Size")
            .map(|x| xy(x, false, 0.))
            .unwrap_or_default();
        let mut pivot = child(n, "AnchorPoint")
            .map(|x| xy(x, true, 0.))
            .unwrap_or_default();
        let mut scale = child(n, "Scale")
            .map(|x| xy(x, true, 1.))
            .unwrap_or(V::repeat(1.));
        let mut angle = num(n, "RotationSkewX", 0.);
        let mut visible = n.attribute("VisibleForFrame") != Some("False");
        let mut alpha = num(n, "Alpha", 255.);
        let mut color = 0xffffff;
        let mut art = child(n, "NormalFileData")
            .or_else(|| child(n, "FileData"))
            .and_then(|x| x.attribute("Path"))
            .unwrap_or("");
        for track in tracks
            .get(n.attribute("ActionTag").unwrap_or(""))
            .into_iter()
            .flatten()
        {
            let mut keys = track.children().filter(|k| k.is_element());
            let Some(mut a) = keys.next() else { continue };
            let mut b = a;
            for k in keys {
                b = k;
                if num(k, "FrameIndex", 0.) > t {
                    break;
                }
                a = k;
            }
            let ta = num(a, "FrameIndex", 0.);
            let f = if a.attribute("Tween") == Some("False") {
                0.
            } else {
                ((t - ta) / (num(b, "FrameIndex", 0.) - ta).max(1.)).clamp(0., 1.)
            };
            let p = xy(a, false, 0.).lerp(&xy(b, false, 0.), f);
            match track.attribute("Property").unwrap_or("") {
                "Position" => pos = p,
                "Scale" => scale = p,
                "RotationSkew" => angle = p.x,
                "AnchorPoint" => pivot = p,
                "VisibleForFrame" => visible = a.attribute("Value") == Some("True"),
                "CColor" => {
                    let channel = |n, k| child(n, "Color").map(|c| num(c, k, 255.)).unwrap_or(255.);
                    color = ["R", "G", "B"].into_iter().fold(0, |c, k| {
                        (c << 8) | ((1. - f) * channel(a, k) + f * channel(b, k)) as u32
                    });
                }
                "Alpha" => alpha = num(a, "Value", 255.) * (1. - f) + num(b, "Value", 255.) * f,
                "FileData" => {
                    art = child(a, "TextureFile")
                        .and_then(|x| x.attribute("Path"))
                        .unwrap_or(art)
                }
                _ => (),
            }
        }
        if !art.ends_with(".png") && !art.ends_with(".jpg") || art.starts_with("Default/") {
            art = "";
        }
        let angle = parent.angle + angle.to_radians();
        let scale = parent.scale.component_mul(&scale);
        let size = scale.component_mul(&sz);
        let alpha = if visible {
            parent.alpha * alpha / 255.
        } else {
            0.
        };
        let origin = parent.origin + rot(parent.scale.component_mul(&pos), -parent.angle)
            - rot(pivot.component_mul(&size), -angle);
        let p = origin + rot(size * 0.5, -angle);
        out.push(Part {
            color,
            name,
            art,
            label: n.attribute("LabelText").unwrap_or(""),
            font: crate::gpu::Face::from_path(
                child(n, "FontResource")
                    .and_then(|f| f.attribute("Path"))
                    .unwrap_or(""),
            ),
            p: v(p.x, -p.y),
            angle,
            size,
            alpha,
        });
        parts(
            n,
            Transform {
                origin,
                angle,
                scale,
                alpha,
            },
            t,
            tracks,
            out,
        );
    }
}
type Clips = HashMap<&'static str, Vec<Vec<Part>>>;
fn clips() -> &'static Clips {
    static BANK: OnceLock<Clips> = OnceLock::new();
    BANK.get_or_init(|| {
        SOURCES
            .iter()
            .map(|&(key, xml)| {
                let doc: &'static Document = Box::leak(Box::new(Document::parse(xml).unwrap()));
                let find = |tag: &str| doc.descendants().find(|n| n.has_tag_name(tag)).unwrap();
                let root = find("ObjectData");
                let mut tracks = HashMap::<_, Vec<_>>::new();
                for k in find("Animation")
                    .children()
                    .filter(|n| n.has_tag_name("Timeline"))
                {
                    tracks
                        .entry(k.attribute("ActionTag").unwrap())
                        .or_default()
                        .push(k);
                }
                let end = doc
                    .descendants()
                    .filter(|n| n.has_tag_name("AnimationInfo"))
                    .map(|n| num(n, "EndIndex", 0.) as usize)
                    .max()
                    .unwrap_or(0)
                    .max(num(find("Animation"), "Duration", 0.) as usize);
                let frames = (0..=end)
                    .map(|t| {
                        let mut frame = Vec::new();
                        parts(
                            root,
                            Transform {
                                origin: V::zeros(),
                                scale: V::repeat(1.),
                                angle: 0.,
                                alpha: 1.,
                            },
                            t as f32,
                            &tracks,
                            &mut frame,
                        );
                        frame
                    })
                    .collect();
                (key, frames)
            })
            .collect()
    })
}
pub fn sample(key: &str, t: f32, origin: V, scale: f32, angle: f32) -> impl Iterator<Item = Part> {
    let frames = &clips()[key];
    let t = t.clamp(0., (frames.len() - 1) as f32);
    let a = &frames[t.floor() as usize];
    let b = &frames[t.ceil() as usize];
    let f = t.fract();
    a.iter().zip(b).map(move |(a, b)| Part {
        p: origin + rot(a.p.lerp(&b.p, f) * scale, angle),
        size: a.size.lerp(&b.size, f) * scale,
        angle: angle + a.angle + (b.angle - a.angle) * f,
        alpha: a.alpha + (b.alpha - a.alpha) * f,
        ..*a
    })
}
pub fn loading(d: &mut Draw, seconds: f32) {
    let center = d.size * 0.5;
    let scale = (d.size.x / 780.).min(d.size.y / 510.).min(1.25);
    d.panel(center, d.size, 0., 0xede5da, 1.);
    for part in sample("loading", (seconds * 60.).floor(), center, scale, 0.) {
        if part.size.min() > 0. {
            part.paint(d);
        }
    }
}

#[test]
fn original_loading_timeline() {
    for frame in 0..=40 {
        let parts: Vec<_> = sample("loading", frame as f32, V::zeros(), 1., 0.).collect();
        assert_eq!(
            parts[0].art,
            format!("spritesheets/loading/loading_{frame:05}.png")
        );
        assert_eq!(parts[1].art, "spritesheets/loading/loading_000201.png");
        assert_eq!(parts[1].size.x > 0., frame >= 20);
    }
}

struct Action {
    key: &'static str,
    name: String,
    start: f32,
    end: f32,
}
fn actions() -> &'static [Action] {
    static ACTIONS: OnceLock<Vec<Action>> = OnceLock::new();
    ACTIONS.get_or_init(|| {
        let mut all = vec![];
        for &(key, xml) in SOURCES {
            let doc = Document::parse(xml).unwrap();
            let mut found = false;
            for n in doc
                .descendants()
                .filter(|n| n.has_tag_name("AnimationInfo"))
            {
                found = true;
                all.push(Action {
                    key,
                    name: n.attribute("Name").unwrap_or("").into(),
                    start: n.attribute("StartIndex").unwrap().parse().unwrap(),
                    end: n.attribute("EndIndex").unwrap().parse().unwrap(),
                });
            }
            if !found {
                all.push(Action {
                    key,
                    name: String::new(),
                    start: 0.,
                    end: (clips()[key].len() - 1) as f32,
                });
            }
        }
        all
    })
}
pub fn count() -> usize {
    actions().len()
}
pub fn preview(d: &mut Draw, i: usize, t: f32) {
    let a = &actions()[i];
    let c = d.size * 0.5;
    d.panel(c, d.size, 0., 0x173342, 1.);
    let tick = a.start + (t * 60.) % (a.end - a.start + 1.);
    let label = format!("{} / {}     {}    {}", i + 1, count(), a.key, a.name);
    d.label(&label, v(c.x, 47.), 32., 0xffefba);
    let (p, scale) = match a.key {
        "intro" | "lobby" => (c + v(-196., 314.), 0.49),
        "ui" => (c - v(398., 95.), 1.),
        "bird" => (c, 2.3),
        "featherman_quest" => (c + v(0., 670.), 0.86),
        "rain" | "storm" => (c + v(0., 95.), 0.88),
        "introduction_page" => (c, 0.56),
        _ => (c, 0.83),
    };
    for part in sample(a.key, tick, p, scale, 0.) {
        part.paint(d);
        if part.name == "Particle_1" && a.key == "typhoon" {
            d.pic("typhoon", part.p, 360., t * 2., 1.);
        }
    }
    d.label(
        &format!(
            "Frame {}     /     Arrows to browse     /     F2 to return",
            tick.floor()
        ),
        v(c.x, d.size.y - 44.),
        24.,
        0xffffff,
    );
}
#[test]
fn all_tracks() {
    let bank = clips();
    assert!(bank.len() >= 26);
    for frames in bank.values() {
        for f in frames {
            assert!(f
                .iter()
                .all(|p| p.angle.is_finite() && p.p.iter().all(|x| x.is_finite())));
        }
    }
    let bird = |i: usize| {
        bank["bird"][i]
            .iter()
            .find(|p| p.name == "bird")
            .unwrap()
            .art
    };
    for tick in 311..=412 {
        assert!(bird(tick).contains(&format!("landingbird_{:05}", tick - 311 + 37)));
    }
    assert!(bird(424).contains("landinggeneral"));
}
