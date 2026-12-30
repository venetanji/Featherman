// Coordinates are TMX pixels, increasing south. Cocos placed its origin at the south-west corner.
use crate::{flyway, v, V};
use rapier2d::{na::Point2, prelude::SharedShape};
use roxmltree::Document;

pub struct Route {
    pub name: &'static str,
    pub w: f32,
    pub h: f32,
    pub goal: usize,
    pub brood: usize,
    pub winter: f32,
    pub dangers: [usize; 5],
}
pub const ROUTES: [Route; 4] = [
    Route {
        name: "Tutorial",
        w: 2048.,
        h: 4096.,
        goal: 5,
        brood: 1,
        winter: 80.,
        dangers: [3, 0, 0, 0, 0],
    },
    Route {
        name: "Hatching",
        w: flyway::WIDTH,
        h: flyway::HEIGHT,
        goal: 10,
        brood: 1,
        winter: 120.,
        dangers: [6, 2, 1, 0, 0],
    },
    Route {
        name: "Juvenile",
        w: flyway::WIDTH,
        h: flyway::HEIGHT,
        goal: 15,
        brood: 2,
        winter: 180.,
        dangers: [7, 4, 3, 3, 0],
    },
    Route {
        name: "Aviator",
        w: flyway::WIDTH,
        h: flyway::HEIGHT,
        goal: 20,
        brood: 3,
        winter: 220.,
        dangers: [8, 7, 5, 5, 1],
    },
];
pub struct Rng(pub u64);
impl Rng {
    pub fn unit(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1);
        ((self.0 >> 40) as f32) / 16777216.
    }
    pub(crate) fn pick(&mut self, n: usize) -> usize {
        (self.unit() * n as f32) as usize
    }
    fn in_box(&mut self, (p, d): (V, V)) -> V {
        p + v(self.unit() * d.x, self.unit() * d.y)
    }
}
pub struct Area {
    pub pos: V,
    pub kind: String,
    pub name: String,
    shapes: Vec<SharedShape>,
}
impl Area {
    pub fn recovery_rate(&self) -> f32 {
        match self.kind.as_str() {
            "ocean" => 0.,
            "breeding" | "wintering" | "store" | "cliff" => 0.5,
            "wetland" => 0.4,
            "forest" | "mountain" => 0.29,
            "city" => 0.20,
            _ => 0.08,
        }
    }
    pub fn bounds(&self) -> (V, V) {
        let mut lo = self.pos;
        let mut hi = self.pos;
        for shape in &self.shapes {
            let aabb = shape.compute_local_aabb();
            lo = lo.zip_map(&(self.pos + aabb.mins.coords), f32::min);
            hi = hi.zip_map(&(self.pos + aabb.maxs.coords), f32::max);
        }
        (lo, hi)
    }
    pub fn shore(&self, p: V) -> impl Iterator<Item = V> + '_ {
        self.shapes.iter().map(move |shape| {
            self.pos
                + shape
                    .project_local_point(&Point2::from(p - self.pos), true)
                    .point
                    .coords
        })
    }
    pub fn contains(&self, p: V) -> bool {
        self.near(p, 25.)
    }
    pub fn near(&self, p: V, margin: f32) -> bool {
        self.shapes
            .iter()
            .any(|s| s.distance_to_local_point(&Point2::from(p - self.pos), true) <= margin)
    }
}
pub struct Pickup {
    pub pos: V,
    pub art: &'static str,
    pub cooldown: f32,
}
pub struct Tile {
    pub pos: V,
    pub art: String,
}
#[derive(Default)]
pub struct Map {
    pub tiles: Vec<Tile>,
    pub areas: Vec<Area>,
    pub items: Vec<Pickup>,
    pub store: V,
    sticks: Vec<(V, V)>,
    coins: Vec<(V, V)>,
}
fn point(s: &str) -> V {
    let (x, y) = s.trim_matches(['{', '}']).split_once(',').unwrap();
    v(x.trim().parse().unwrap(), y.trim().parse().unwrap())
}
fn polygon(points: impl Iterator<Item = V>) -> SharedShape {
    SharedShape::convex_hull(&points.map(Point2::from).collect::<Vec<_>>())
        .expect("valid map polygon")
}
impl Map {
    pub fn new(id: usize, rng: &mut Rng) -> Self {
        let mut m = Map::default();
        if id == 0 {
            m.tutorial()
        } else {
            m.arcade()
        }
        for a in &m.areas {
            let art = match a.kind.as_str() {
                "wetland" => "shrimp",
                "ocean" => {
                    if rng.unit() < 0.5 {
                        "crab"
                    } else {
                        "fish"
                    }
                }
                "forest" | "mountain" => "insect",
                "city" => "feather",
                _ => continue,
            };
            // Keep the feather in reach of the original landing point,
            // just seaward of the awning so it never covers the skyline.
            let mut pos = a.pos;
            if art == "feather" {
                let target = a.pos + v(12., 62.);
                pos = a
                    .shore(target)
                    .filter(|p| (*p - a.pos).norm() < 70.)
                    .min_by(|a, b| {
                        (a - target)
                            .norm_squared()
                            .total_cmp(&(b - target).norm_squared())
                    })
                    .unwrap_or(pos);
            }
            m.items.push(Pickup {
                pos,
                art,
                cooldown: 0.,
            });
        }
        m.restock(id, rng);
        m
    }
    pub fn restock(&mut self, id: usize, rng: &mut Rng) {
        self.items
            .retain(|i| !i.art.starts_with("sticks") && i.art != "gold");
        if id != 0 {
            // Keep nesting material on the Korean landmass. Each leg
            // carries coins so the shared geography remains navigable.
            for i in 0..12 {
                let angle = i as f32 * 2.4;
                let p = flyway::stop(flyway::END)
                    + v(angle.cos(), angle.sin()) * (195. + rng.unit() * 250.);
                let pos = flyway::nearest(p);
                if self.items.iter().any(|it| (it.pos - pos).norm() < 88.) {
                    continue;
                }
                self.items.push(Pickup {
                    pos,
                    art: ["sticks1", "sticks2", "sticks3"][i % 3],
                    cooldown: 0.,
                });
            }
            for i in 1..=flyway::END {
                for j in 1..=4 {
                    let pos = flyway::stop(i - 1).lerp(&flyway::stop(i), j as f32 / 5.)
                        + v(rng.unit() - 0.5, rng.unit() - 0.5) * 78.;
                    self.items.push(Pickup {
                        pos,
                        art: "gold",
                        cooldown: 0.,
                    });
                }
            }
            return;
        }
        let r = &ROUTES[id];
        for (count, regions, is_stick) in [
            (6 * r.w as usize / 2048, &self.sticks, true),
            (
                if id == 0 { 10 } else { 7 * r.h as usize / 4096 },
                &self.coins,
                false,
            ),
        ] {
            for i in 0..count {
                let mut p;
                for attempt in 0..80 {
                    let index = rng.pick(regions.len());
                    p = rng.in_box(regions[index]);
                    if attempt < 79 && self.items.iter().any(|it| (it.pos - p).norm() < 100.) {
                        continue;
                    }
                    let art = if is_stick {
                        ["sticks1", "sticks2", "sticks3"][i % 3]
                    } else {
                        "gold"
                    };
                    self.items.push(Pickup {
                        pos: p,
                        art,
                        cooldown: 0.,
                    });
                    break;
                }
            }
        }
    }
    fn tile(&mut self, art: &str, pos: V) {
        self.tiles.push(Tile {
            pos,
            art: art.into(),
        })
    }
    fn tutorial(&mut self) {
        self.tile("chapter1_0", v(1024., 1024.));
        self.tile("chapter1_1", v(1024., 3072.));
        let doc = Document::parse(include_str!("../../res/maps/chapter1.tmx")).unwrap();
        for obj in doc.descendants().filter(|n| n.has_tag_name("object")) {
            let num = |k: &str| obj.attribute(k).unwrap().parse::<f32>().unwrap();
            let origin = v(num("x"), num("y"));
            match obj.parent_element().unwrap().attribute("name").unwrap() {
                "areas" => {
                    let name = obj.attribute("name").unwrap_or("");
                    let pts: Vec<_> = obj
                        .first_element_child()
                        .unwrap()
                        .attribute("points")
                        .unwrap()
                        .split_whitespace()
                        .map(point)
                        .collect();
                    let center = pts.iter().copied().sum::<V>() / pts.len() as f32;
                    let pos = origin + center;
                    let kind = if name == "store" {
                        self.store = pos;
                        "store"
                    } else {
                        obj.attribute("type").unwrap()
                    };
                    self.areas.push(Area {
                        pos,
                        name: name.into(),
                        kind: kind.into(),
                        shapes: vec![polygon(pts.iter().map(|p| p - center))],
                    });
                }
                group => {
                    let rect = (origin, v(num("width"), num("height")));
                    if group == "stickSpawning" {
                        self.sticks.push(rect)
                    } else {
                        self.coins.push(rect)
                    }
                }
            }
        }
        self.tile("STORE", self.store)
    }
    fn arcade(&mut self) {
        // Local landmarks are stylised symbols at real coastal sites.
        let mut site = |pos: V, kind: &str, name: &str, r: f32| {
            self.areas.push(Area {
                pos,
                kind: kind.into(),
                name: format!("geo-{name}"),
                shapes: vec![SharedShape::ball(r)],
            });
        };
        self.store = flyway::stop(0);
        site(self.store, "store", "Mai Po", 115.);
        for (i, &(name, _, _)) in flyway::STOPS.iter().enumerate().skip(1) {
            let kind = match i {
                2 | 5 | 9 => "city",
                10 => "mountain",
                flyway::END => "cliff",
                _ => "wetland",
            };
            site(
                flyway::stop(i),
                kind,
                name,
                if i == flyway::END { 126. } else { 82. },
            );
        }
        for (x, y, kind, name) in [
            (114.17, 22.32, "city", "Hong Kong"),
            (114.55, 22.61, "forest", "Dapeng"),
            (116.1, 23.33, "mountain", "Lianhua"),
            (119.30, 26.08, "city", "Fuzhou"),
            (121.47, 31.23, "city", "Shanghai"),
            (120.94, 28.39, "forest", "Yandang"),
            (121.55, 25.03, "city", "Taipei"),
            (120.21, 22.99, "wetland", "Taijiang"),
            (126.62, 37.46, "city", "Incheon"),
            (126.91, 37.72, "forest", "Han estuary"),
        ] {
            site(flyway::nearest(flyway::project(x, y)), kind, name, 66.);
        }
    }
}
