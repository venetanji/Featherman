// Native surface and instanced drawing adapted from Tetrilaunch native-bay 94b1fc1.
// A texture array replaces the bay's procedural glyphs and shape-only material.
use crate::{film, v, V};
use ab_glyph::{Font, FontRef, ScaleFont};
use std::{collections::HashMap, io::Cursor, sync::Arc};
use wgpu::*;
use winit::{
    event_loop::ActiveEventLoop,
    window::{Fullscreen, Window},
};
const W: u32 = 4096;
// A square array with six layers is treated as a cubemap by wgpu 24's
// GLES backend. Keep the sprite atlas rectangular on every renderer.
const H: u32 = 4095;
const MAX: usize = 131072;
const ART: &[(&str, &[u8])] = include!(concat!(env!("OUT_DIR"), "/assets.rs"));
#[derive(Clone, Copy)]
struct Region {
    xy: V,
    size: V,
    page: f32,
}
#[derive(Clone, Copy)]
struct Letter {
    region: Region,
    offset: V,
    advance: f32,
}
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Sprite {
    rect: [f32; 4],
    uv: [f32; 4],
    rgba: [f32; 4],
    style: [f32; 4],
}
// Profiles shared with cast_shadow in sprite.wgsl.
#[derive(Clone, Copy)]
pub enum Shadow {
    Tapered = 0,
    Building = 1,
    Contact = 2,
}
#[derive(Clone, Copy)]
pub enum Face {
    Vanilla,
    Helvetica,
    Textbook,
}
impl Face {
    pub fn from_path(path: &str) -> Self {
        match path {
            "fonts/Helvetica LT.ttf" => Self::Helvetica,
            "fonts/Helvetica Textbook LT Bold.ttf" => Self::Textbook,
            _ => Self::Vanilla,
        }
    }
}
pub struct Draw {
    pub light: crate::light::Light,
    pub illustration: Option<usize>,
    film: Option<film::Film>,
    movie_pixels: Option<Vec<u8>>,
    showing_film: bool,
    images: HashMap<&'static str, Region>,
    reliefs: HashMap<&'static str, Relief>,
    gallery: [GalleryTrack; 3],
    collectibles: HashMap<&'static str, Vec<Region>>,
    letters: [HashMap<char, Letter>; 3],
    batch: Vec<Sprite>,
    atmosphere_index: Option<usize>,
    pub size: V,
}
struct Image {
    w: u32,
    h: u32,
    pixels: Vec<u8>,
}
fn decode(bytes: &[u8]) -> Image {
    if bytes[0] == 255 {
        let mut jpg = zune_jpeg::JpegDecoder::new(bytes);
        let pixels = jpg.decode().unwrap();
        let info = jpg.info().unwrap();
        return Image {
            w: info.width.into(),
            h: info.height.into(),
            pixels: pixels
                .as_chunks::<3>()
                .0
                .iter()
                .flat_map(|p| [p[0], p[1], p[2], 255])
                .collect(),
        };
    }
    let mut dec = png::Decoder::new(Cursor::new(bytes));
    dec.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = dec.read_info().unwrap();
    let mut buf = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut buf).unwrap();
    let pixels = match info.color_type {
        png::ColorType::Rgba => buf,
        png::ColorType::Rgb => buf
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|b| [b[0], b[1], b[2], 255])
            .collect(),
        png::ColorType::GrayscaleAlpha => buf
            .as_chunks::<2>()
            .0
            .iter()
            .flat_map(|b| [b[0], b[0], b[0], b[1]])
            .collect(),
        png::ColorType::Grayscale => buf.iter().flat_map(|b| [*b, *b, *b, 255]).collect(),
        _ => unreachable!(),
    };
    Image {
        w: info.width,
        h: info.height,
        pixels,
    }
}
// Both tutorial sheets contain painted water. Near the coast blue excess
// distinguishes water from sand. Offshore the sea turns green, so compare
// against the row's median colour to retain painted waves and islands.
fn mask_tutorial_water(img: &mut Image, y0: u32) {
    const WATER: u8 = 32;
    let width = img.w as usize;
    let mut samples = Vec::with_capacity(width.div_ceil(32));
    for (i, row) in img.pixels.chunks_exact_mut(4 * width).enumerate() {
        let y = y0 + i as u32;
        let depth = y.min(2 * img.h - 1 - y);
        if depth < 640 {
            continue;
        }
        // Crossfade in open water on both sheets, outside the island art.
        let t = ((depth as f32 - 896.) / 128.).clamp(0., 1.);
        let offshore = t * t * (3. - 2. * t);
        let pixels = row.as_chunks_mut::<4>().0;
        let bg = if offshore > 0. {
            samples.clear();
            samples.extend(pixels.iter().step_by(32).map(|p| [p[0], p[1], p[2]]));
            let mid = samples.len() / 2;
            *samples.select_nth_unstable(mid).1
        } else {
            [0; 3]
        };
        // Both skyline silhouettes extend above the tutorial polygons.
        // Restore the surrounding row's ocean beneath the new 3D buildings.
        let skyline = match y {
            1885..2098 => 205..314,
            1048..1230 => 1540..1646,
            _ => 0..0,
        };
        for p in &mut pixels[skyline] {
            p[..3].copy_from_slice(&bg);
        }
        for p in pixels {
            let blue = p[2].saturating_sub(p[0]);
            let coast = 255u8
                .saturating_sub(blue.saturating_sub(32).saturating_mul(6))
                .max(WATER);
            // Ignore small gradient and compression differences between rows.
            let delta = (0..3).map(|j| p[j].abs_diff(bg[j])).max().unwrap();
            let ocean = WATER.saturating_add(delta.saturating_sub(8).saturating_mul(8));
            p[3] = (coast as f32 + offshore * (ocean as f32 - coast as f32)).round() as u8;
        }
    }
    // Turquoise stripes on the tutorial islands can match the sea exactly.
    // Protect the interior of each landing polygon, even across sheets.
    let tutorial = crate::routes::Map::new(0, &mut crate::routes::Rng(0));
    let pixels = img.pixels.as_chunks_mut::<4>().0;
    for area in tutorial
        .areas
        .iter()
        .filter(|a| matches!(a.kind.as_str(), "mountain" | "forest" | "wetland"))
    {
        let bounds = area.bounds();
        let first_y = (bounds.0.y as u32).saturating_sub(y0);
        let last_y = (bounds.1.y as u32).saturating_sub(y0).min(img.h);
        for y in first_y..last_y {
            for x in bounds.0.x as usize..(bounds.1.x as usize).min(width) {
                let p = &mut pixels[y as usize * width + x];
                if p[3] < 255 && area.near(v(x as f32, (y + y0) as f32), 0.01) {
                    p[3] = 255;
                }
            }
        }
    }
}

// Build one reusable height field per piece of map art. The same texels
// supply both the silhouette and the paint on the sloping faces.
struct Relief {
    cols: usize,
    step: V,
    heights: Vec<f32>,
    material: f32,
}
impl Relief {
    fn from_art(name: &str, img: &Image) -> Option<Self> {
        let (material, pitch, height) = match name {
            "chapter1_0" => (2., 24, 38.),
            "chapter1_1" => (3., 24, 38.),
            n if n.starts_with("cliff") => (6., 13, 31.),
            n if n.starts_with("set") && n.contains("island") => (6., 23, 13.),
            n if n.starts_with("set") => (6., 14, 42.),
            _ => return None,
        };
        let (w, h) = (img.w as usize, img.h as usize);
        let (cols, rows) = (w.div_ceil(pitch), h.div_ceil(pitch));
        let step = v(w as f32 / cols as f32, h as f32 / rows as f32);
        let mut heights = vec![0.; (cols + 1) * (rows + 1)];
        for j in 1..rows {
            for i in 1..cols {
                let (x, y) = ((step.x * i as f32) as usize, (step.y * j as f32) as usize);
                let mut mass = 0.;
                // Integrate coverage over a patch, smoothing thin details such
                // as trunks while preserving their colour in the texture.
                for dy in -2..=2 {
                    for dx in -2..=2 {
                        let u = x.saturating_add_signed(dx * pitch as isize / 3).min(w - 1);
                        let v = y.saturating_add_signed(dy * pitch as isize / 3).min(h - 1);
                        let [r, g, b, a] = img.pixels.as_chunks::<4>().0[v * w + u];
                        let pigment = if material == 6. {
                            1. - (r as f32 + g as f32 + b as f32) / 1800.
                        } else if (material == 2. && v < 810) || (material == 3. && v > 1200) {
                            // Sandstone and its ochre spots rise out of the
                            // pale, striped northern plateau.
                            (204. - g as f32).clamp(0., 64.) / 64.
                        } else {
                            (0.37 + (215. - g as f32) / 225.).clamp(0., 1.)
                        };
                        mass += pigment * (a as f32 - 32.).max(0.) / 223.;
                    }
                }
                heights[j * (cols + 1) + i] = mass * height / 25.;
            }
        }
        Some(Self {
            cols,
            step,
            heights,
            material,
        })
    }
}
// These three long tracks are only displayed by the F2 viewer. Each track
// needs one frame at a time, even when the two squid layers overlap.
fn gallery_track(name: &str) -> Option<usize> {
    if name.starts_with("spritesheets/loading/") && !name.ends_with("loading_000201.png") {
        Some(0)
    } else if name.starts_with("spritesheets/squid/tentacle_static/") {
        Some(1)
    } else if name.starts_with("spritesheets/squid/tentacle_attack/") {
        Some(2)
    } else {
        None
    }
}

#[derive(Default)]
struct GalleryTrack {
    requested: Option<&'static str>,
    resident: Option<&'static str>,
}

fn upload(queue: &Queue, texture: &Texture, r: Region, buf: &[u8]) {
    let width = r.size.x as u32;
    queue.write_texture(
        TexelCopyTextureInfo {
            texture,
            mip_level: 0,
            origin: Origin3d {
                x: r.xy.x as u32,
                y: r.xy.y as u32,
                z: r.page as u32,
            },
            aspect: TextureAspect::All,
        },
        buf,
        TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(width * 4),
            rows_per_image: None,
        },
        Extent3d {
            width,
            height: r.size.y as u32,
            depth_or_array_layers: 1,
        },
    );
}

// Cache the hash lattice used by the 16 scattering samples. Duplicate
// the first row and column at the far edge for seamless linear filtering.
fn cloud_lattice() -> Image {
    const N: usize = 512;
    let mut pixels = vec![0; (N + 1) * (N + 1) * 4];
    for (i, pixel) in pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let x = (i % (N + 1) % N) as f32 - 128.;
        let y = (i / (N + 1) % N) as f32 - 128.;
        // Match hash() in sprite.wgsl. The atlas alpha channel is linear.
        let [a, b, c] = [x * 0.1031, y * 0.1030, x * 0.0973].map(|f| f - f.floor());
        let h = a * (b + 33.33) + b * (c + 33.33) + c * (a + 33.33);
        let hash = ((a + h + (b + h)) * (c + h)).fract();
        pixel[3] = (hash * 255.).round() as u8;
    }
    Image {
        w: N as u32 + 1,
        h: N as u32 + 1,
        pixels,
    }
}

fn atlas(device: &Device, queue: &Queue) -> (Draw, Texture) {
    let mut data: Vec<_> = ART
        .iter()
        .filter(|(k, _)| gallery_track(k).is_none())
        .map(|&(k, b)| {
            let mut img = decode(b);
            if k.ends_with("feathermanbg.jpg") {
                let width = img.w as usize;
                for (i, px) in img.pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                    let edge = (i % width).min(width - 1 - i % width);
                    px[3] = (edge as f32 * 2.45).min(255.) as u8;
                }
            }
            if k.starts_with("chapter1_") {
                let y0 = if k.ends_with('1') { img.h } else { 0 };
                mask_tutorial_water(&mut img, y0);
            }
            (k, img)
        })
        .collect();
    data.push(("cloud lattice", cloud_lattice()));
    data.sort_by_key(|(_, img)| std::cmp::Reverse(img.h));
    // Reuse gaps on earlier shelves and pages before allocating another
    // 64 MiB layer. Preserve the transparent gutter between neighbours.
    let mut rows: Vec<(u32, u32, u32, usize)> = Vec::new();
    let mut bottoms = vec![0];
    let mut allocate = |w: u32, h: u32| {
        assert!(w <= W && h <= H);
        let row = rows
            .iter()
            .position(|&(x, _, height, _)| h <= height && x + w <= W)
            .unwrap_or_else(|| {
                let page = bottoms.iter().position(|y| y + h <= H).unwrap_or_else(|| {
                    bottoms.push(0);
                    bottoms.len() - 1
                });
                rows.push((0, bottoms[page], h, page));
                bottoms[page] += h + 2;
                rows.len() - 1
            });
        let (x, y, _, page) = rows[row];
        rows[row].0 += w + 2;
        Region {
            xy: v(x as f32, y as f32),
            size: v(w as f32, h as f32),
            page: page as f32,
        }
    };
    let mut images = HashMap::new();
    let mut reliefs = HashMap::new();
    let mut uploads = Vec::new();
    // One reusable slot for the twelve full-resolution JPEGs. It fits
    // alongside the 2048-wide wing atlas. Decode only on a page turn.
    for (name, img) in data {
        let region = allocate(img.w, img.h);
        if let Some(relief) = Relief::from_art(name, &img) {
            reliefs.insert(name, relief);
        }
        images.insert(name, region);
        uploads.push((region, img.pixels));
        if name == "flight" {
            let (w, h) = if cfg!(target_arch = "wasm32") {
                (764, 1080)
            } else {
                (1768, 2500)
            };
            images.insert("painting", allocate(w, h));
        }
    }
    let mut slots = [None; 3];
    for &(name, bytes) in ART {
        if let Some(track) = gallery_track(name) {
            // Read dimensions without inflating the PNG at launch.
            let reader = png::Decoder::new(Cursor::new(bytes)).read_info().unwrap();
            let (w, h) = reader.info().size();
            let r = *slots[track].get_or_insert_with(|| allocate(w, h));
            assert_eq!(r.size, v(w as f32, h as f32));
            images.insert(name, r);
        }
    }
    let mut collectibles = HashMap::new();
    for (&name, &region) in &images {
        if let Some((key, idx)) = name.split_once('/') {
            if let Ok(i) = idx.parse::<usize>() {
                let seq = collectibles.entry(key).or_insert_with(Vec::new);
                if seq.len() <= i {
                    seq.resize(i + 1, region);
                }
                seq[i] = region;
            }
        }
    }
    // Every build uses the original title, story and HUD face. Only the
    // two optional credits faces need a local production directory.
    let vanilla = include_bytes!("../../cocosstudio/fonts/Vanilla.ttf");
    let nunito = include_bytes!("../../fonts/nunito.ttf");
    let credit_font = |name: &str| {
        std::env::current_exe()
            .ok()
            .and_then(|exe| std::fs::read(exe.parent()?.join("fonts").join(name)).ok())
            .or_else(|| {
                std::fs::read(
                    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                        .join("../cocosstudio/fonts")
                        .join(name),
                )
                .ok()
            })
    };
    let helvetica = credit_font("Helvetica LT.ttf");
    let textbook = credit_font("Helvetica Textbook LT Bold.ttf");
    let letters = [
        FontRef::try_from_slice(vanilla).expect("invalid bundled Vanilla font"),
        FontRef::try_from_slice(helvetica.as_deref().unwrap_or(nunito))
            .unwrap_or_else(|_| FontRef::try_from_slice(nunito).unwrap()),
        FontRef::try_from_slice(textbook.as_deref().unwrap_or(nunito))
            .unwrap_or_else(|_| FontRef::try_from_slice(nunito).unwrap()),
    ]
    .map(|font| {
        // Match actual cap heights, since these faces have different em metrics.
        let cap = font
            .outline_glyph(font.as_scaled(160.).scaled_glyph('H'))
            .unwrap()
            .px_bounds();
        let scaled = font.as_scaled(160. * 88. / cap.height());
        let cap = font
            .outline_glyph(scaled.scaled_glyph('H'))
            .unwrap()
            .px_bounds();
        let baseline = -(cap.min.y + cap.max.y) * 0.5;
        let mut letters = HashMap::new();
        for c in ' '..='~' {
            let g = scaled.scaled_glyph(c);
            let advance = scaled.h_advance(g.id);
            let Some(outline) = font.outline_glyph(g) else {
                continue;
            };
            let bounds = outline.px_bounds();
            let (w, h) = (bounds.width() as u32 + 2, bounds.height() as u32 + 2);
            let region = allocate(w, h);
            let mut buf = vec![255; (w * h * 4) as usize];
            for a in buf.iter_mut().skip(3).step_by(4) {
                *a = 0
            }
            outline
                .draw(|x, y, c| buf[(((y + 1) * w + x + 1) * 4 + 3) as usize] = (255. * c) as u8);
            uploads.push((region, buf));
            letters.insert(
                c,
                Letter {
                    region,
                    advance,
                    offset: v(bounds.min.x - 1., bounds.min.y - 1. + baseline) + region.size * 0.5,
                },
            );
        }
        letters
    });
    let tex = device.create_texture(&TextureDescriptor {
        label: Some("Featherman atlas"),
        size: Extent3d {
            width: W,
            height: H,
            depth_or_array_layers: bottoms.len() as u32,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: TextureFormat::Rgba8UnormSrgb,
        usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
        view_formats: &[],
    });
    for (r, buf) in uploads {
        upload(queue, &tex, r, &buf);
    }
    (
        Draw {
            light: Default::default(),
            illustration: None,
            film: None,
            movie_pixels: None,
            showing_film: false,
            images,
            reliefs,
            gallery: Default::default(),
            collectibles,
            letters,
            batch: Vec::with_capacity(MAX),
            atmosphere_index: None,
            size: V::zeros(),
        },
        tex,
    )
}
pub const WHITE: u32 = 0xffffff;
fn rgba(color: u32, alpha: f32) -> [f32; 4] {
    let [_, r, g, b] = color.to_be_bytes();
    [r as f32 / 255., g as f32 / 255., b as f32 / 255., alpha]
}
// Time is sampled at presentation, independently of the physics step.
fn loop_pose(time: f32, count: usize) -> (usize, usize, f32) {
    let f = (time * 25.).rem_euclid(count as f32);
    let i = f as usize % count;
    (i, (i + 1) % count, f.fract())
}

fn coin_turn(time: f32) -> f32 {
    let turn = time * std::f32::consts::TAU / 1.45;
    turn - 0.29 * (turn * 2.).sin()
}
impl Draw {
    pub fn film_time(&self, t: f32) -> Option<f32> {
        match &self.film {
            Some(f) if !f.failed() => f.elapsed(t),
            _ => Some(t),
        }
    }
    pub fn film_finished(&self, t: f32) -> bool {
        self.film.as_ref().is_some_and(|player| player.finished(t))
    }
    pub fn film_progress(&self) -> f32 {
        self.film.as_ref().map_or(0., film::Film::progress)
    }
    pub fn show_film(&mut self, index: usize, t: f32, auto: bool) -> bool {
        self.showing_film = true;
        if self.film.as_ref().is_none_or(|f| f.index() != index) {
            self.film = film::Film::open(index);
        }
        let Some(player) = &mut self.film else {
            return false;
        };
        self.movie_pixels = player.advance(t);
        if player.failed() {
            return false;
        }
        if player.progress() == 0. {
            self.panel(self.size * 0.5, self.size, 0., 0x132e39, 1.);
            return true;
        }
        let exposure = player.exposure(t, auto);
        self.field(
            -19.,
            self.size * 0.5,
            self.size * 0.5,
            [self.size.x / self.size.y, t, index as f32, exposure],
            [0.; 2],
        );
        true
    }
    fn stamp(&mut self, pos: V, size: V, r: Region, angle: f32, tint: [f32; 4], radius: f32) {
        let bound = size.x.abs() + size.y.abs();
        if pos.x < -bound
            || pos.y < -bound
            || pos.x > self.size.x + bound
            || pos.y > self.size.y + bound
            || tint[3] <= 0.
        {
            return;
        }
        self.batch.push(Sprite {
            rect: [pos.x, pos.y, size.x, size.y],
            uv: [r.xy.x, r.xy.y, r.size.x, r.size.y],
            rgba: tint,
            style: [angle, r.page, radius, 0.],
        })
    }
    // Shop faces have already been projected onto a local isometric basis.
    // Use the otherwise unused fourth component of each vertex for atlas U.
    pub fn shop_face(&mut self, mut pts: [[f32; 4]; 3], paint: u32, texels: Option<[V; 3]>) {
        let mut attr = rgba(paint, 1.);
        if let Some(texels) = texels {
            let r = self.images["STORE"];
            attr[3] = r.page;
            for (i, uv) in texels.into_iter().enumerate() {
                pts[i][3] = -2. - (r.xy.x + uv.x) / W as f32;
                attr[i] = (r.xy.y + uv.y) / H as f32;
            }
        } else {
            pts[2][3] = -1.25;
        }
        self.batch.push(Sprite {
            rect: pts[0],
            uv: pts[1],
            style: pts[2],
            rgba: attr,
        });
    }
    // Shore cells carry the distances to land at all four corners. Reuse
    // the quad pipeline so water shading and UI stay in the same pass.
    pub fn geo_cell(
        &mut self,
        p: V,
        size: V,
        zoom: f32,
        heights: [f32; 4],
        shore: [f32; 4],
        sunlight: [u8; 4],
    ) {
        // Four six-bit samples fit exactly in one float's significand.
        let packed = sunlight
            .into_iter()
            .rev()
            .fold(0_u32, |bits, sample| (bits << 6) | u32::from(sample));
        self.batch.push(Sprite {
            rect: [p.x, p.y, size.x, size.y],
            uv: heights,
            rgba: shore,
            style: [zoom, -15., packed as f32, 1.],
        });
    }
    pub fn shore_cell(&mut self, p: V, info: crate::island::Cell, zoom: f32, t: f32, fill: bool) {
        let size = crate::island::STEP * zoom;
        self.batch.push(Sprite {
            rect: [p.x, p.y, size, size],
            uv: info.distance,
            rgba: [info.pos.x, info.pos.y, t, fill as u8 as f32],
            style: [0., -11., crate::island::STEP, 0.],
        });
    }
    fn field(&mut self, page: f32, p: V, half: V, data: [f32; 4], params: [f32; 2]) {
        self.batch.push(Sprite {
            rect: [p.x - half.x, p.y - half.y, half.x * 2., half.y * 2.],
            uv: data,
            rgba: [0., 0., params[0], params[1]],
            style: [0., page, 0., 0.],
        });
    }
    pub fn rest_light(&mut self, p: V, radius: f32, phase: f32, strength: f32) {
        // The light rises above a ground ellipse, leaving room for the plume.
        self.field(
            -17.,
            p - v(0., radius * 0.65),
            v(1.5, 1.35) * radius,
            [phase, strength, 0., 0.],
            [0.; 2],
        );
    }
    pub fn charge_fill(&mut self, p: V, width: f32, age: f32, glow: f32) {
        self.field(
            -18.,
            p,
            v(width * 0.5, 13.),
            [width, age, glow, 0.],
            [0.; 2],
        );
    }
    pub fn soft_shadow(&mut self, p: V, radius: V, offset: V, shape: Shadow, opacity: f32) {
        let half = radius * 1.55 + offset.abs() * 0.5;
        self.field(
            -12.,
            p + offset * 0.5,
            half,
            [offset.x, offset.y, radius.x, radius.y],
            [shape as u8 as f32, opacity],
        );
    }
    pub fn breaker(&mut self, p: V, r: f32, t: f32) {
        self.field(-13., p, V::repeat(r * 3.6), [t, 0., 0., 0.], [0.; 2]);
    }
    pub fn rainbow(&mut self, p: V, r: f32, alpha: f32, tilt: f32) {
        self.field(
            -14.,
            p,
            v(r * 1.24, r * 0.82),
            [alpha, tilt, 0., 0.],
            [0.; 2],
        );
    }
    pub fn ground_complete(&mut self) {
        for sprite in &mut self.batch {
            sprite.style[3] = 1.;
        }
    }
    pub fn face(&mut self, points: [[f32; 4]; 3], color: u32) {
        let [mut rect, uv, mut style] = points;
        // The high byte identifies windows (1), painted slopes (2) and caps (3).
        rect[3] = (color >> 24) as f32;
        style[3] = -1.;
        self.batch.push(Sprite {
            rect,
            uv,
            style,
            rgba: rgba(color, 1.),
        });
    }
    pub fn terrain_tile(&mut self, name: &str, p: V, zoom: f32, origin: V) {
        let r = self.images[name];
        if ((p - self.size * 0.5).abs() - (self.size + r.size * zoom) * 0.5).max() > 64. {
            return;
        }
        let Some(mesh) = self.reliefs.get(name) else {
            let material = if name == "breeding" { 4. } else { 5. };
            self.stamp(
                p,
                r.size * zoom,
                r,
                0.,
                [origin.x, origin.y, 0., 1.],
                material,
            );
            return;
        };
        let start = p - r.size * (zoom * 0.5);
        let stride = mesh.cols + 1;
        let cells = mesh.heights.len() / stride - 1;
        let size = mesh.step * zoom;
        let lo = (-start - V::repeat(60.)).component_div(&size);
        let hi = (self.size - start + V::repeat(60.)).component_div(&size);
        for y in lo.y as usize..(hi.y.ceil() as usize).min(cells) {
            for x in lo.x as usize..(hi.x.ceil() as usize).min(mesh.cols) {
                let idx = y * stride + x;
                let heights =
                    [idx, idx + 1, idx + stride, idx + stride + 1].map(|i| mesh.heights[i] * zoom);
                let xy = mesh.step.component_mul(&v(x as f32, y as f32));
                let q = start + xy * zoom;
                let tile = origin - r.size * 0.5 + xy;
                self.batch.push(Sprite {
                    rect: [q.x, q.y, size.x, size.y],
                    uv: [r.xy.x + xy.x, r.xy.y + xy.y, tile.x, tile.y],
                    rgba: heights,
                    style: [zoom, r.page, mesh.material, 1.],
                });
            }
        }
    }
    pub fn archipelago(&mut self, island: V, scale: f32, time: f32) {
        let sky = self.images["horizon"];
        self.batch.push(Sprite {
            rect: [island.x, island.y, scale, time],
            uv: [sky.xy.x, sky.xy.y, sky.size.x, sky.size.y],
            rgba: [sky.page, 0., 0., 1.],
            style: [0., -10., 0., 0.],
        });
    }
    // Pack both sides of the coin, or adjacent drawings for a food loop.
    // Local coordinates cover the whole solid including its bevel and glow.
    pub fn pickup(&mut self, art: &str, p: V, radius: f32, time: f32) {
        let coin = art == "gold";
        let (a, b, phase) = if coin {
            (
                self.images["spritesheets/collectibles/gold/gold4a.png"],
                self.images["spritesheets/collectibles/gold/gold4b.png"],
                coin_turn(time),
            )
        } else {
            let frames = &self.collectibles[art];
            let (i, j, mix) = loop_pose(time, frames.len());
            (frames[i], frames[j], mix)
        };
        let size = radius * 2.75;
        self.batch.push(Sprite {
            rect: [p.x, p.y, size, size],
            uv: [a.xy.x, a.xy.y, b.xy.x, b.xy.y],
            rgba: [a.page, b.page, phase, time],
            style: [0., if coin { -8. } else { -9. }, 0., 0.],
        });
    }
    pub fn warning_edges(&mut self, critical: bool, pulse: f32) {
        self.stamp(
            self.size * 0.5,
            self.size,
            Region {
                xy: V::zeros(),
                size: v(1., 0.),
                page: -7.,
            },
            0.,
            [critical as u8 as f32, pulse, 0., 1.],
            0.,
        );
    }
    pub fn squall(
        &mut self,
        p: V,
        radius: f32,
        kind: usize,
        time: f32,
        flash: f32,
        foreground: bool,
    ) {
        self.stamp(
            p,
            V::repeat(radius * 2.24),
            Region {
                xy: V::zeros(),
                size: v(radius, time),
                page: -5.,
            },
            0.,
            [kind as f32, flash, foreground as u8 as f32, 1.],
            0.,
        );
    }
    pub fn cloud(&mut self, p: V, radius: f32, storm: bool, flash: f32, gap: f32) {
        self.stamp(
            p,
            V::repeat(radius * 2.),
            Region {
                xy: V::zeros(),
                size: v(radius, 0.),
                page: -6.,
            },
            0.,
            [storm as u8 as f32, flash, gap, 1.],
            0.,
        );
    }
    pub fn weather(&mut self, camera: V, zoom: f32, time: f32, levels: [f32; 2], atmosphere: bool) {
        if atmosphere {
            self.atmosphere_index = Some(self.batch.len());
        }
        let map = Region {
            xy: camera,
            size: v(zoom, time),
            page: if atmosphere { -3. } else { -2. },
        };
        self.stamp(
            self.size * 0.5,
            self.size,
            map,
            0.,
            if atmosphere {
                let region = self.images["cloud lattice"];
                [region.xy.x, region.xy.y, region.page, 1.]
            } else {
                [levels[0], levels[1], 0., 1.]
            },
            0.,
        );
    }
    // Scale a group of ordinary UI quads about an anchor. The scene camera
    // and world-space effects keep their own scale on tall phone screens.
    pub fn ui_group<R>(&mut self, anchor: V, scale: f32, paint: impl FnOnce(&mut Draw) -> R) -> R {
        let first = self.batch.len();
        let result = paint(self);
        if scale != 1. {
            for sprite in &mut self.batch[first..] {
                for axis in 0..2 {
                    sprite.rect[axis] = anchor[axis] + (sprite.rect[axis] - anchor[axis]) * scale;
                    sprite.rect[axis + 2] *= scale;
                }
                if sprite.style[1] == -1. {
                    sprite.style[2] *= scale; // rounded panel radius
                }
            }
        }
        result
    }
    pub fn panel(&mut self, p: V, s: V, r: f32, c: u32, a: f32) {
        self.stamp(
            p,
            s,
            Region {
                xy: V::zeros(),
                size: V::zeros(),
                page: -1.,
            },
            0.,
            rgba(c, a),
            r,
        )
    }
    pub fn dot(&mut self, p: V, r: f32, c: u32, a: f32) {
        self.panel(p, v(2. * r, 2. * r), r, c, a)
    }
    pub fn line(&mut self, p: V, q: V, width: f32, c: u32, a: f32) {
        let d = q - p;
        self.stamp(
            (p + q) * 0.5,
            v(d.norm() + width, width),
            Region {
                xy: V::zeros(),
                size: V::zeros(),
                page: -1.,
            },
            d.y.atan2(d.x),
            rgba(c, a),
            width * 0.5,
        )
    }
    pub fn tinted(&mut self, name: &str, p: V, size: V, angle: f32, alpha: f32, color: u32) {
        let interface = name.starts_with("spritesheets/nonGameUi/") && !name.ends_with(".jpg")
            || name.starts_with("spritesheets/inGameUi/")
            || name.starts_with("spritesheets/loading/");
        let (&key, &region) = self.images.get_key_value(name).expect("missing sprite");
        if let Some(track) = gallery_track(name) {
            self.gallery[track].requested = Some(key);
        }
        self.stamp(
            p,
            size,
            region,
            angle,
            rgba(color, alpha),
            if interface { -1. } else { 0. },
        );
    }
    // The fragment shader draws the ink edge, mint enamel and focus ring
    // from the displayed size. Leave room for the shadow outside the rim.
    pub fn mint_button(&mut self, p: V, size: V, selected: bool) {
        if size.min() < 2. {
            return;
        }
        self.stamp(
            p,
            size,
            Region {
                xy: V::zeros(),
                size: V::zeros(),
                page: -16.,
            },
            0.,
            [selected as u8 as f32, 0., 0., 1.],
            0.,
        );
    }
    pub fn flock_portrait(&mut self, p: V, width: f32) {
        // Keep the original illustrated birds above the old baked-in ribbon.
        let mut art = self.images["spritesheets/inGameUi/hud/flocksize.png"];
        art.size.y = 62.;
        self.stamp(
            p,
            art.size * (width / art.size.x),
            art,
            0.,
            rgba(WHITE, 1.),
            -1.,
        );
    }
    pub fn pic(&mut self, name: &str, p: V, w: f32, angle: f32, a: f32) {
        let r = self.images[name];
        self.tinted(name, p, r.size * (w / r.size.x), angle, a, WHITE)
    }
    fn flight_frame(&self, frame: usize) -> Region {
        let mut r = self.images["flight"];
        r.size = v(256., 256.);
        r.xy += v((frame % 8) as f32, (frame / 8) as f32) * 256.;
        r
    }
    pub fn bird_shadow(&mut self, p: V, w: f32, angle: f32, frame: usize, opacity: f32) {
        self.stamp(
            p,
            v(w, w),
            self.flight_frame(frame),
            angle,
            rgba(0x152441, opacity),
            -2.,
        )
    }
    pub fn bird(&mut self, p: V, w: f32, angle: f32, frame: usize, c: u32, a: f32) {
        self.stamp(p, v(w, w), self.flight_frame(frame), angle, rgba(c, a), 0.)
    }
    pub fn label(&mut self, s: &str, p: V, height: f32, color: u32) {
        self.text(Face::Vanilla, s, p, v(f32::INFINITY, height), color)
    }
    pub fn text(&mut self, face: Face, s: &str, p: V, bounds: V, color: u32) {
        let letters = &self.letters[face as usize];
        let len = s
            .chars()
            .map(|c| letters.get(&c).map_or(32., |l| l.advance))
            .sum::<f32>();
        let k = bounds.y / 160.;
        let scale = v(k.min(bounds.x / len.max(1.)), k);
        let mut x = p.x - len * scale.x * 0.5;
        for c in s.chars() {
            if let Some(&l) = self.letters[face as usize].get(&c) {
                self.stamp(
                    v(x, p.y) + l.offset.component_mul(&scale),
                    l.region.size.component_mul(&scale),
                    l.region,
                    0.,
                    rgba(color, 1.),
                    0.,
                );
                x += l.advance * scale.x;
            } else {
                x += 32. * scale.x;
            }
        }
    }
}
pub struct Gpu {
    pub window: Arc<Window>,
    surface: Surface<'static>,
    device: Device,
    queue: Queue,
    config: SurfaceConfiguration,
    pipeline: RenderPipeline,
    atmosphere_pipeline: RenderPipeline,
    atmosphere_inputs: BindGroup,
    atmosphere: Option<(TextureView, BindGroup)>,
    bind: BindGroup,
    buf: Buffer,
    screen: Buffer,
    depth: Option<TextureView>,
    samples: u32,
    multisampled: Option<TextureView>,
    pub draw: Draw,
    atlas: Texture,
    movie: Texture,
    loaded: Option<usize>,
    #[cfg(target_arch = "wasm32")]
    quality: Quality,
}
#[cfg(target_arch = "wasm32")]
#[derive(Default)]
struct Quality {
    level: usize,
    seconds: f32,
    frames: u32,
    input_scale: f32,
}
impl Gpu {
    pub fn input_scale(&self) -> f32 {
        #[cfg(target_arch = "wasm32")]
        return self.scale() * self.quality.input_scale;
        #[cfg(not(target_arch = "wasm32"))]
        self.scale()
    }
    #[cfg(target_arch = "wasm32")]
    pub fn adapt(&mut self, dt: f32) {
        let q = &mut self.quality;
        q.seconds += dt;
        q.frames += 1;
        if q.seconds < 3. {
            return;
        }
        let fps = q.frames as f32 / q.seconds;
        q.seconds = 0.;
        q.frames = 0;
        let old = q.level;
        if fps < 42. {
            q.level = (q.level + 1).min(2);
        }
        if fps > 58. {
            q.level = q.level.saturating_sub(1);
        }
        if old != q.level {
            let size = self.window.inner_size();
            self.resize(size.width, size.height);
        }
    }
    pub fn window(el: &ActiveEventLoop) -> Arc<Window> {
        #[cfg(not(target_arch = "wasm32"))]
        let fullscreen = std::env::args().any(|a| a == "--fullscreen");
        #[cfg(target_arch = "wasm32")]
        let fullscreen = false;
        let attributes = Window::default_attributes()
            .with_title("Featherman")
            .with_fullscreen(fullscreen.then_some(Fullscreen::Borderless(None)));
        #[cfg(target_arch = "wasm32")]
        let attributes = {
            use wasm_bindgen::JsCast;
            use winit::platform::web::WindowAttributesExtWebSys;
            let doc = web_sys::window().unwrap().document().unwrap();
            attributes.with_canvas(Some(
                doc.get_element_by_id("game").unwrap().dyn_into().unwrap(),
            ))
        };
        #[cfg(not(any(target_os = "android", target_os = "ios", target_arch = "wasm32")))]
        let attributes = attributes.with_inner_size(winit::dpi::PhysicalSize::new(1280, 800));
        #[cfg(target_os = "ios")]
        let attributes = {
            use winit::platform::ios::{ValidOrientations, WindowAttributesExtIOS};
            attributes
                .with_valid_orientations(ValidOrientations::Landscape)
                .with_prefers_status_bar_hidden(true)
        };
        let window = Arc::new(el.create_window(attributes).unwrap());
        #[cfg(target_os = "ios")]
        {
            use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
            unsafe extern "C" {
                fn featherman_attach_view(view: *mut std::ffi::c_void);
            }
            let RawWindowHandle::UiKit(handle) = window.window_handle().unwrap().as_raw() else {
                unreachable!("iOS requires a UIKit window");
            };
            // SAFETY: the window holds this UIView on the main thread throughout
            // the call. Bind it to the scene before sizing the Metal surface.
            unsafe { featherman_attach_view(handle.ui_view.as_ptr()) };
        }
        window
    }
    pub async fn new(window: Arc<Window>) -> Self {
        let descriptor = wgpu::InstanceDescriptor::from_env_or_default();
        #[cfg(target_arch = "wasm32")]
        let descriptor = if crate::web::webgl() {
            InstanceDescriptor {
                backends: Backends::GL,
                ..descriptor
            }
        } else {
            descriptor
        };
        let instance = wgpu::util::new_instance_with_webgpu_detection(&descriptor).await;
        let surface = instance.create_surface(window.clone()).unwrap();
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                compatible_surface: Some(&surface),
                power_preference: if cfg!(target_arch = "wasm32") {
                    PowerPreference::LowPower
                } else {
                    PowerPreference::HighPerformance
                },
                ..Default::default()
            })
            .await
            .expect("No compatible native graphics adapter");
        let request = DeviceDescriptor {
            required_limits: if cfg!(target_arch = "wasm32") {
                Limits {
                    max_color_attachments: 1,
                    ..Limits::downlevel_webgl2_defaults().using_resolution(adapter.limits())
                }
            } else {
                Limits::default()
            },
            ..Default::default()
        };
        let (device, queue) = adapter.request_device(&request, None).await.unwrap();
        #[cfg(target_arch = "wasm32")]
        device.set_device_lost_callback(|_, message| crate::web::fail(&message));
        #[cfg(target_os = "ios")]
        let size = window.outer_size();
        #[cfg(not(target_os = "ios"))]
        let size = window.inner_size();
        let mut config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .unwrap();
        let caps = surface.get_capabilities(&adapter);
        config.format = caps
            .formats
            .into_iter()
            .find(|f| f.is_srgb())
            .unwrap_or(config.format);
        #[cfg(target_arch = "wasm32")]
        if !config.format.is_srgb() && adapter.get_info().backend == Backend::BrowserWebGpu {
            config.view_formats.push(config.format.add_srgb_suffix());
        }
        let output_format = config
            .view_formats
            .first()
            .copied()
            .unwrap_or(config.format);
        use wgpu::PresentMode::*;
        config.present_mode =
            if !cfg!(target_arch = "wasm32") && std::env::args().any(|s| s == "--uncapped") {
                [Immediate, Mailbox, Fifo]
                    .into_iter()
                    .find(|m| caps.present_modes.contains(m))
                    .unwrap()
            } else {
                Fifo
            };
        #[cfg(not(target_arch = "wasm32"))]
        println!(
            "{:?} {:?} {:?} refresh_mHz={:?}",
            adapter.get_info(),
            size,
            config.present_mode,
            window
                .current_monitor()
                .and_then(|m| m.refresh_rate_millihertz())
        );

        let (draw, atlas) = atlas(&device, &queue);
        let view = atlas.create_view(&Default::default());
        let movie = device.create_texture(&TextureDescriptor {
            label: Some("Story film YUV420"),
            size: Extent3d {
                width: film::WIDTH as u32,
                height: film::ROWS as u32,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::R8Unorm,
            usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let movie_view = movie.create_view(&Default::default());
        let sampler = device.create_sampler(&SamplerDescriptor {
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..Default::default()
        });
        let shader = device.create_shader_module(include_wgsl!("sprite.wgsl"));
        // Thin window frames and rooftop edges can cover less than one pixel.
        let flags = |format| adapter.get_texture_format_features(format).flags;
        let samples = if !cfg!(target_arch = "wasm32")
            && flags(config.format).contains(
                TextureFormatFeatureFlags::MULTISAMPLE_X4
                    | TextureFormatFeatureFlags::MULTISAMPLE_RESOLVE,
            )
            && flags(TextureFormat::Depth32Float)
                .contains(TextureFormatFeatureFlags::MULTISAMPLE_X4)
        {
            4
        } else {
            1
        };
        let vertex = VertexState {
            module: &shader,
            entry_point: Some("vs"),
            buffers: &[VertexBufferLayout {
                array_stride: std::mem::size_of::<Sprite>() as u64,
                step_mode: VertexStepMode::Instance,
                attributes: &vertex_attr_array![0=>Float32x4,1=>Float32x4,2=>Float32x4,3=>Float32x4],
            }],
            compilation_options: Default::default(),
        };
        let make_pipeline = |entry, format, blend, count, depth_stencil| {
            device.create_render_pipeline(&RenderPipelineDescriptor {
                label: Some(entry),
                layout: None,
                vertex: vertex.clone(),
                fragment: Some(FragmentState {
                    module: &shader,
                    entry_point: Some(entry),
                    targets: &[Some(ColorTargetState {
                        format,
                        blend,
                        write_mask: ColorWrites::ALL,
                    })],
                    compilation_options: Default::default(),
                }),
                primitive: Default::default(),
                depth_stencil,
                multisample: MultisampleState {
                    count,
                    ..Default::default()
                },
                multiview: None,
                cache: None,
            })
        };
        let pipeline = make_pipeline(
            "fs",
            output_format,
            Some(BlendState::ALPHA_BLENDING),
            samples,
            Some(DepthStencilState {
                format: TextureFormat::Depth32Float,
                depth_write_enabled: true,
                depth_compare: CompareFunction::LessEqual,
                stencil: Default::default(),
                bias: Default::default(),
            }),
        );
        let atmosphere_pipeline =
            make_pipeline("atmosphere_fs", TextureFormat::Rgba8Unorm, None, 1, None);
        let buffer = |size, usage| {
            device.create_buffer(&BufferDescriptor {
                label: None,
                size,
                usage: usage | BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let screen = buffer(
            16 + std::mem::size_of::<crate::light::Light>() as u64,
            BufferUsages::UNIFORM,
        );
        let buf = buffer((64 * MAX) as u64, BufferUsages::VERTEX);
        let inputs = [
            BindGroupEntry {
                binding: 0,
                resource: BindingResource::TextureView(&view),
            },
            BindGroupEntry {
                binding: 1,
                resource: BindingResource::Sampler(&sampler),
            },
            BindGroupEntry {
                binding: 2,
                resource: screen.as_entire_binding(),
            },
            BindGroupEntry {
                binding: 3,
                resource: BindingResource::TextureView(&movie_view),
            },
        ];
        let bind = device.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &inputs,
        });
        let atmosphere_inputs = device.create_bind_group(&BindGroupDescriptor {
            label: Some("Cloud light inputs"),
            layout: &atmosphere_pipeline.get_bind_group_layout(0),
            entries: &inputs[..3],
        });
        let mut gpu = Self {
            window,
            surface,
            device,
            queue,
            config,
            pipeline,
            atmosphere_pipeline,
            atmosphere_inputs,
            atmosphere: None,
            bind,
            buf,
            screen,
            depth: None,
            samples,
            multisampled: None,
            atlas,
            movie,
            loaded: None,
            #[cfg(target_arch = "wasm32")]
            quality: Quality::default(),
            draw,
        };
        gpu.resize(size.width.max(1), size.height.max(1));
        gpu
    }
    pub fn resize(&mut self, w: u32, h: u32) {
        if w == 0 || h == 0 {
            return;
        }
        // Winit reports physical pointer coordinates even when rendering below display resolution.
        #[cfg(target_arch = "wasm32")]
        let (w, h) = {
            // Device-pixel observers can report a different scale from
            // devicePixelRatio, which winit uses to convert pointer events.
            // Use that same coordinate space for the backing texture.
            use winit::platform::web::WindowExtWebSys;
            let canvas = self.window.canvas().unwrap();
            let dpr = self.window.scale_factor() as f32;
            let w = canvas.client_width().max(1) as f32 * dpr;
            let h = canvas.client_height().max(1) as f32 * dpr;
            let long = w.max(h);
            let short = w.min(h);
            let ratio =
                (long / 1920.).max(short / 1080.).max(1.) * [1., 1.25, 1.5][self.quality.level];
            self.quality.input_scale = ratio;
            (
                ((w / ratio).round() as u32).max(1),
                ((h / ratio).round() as u32).max(1),
            )
        };
        if self.atmosphere.is_some() && (w, h) == (self.config.width, self.config.height) {
            return;
        }
        // March the same 16 samples at half width and height. Reuse the
        // target across frames, including menus which skip the light pass.
        let light = self
            .device
            .create_texture(&TextureDescriptor {
                label: Some("Cloud light"),
                size: Extent3d {
                    width: w.div_ceil(2),
                    height: h.div_ceil(2),
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: TextureDimension::D2,
                format: TextureFormat::Rgba8Unorm,
                usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
            .create_view(&Default::default());
        let bind = self.device.create_bind_group(&BindGroupDescriptor {
            label: Some("Cloud light output"),
            layout: &self.pipeline.get_bind_group_layout(1),
            entries: &[BindGroupEntry {
                binding: 0,
                resource: BindingResource::TextureView(&light),
            }],
        });
        self.atmosphere = Some((light, bind));
        let attachment = |label, format| {
            self.device
                .create_texture(&TextureDescriptor {
                    label: Some(label),
                    size: Extent3d {
                        width: w,
                        height: h,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: self.samples,
                    dimension: TextureDimension::D2,
                    format,
                    usage: TextureUsages::RENDER_ATTACHMENT,
                    view_formats: &[],
                })
                .create_view(&Default::default())
        };
        self.depth = Some(attachment("Terrain depth", TextureFormat::Depth32Float));
        self.multisampled =
            (self.samples > 1).then(|| attachment("Scene color", self.config.format));
        self.config.width = w;
        self.config.height = h;
        self.draw.size = v(w as f32, h as f32) / self.scale();
        self.surface.configure(&self.device, &self.config);
        self.queue.write_buffer(
            &self.screen,
            0,
            bytemuck::cast_slice(&[self.draw.size.x, self.draw.size.y, W as f32, H as f32]),
        );
    }
    pub fn scale(&self) -> f32 {
        (self.config.width as f32 / 1040.).min(self.config.height as f32 / 800.)
    }
    pub fn present(&mut self) -> bool {
        if !std::mem::take(&mut self.draw.showing_film) {
            self.draw.film = None;
        }
        if let Some(pixels) = self.draw.movie_pixels.take() {
            self.queue.write_texture(
                self.movie.as_image_copy(),
                &pixels,
                TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(film::WIDTH as u32),
                    rows_per_image: None,
                },
                self.movie.size(),
            );
        }
        if let Some(index) = self
            .draw
            .illustration
            .take()
            .filter(|i| Some(*i) != self.loaded)
        {
            let img = decode(crate::storybook::PAINTINGS[index]);
            let r = self.draw.images["painting"];
            assert_eq!(r.size, v(img.w as f32, img.h as f32));
            upload(&self.queue, &self.atlas, r, &img.pixels);
            self.loaded = Some(index);
        }
        for track in &mut self.draw.gallery {
            if let Some(key) = track
                .requested
                .take()
                .filter(|k| Some(*k) != track.resident)
            {
                let (_, bytes) = ART.iter().find(|(name, _)| *name == key).unwrap();
                let img = decode(bytes);
                upload(&self.queue, &self.atlas, self.draw.images[key], &img.pixels);
                track.resident = Some(key);
            }
        }
        self.queue
            .write_buffer(&self.screen, 16, bytemuck::bytes_of(&self.draw.light));
        let atmosphere_index = self.draw.atmosphere_index.take();
        let data = &mut self.draw.batch;
        let frame = match self.surface.get_current_texture() {
            Ok(f) => f,
            Err(e) => {
                data.clear();
                if matches!(e, SurfaceError::Lost | SurfaceError::Outdated) {
                    self.surface.configure(&self.device, &self.config)
                }
                return false;
            }
        };
        let target = frame.texture.create_view(&TextureViewDescriptor {
            format: self.config.view_formats.first().copied(),
            ..Default::default()
        });
        let mut encoder = self.device.create_command_encoder(&Default::default());
        self.queue
            .write_buffer(&self.buf, 0, bytemuck::cast_slice(data));
        let (light, light_bind) = self.atmosphere.as_ref().unwrap();
        if let Some(index) = atmosphere_index {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("Volumetric lighting"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: light,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(Color::TRANSPARENT),
                        store: StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.atmosphere_pipeline);
            pass.set_bind_group(0, &self.atmosphere_inputs, &[]);
            // Reuse the fullscreen sprite's camera and cloud atlas coordinates.
            let offset = (index * std::mem::size_of::<Sprite>()) as u64;
            pass.set_vertex_buffer(0, self.buf.slice(offset..));
            pass.draw(0..6, 0..1);
        }
        {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: self.multisampled.as_ref().unwrap_or(&target),
                    resolve_target: self.multisampled.as_ref().map(|_| &target),
                    ops: Operations {
                        load: LoadOp::Clear(Color {
                            r: 0.027,
                            g: 0.31,
                            b: 0.40,
                            a: 1.,
                        }),
                        store: if self.samples > 1 {
                            StoreOp::Discard
                        } else {
                            StoreOp::Store
                        },
                    },
                })],
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view: self.depth.as_ref().unwrap(),
                    depth_ops: Some(Operations {
                        load: LoadOp::Clear(1.),
                        store: StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bind, &[]);
            pass.set_bind_group(1, light_bind, &[]);
            pass.set_vertex_buffer(0, self.buf.slice(..));
            pass.draw(0..6, 0..data.len() as u32);
        }
        data.clear();
        self.queue.submit([encoder.finish()]);
        self.window.pre_present_notify();
        frame.present();
        #[cfg(target_os = "ios")]
        {
            static FIRST: std::sync::Once = std::sync::Once::new();
            FIRST.call_once(|| {
                eprintln!(
                    "Featherman presented first frame {}x{} px",
                    self.config.width, self.config.height
                )
            });
        }
        true
    }
}
#[test]
fn cloud_lattice_wraps_at_the_texel_boundary() {
    let tile = cloud_lattice();
    let width = tile.w as usize;
    let pixels = tile.pixels.as_chunks::<4>().0;
    assert_eq!(width, 513);
    assert_eq!(tile.h, tile.w);
    assert!(pixels.iter().any(|p| p[3] > 200));
    for i in 0..width {
        assert_eq!(pixels[i], pixels[(width - 1) * width + i]);
        assert_eq!(pixels[i * width], pixels[(i + 1) * width - 1]);
    }
}

#[test]
fn gallery_tracks_fit_one_slot_per_layer() {
    let mut counts = [0; 3];
    let mut sizes = [None; 3];
    for &(name, bytes) in ART {
        if let Some(i) = gallery_track(name) {
            counts[i] += 1;
            let img = decode(bytes);
            assert_eq!(*sizes[i].get_or_insert((img.w, img.h)), (img.w, img.h));
        }
    }
    assert_eq!(counts, [41, 50, 30]);
    for (scene, end) in [("squid", 81), ("loading", 40)] {
        for t in 0..=end {
            let mut seen = [false; 3];
            for part in crate::scene::sample(scene, t as f32, V::zeros(), 1., 0.) {
                if let Some(i) = gallery_track(part.art) {
                    assert!(!seen[i]);
                    seen[i] = true;
                }
            }
        }
    }
}

#[test]
fn flight_atlas() {
    use std::collections::HashSet;
    let atlas = decode(include_bytes!("../flight.png"));
    assert_eq!((atlas.w, atlas.h), (2048, 3840));
    let mut poses = HashSet::new();
    for index in 0..120 {
        let mut alpha = Vec::with_capacity(256 * 256);
        for y in 0..256 {
            let offset = ((index / 8 * 256 + y) * 2048 + index % 8 * 256) * 4;
            let row = &atlas.pixels[offset..offset + 1024];
            assert_eq!((row[3], row[1023]), (0, 0));
            alpha.extend(row.iter().skip(3).step_by(4).copied());
        }
        assert!(alpha[..256]
            .iter()
            .chain(&alpha[255 * 256..])
            .all(|a| *a == 0));
        assert!(alpha.iter().filter(|a| **a > 127).count() > 4000);
        assert!(poses.insert(alpha), "duplicate silhouette at pose {index}");
    }
}

#[test]
fn tutorial_water_has_no_horizontal_mask_seams() {
    let mut alpha = Vec::new();
    for (name, y0) in [("chapter1_0", 0), ("chapter1_1", 2048)] {
        let mut img = decode(ART.iter().find(|(key, _)| *key == name).unwrap().1);
        mask_tutorial_water(&mut img, y0);
        alpha.extend(img.pixels.as_chunks::<4>().0.iter().map(|p| p[3]));
    }
    let rows = alpha.as_chunks::<2048>().0;
    assert_eq!(rows[2480][638], 255, "painted mountain island");
    // Former mask boundaries and the actual join between the map sheets.
    for y in [850, 2048, 3150] {
        let jump: usize = rows[y]
            .iter()
            .zip(&rows[y - 1])
            .map(|(a, b)| a.abs_diff(*b) as usize)
            .sum();
        assert!(jump < rows[y].len() * 2, "opacity seam at map row {y}");
        assert!(rows[y].contains(&32));
    }
}

#[test]
fn relief_matches_source_bounds() {
    for name in ["set3m", "set3c", "set3f", "set3w", "set3island1", "cliff4"] {
        let image = decode(ART.iter().find(|(key, _)| *key == name).unwrap().1);
        let mesh = Relief::from_art(name, &image).unwrap();
        let stride = mesh.cols + 1;
        assert!(mesh.heights.iter().any(|h| *h > 6.));
        assert!(mesh
            .heights
            .chunks_exact(stride)
            .all(|row| row[0] == 0. && row[mesh.cols] == 0.));
        let full = mesh.step.component_mul(&v(
            mesh.cols as f32,
            (mesh.heights.len() / stride - 1) as f32,
        ));
        assert!((full - v(image.w as f32, image.h as f32)).norm() < 0.01);
    }
}

#[test]
fn pickup_animation_at_144_hz() {
    for (name, count) in [
        ("fish", 32),
        ("shrimp", 31),
        ("insect", 32),
        ("crab", 30),
        ("feather", 33),
    ] {
        for i in 0..count {
            let key = format!("{name}/{i}");
            let img = decode(ART.iter().find(|(k, _)| *k == key).unwrap().1);
            assert_eq!((img.w, img.h), (90, 90), "{key}");
        }
        let dt = 1. / 144.;
        for frame in 0..288 {
            let t = frame as f32 * dt;
            let (i, j, a) = loop_pose(t, count);
            assert_eq!(j, (i + 1) % count);
            let (next, _, b) = loop_pose(t + dt, count);
            let advance = ((next + count - i) % count) as f32 + b - a;
            assert!((advance - 25. * dt).abs() < 0.00002);
            assert!(coin_turn(t + dt) > coin_turn(t));
        }
    }
    assert!((coin_turn(1.45) - std::f32::consts::TAU).abs() < 0.00001);
    for side in ["a", "b"] {
        let key = format!("spritesheets/collectibles/gold/gold4{side}.png");
        let img = decode(ART.iter().find(|(k, _)| *k == key).unwrap().1);
        assert_eq!((img.w, img.h), (200, 200));
    }
}

#[test]
fn all_original_paintings_fit_the_streaming_slot() {
    for bytes in crate::storybook::PAINTINGS {
        let img = decode(bytes);
        assert_eq!((img.w, img.h), (1768, 2500));
        assert_eq!(img.pixels.len(), 1768 * 2500 * 4);
    }
}
