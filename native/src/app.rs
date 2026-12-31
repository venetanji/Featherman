mod audio;
mod controls;
#[cfg_attr(target_arch = "wasm32", path = "web_film.rs")]
mod film;
mod flyway;
mod game;
mod gpu;
mod island;
mod light;
mod routes;
mod scene;
mod store;
mod story;
mod storybook;
mod terrain;
#[cfg(target_arch = "wasm32")]
mod web;
type V = rapier2d::na::Vector2<f32>;
fn v(x: f32, y: f32) -> V {
    V::new(x, y)
}
mod title;
mod ui;
mod view;
use game::{Game, Mode, STEP};
use gilrs::{Axis, Button, EventType, Gilrs};
#[cfg(not(target_arch = "wasm32"))]
use std::time::{Instant, SystemTime};
use std::{collections::HashSet, sync::atomic::Ordering::Relaxed};
#[cfg(target_arch = "wasm32")]
use web_time::{Instant, SystemTime};
use winit::{
    application::ApplicationHandler,
    event::{ElementState, MouseButton, TouchPhase, WindowEvent},
    event_loop::{ActiveEventLoop, EventLoop},
    keyboard::{KeyCode as Key, PhysicalKey},
    window::{Fullscreen, WindowId},
};
struct FlightDrag {
    origin: V,
    steered: bool,
}
impl FlightDrag {
    fn new(origin: V) -> Self {
        Self {
            origin,
            steered: false,
        }
    }
    fn direction(&self, cursor: V) -> Option<V> {
        let delta = cursor - self.origin;
        (delta.norm_squared() >= 9. * 9.).then_some(delta)
    }
}

struct App {
    game: Game,
    gpu: Option<gpu::Gpu>,
    #[cfg(target_arch = "wasm32")]
    pending: std::rc::Rc<std::cell::RefCell<Option<gpu::Gpu>>>,
    pads: Option<Gilrs>,
    keys: HashSet<Key>,
    cursor: V,
    drag: Option<FlightDrag>,
    touch_id: Option<u64>,
    prev: Instant,
    acc: f64,
    menu_time: f64,
    title_time: f64,
    previous_mode: Mode,
    gallery: Option<usize>,
    intro: f32,
    bench: bool,
    frames: usize,
    start: Instant,
    frame_times: Vec<f64>,
    focused: bool,
    wait_for_neutral: bool,
    tap: Option<V>,
}
impl App {
    fn new(game: Game, pads: Option<Gilrs>, bench: bool, reel: bool) -> Self {
        Self {
            game,
            gpu: None,
            #[cfg(target_arch = "wasm32")]
            pending: Default::default(),
            pads,
            keys: HashSet::new(),
            cursor: V::zeros(),
            drag: None,
            touch_id: None,
            prev: Instant::now(),
            menu_time: 0.,
            title_time: 0.,
            previous_mode: Mode::Menu,
            gallery: None,
            // The browser already played intro.csd before downloading the game.
            intro: if cfg!(target_arch = "wasm32") || bench || reel {
                2.
            } else {
                0.
            },
            acc: 0.,
            bench,
            frames: 0,
            start: Instant::now(),
            frame_times: if bench {
                Vec::with_capacity(720)
            } else {
                Vec::new()
            },
            focused: true,
            wait_for_neutral: false,
            tap: None,
        }
    }

    fn key(&mut self, k: Key) {
        if self.game.track.open {
            if matches!(k, Key::Tab | Key::Escape | Key::Space | Key::Enter) {
                self.game.track.open = false;
                self.wait_for_neutral = true;
            }
            return;
        }
        if k == Key::Tab
            && self.game.mode == Mode::Fly
            && self.game.id != 0
            && self.gallery.is_none()
        {
            self.game.track.open = true;
            self.tap = None;
            self.drag = None;
            return;
        }
        if k == Key::F2 {
            self.gallery = if self.gallery.is_none() {
                Some(0)
            } else {
                None
            };
            self.menu_time = 0.;
            self.intro = 2.;
            self.tap = None;
            self.drag = None;
            return;
        }
        if let Some(i) = self.gallery {
            let n = scene::count();
            self.gallery = match k {
                Key::ArrowLeft | Key::ArrowUp => Some((i + n - 1) % n),
                Key::ArrowRight | Key::ArrowDown => Some((i + 1) % n),
                Key::Escape => None,
                _ => Some(i),
            };
            self.menu_time = 0.;
            return;
        }
        if self.intro < 2. && matches!(k, Key::Space | Key::Enter | Key::Escape) {
            self.intro = 2.;
            self.menu_time = 0.;
            return;
        }
        let g = &mut self.game;
        match k {
            Key::Enter | Key::Space | Key::NumpadEnter => {
                // Let a landing stick even when the pilot is still holding the approach.
                self.wait_for_neutral = matches!(g.mode, Mode::Fly | Mode::Story);
                self.tap = None;
                g.activate()
            }
            Key::Escape | Key::KeyP => g.back(),
            Key::KeyR if g.mode == Mode::Pause => g.retry(),
            Key::KeyC => {
                g.classic = !g.classic;
                g.message = (
                    if g.classic {
                        "Cocos wings"
                    } else {
                        "GAG wings"
                    },
                    1.4,
                );
            }
            Key::KeyM => {
                g.sound.music.fetch_xor(true, Relaxed);
            }
            Key::KeyF => {
                g.sound.effects.fetch_xor(true, Relaxed);
            }
            Key::KeyZ if g.mode == Mode::Fly => g.zoom.cycle(),
            Key::KeyG => {
                g.guide = !g.guide;
                g.message = (if g.guide { "Guide on" } else { "Guide off" }, 1.3)
            }
            Key::F6 if g.mode == Mode::Fly => {
                let (offset, name) = light::next_phase(g.time, g.sky_offset);
                g.sky_offset = offset;
                g.message = (name, 1.3);
            }
            Key::F11 => {
                if let Some(gpu) = &self.gpu {
                    let w = &gpu.window;
                    w.set_fullscreen(
                        w.fullscreen()
                            .is_none()
                            .then_some(Fullscreen::Borderless(None)),
                    )
                }
            }
            _ if g.choices() > 0 => {
                let n = g.choices();
                match k {
                    Key::ArrowUp | Key::KeyW | Key::ArrowLeft | Key::KeyA => {
                        g.select = (g.select + n - 1) % n
                    }
                    Key::ArrowDown | Key::KeyS | Key::ArrowRight | Key::KeyD => {
                        g.select = (g.select + 1) % n
                    }
                    _ => (),
                }
            }
            _ if g.mode == Mode::Fly && !self.wait_for_neutral => {
                self.tap = match k {
                    Key::ArrowUp | Key::KeyW => Some(v(0., -1.)),
                    Key::ArrowDown | Key::KeyS => Some(v(0., 1.)),
                    Key::ArrowLeft | Key::KeyA => Some(v(-1., 0.)),
                    Key::ArrowRight | Key::KeyD => Some(v(1., 0.)),
                    Key::KeyX => Some(v(g.angle.sin(), -g.angle.cos())),
                    _ => self.tap,
                };
            }
            _ => (),
        }
    }
    fn mouse(&mut self, down: bool) {
        if self.game.track.open {
            if down {
                self.game.track.open = false;
            }
            return;
        }
        if self.gallery.is_some() {
            if down {
                self.key(Key::ArrowRight)
            }
            return;
        }
        if self.intro < 2. {
            if down {
                self.intro = 2.;
                self.menu_time = 0.;
            }
            return;
        }
        if !down {
            self.drag = None;
            return;
        }
        if self.game.mode == Mode::Fly {
            match ui::choice(
                self.gpu.as_ref().unwrap().draw.size,
                &self.game,
                self.cursor,
            ) {
                Some(0) => self.game.back(),
                Some(1) => self.key(Key::Tab),
                Some(2) => self.game.zoom.cycle(),
                _ => self.drag = Some(FlightDrag::new(self.cursor)),
            }
        } else if let Some(i) = ui::choice(
            self.gpu.as_ref().unwrap().draw.size,
            &self.game,
            self.cursor,
        ) {
            self.game.select = i;
            self.game.activate()
        }
    }
    fn release(&mut self) {
        let Some(drag) = self.drag.take() else { return };
        if drag.steered || self.game.mode != Mode::Fly || self.game.hatch.is_some() {
            return;
        }
        // A swipe between simulation steps still gets one beat. A landing
        // tap supersedes any swipe that hasn't been consumed yet.
        self.tap = drag.direction(self.cursor);
        if self.tap.is_none() {
            self.game.activate();
        }
    }
    fn input(&mut self) -> (V, bool) {
        let mut pad = V::zeros();
        let mut held = self.drag.is_some();
        let mut commands = Vec::new();
        if let Some(pads) = &mut self.pads {
            while let Some(e) = pads.next_event() {
                if let EventType::ButtonPressed(b, _) = e.event {
                    let key = match b {
                        Button::South => Key::Space,
                        Button::East | Button::Start => Key::Escape,
                        Button::Select => Key::Tab,
                        Button::DPadDown => Key::ArrowDown,
                        Button::DPadUp => Key::ArrowUp,
                        Button::DPadLeft => Key::ArrowLeft,
                        Button::DPadRight => Key::ArrowRight,
                        Button::West => Key::KeyG,
                        Button::North => Key::KeyZ,
                        _ => continue,
                    };
                    commands.push(key);
                }
            }
            for (_, p) in pads.gamepads() {
                held |= p.is_pressed(Button::South);
                let stick = v(p.value(Axis::LeftStickX), -p.value(Axis::LeftStickY));
                let len = stick.norm();
                if len > 0.22 {
                    pad += stick * ((len - 0.22) / 0.78 / len)
                }
                let b = |button| p.is_pressed(button) as i32 as f32;
                pad += v(
                    b(Button::DPadRight) - b(Button::DPadLeft),
                    b(Button::DPadDown) - b(Button::DPadUp),
                );
            }
        }
        if !self.focused {
            return (V::zeros(), false);
        }
        for k in commands {
            self.key(k)
        }
        let key = |a, b| (self.keys.contains(&a) || self.keys.contains(&b)) as i32 as f32;
        let mut dir = pad
            + v(
                key(Key::ArrowRight, Key::KeyD) - key(Key::ArrowLeft, Key::KeyA),
                key(Key::ArrowDown, Key::KeyS) - key(Key::ArrowUp, Key::KeyW),
            );
        if let Some(d) = self
            .drag
            .as_ref()
            .and_then(|drag| drag.direction(self.cursor))
        {
            dir += d / 78.;
        }
        if self.wait_for_neutral {
            self.wait_for_neutral = dir.norm_squared() > 0.001;
            dir = V::zeros();
        }
        (
            dir,
            held || self.keys.contains(&Key::Space) || self.keys.contains(&Key::Enter),
        )
    }
    fn advance(&mut self, dir: V, held: bool) {
        // A render at 144 Hz may have no 120 Hz physics step.
        if self.acc >= STEP {
            if let Some(drag) = &mut self.drag {
                drag.steered |= drag.direction(self.cursor).is_some();
            }
        }
        while self.acc >= STEP {
            let tap = self.tap.take().unwrap_or_default();
            self.game.tick(
                if self.bench {
                    v(0., -1.)
                } else if dir.norm_squared() > 0.001 {
                    dir
                } else {
                    tap
                },
                held,
            );
            self.acc -= STEP
        }
    }
    fn redraw(&mut self, el: &ActiveEventLoop) {
        let now = Instant::now();
        let dt = if self.bench {
            1. / 144.
        } else {
            (now - self.prev).as_secs_f64().min(0.1)
        };
        self.prev = now;
        let (dir, held) = self.input();
        if self.previous_mode != self.game.mode {
            self.previous_mode = self.game.mode;
            self.menu_time = 0.;
        }
        if self.intro < 2. {
            self.intro += dt as f32;
            self.menu_time = 0.;
        } else {
            self.menu_time += dt;
        }
        self.title_time += dt;
        if self.gallery.is_none()
            && !self.game.track.open
            && (self.focused || self.game.mode != Mode::Story)
        {
            self.acc += dt;
        }
        self.advance(dir, held);
        if self.game.mode == Mode::Fly && !self.game.track.open && self.gallery.is_none() {
            self.game.zoom.animate(dt as f32);
        }
        let gpu = self.gpu.as_mut().unwrap();
        if let Some(i) = self.gallery {
            scene::preview(&mut gpu.draw, i, self.menu_time as f32);
        } else if self.intro < 2. {
            let d = &mut gpu.draw;
            let c = d.size * 0.5;
            let fade = ((2. - self.intro) / 0.56).clamp(0., 1.);
            if fade < 1. {
                ui::lobby(d, &self.game, self.title_time as f32);
            }
            d.panel(c, d.size, 0., 0, fade);
            for mut part in scene::sample("intro", self.intro * 60., c + v(-232., 371.2), 0.58, 0.)
            {
                part.alpha *= fade;
                if part.name == "black" {
                    d.panel(part.p, part.size.abs(), 0., 0, part.alpha);
                }
                part.paint(d)
            }
        } else {
            view::render(
                &mut gpu.draw,
                &self.game,
                self.menu_time,
                self.title_time as f32,
                (self.acc / STEP) as f32,
            );
        }
        if !gpu.present() {
            return;
        }
        let g = &self.game;
        if g.mode == Mode::Story {
            if !self.focused || self.gallery.is_some() {
                g.sound.quiet();
            } else if let Some(t) = gpu.draw.film_time(g.story.age) {
                g.sound.scene(g.story.sound_slot(), t);
            }
        } else {
            let on_route = matches!(g.mode, Mode::Fly | Mode::Shop | Mode::Pause | Mode::Won);
            g.sound.world(
                on_route && gpu.draw.light.ambient[3] > 0.5,
                on_route && g.south,
            );
        }
        if self.focused
            && self.game.mode == Mode::Story
            && self.game.select == 0
            && gpu.draw.film_finished(self.game.story.age)
            && self.game.story.auto_turn()
        {
            self.game.turn_page();
        }
        #[cfg(target_arch = "wasm32")]
        {
            if self.frames == 0 {
                web::ready();
            }
            self.game.sound.update_web();
            if self.focused && self.game.mode == Mode::Fly {
                gpu.adapt(dt as f32);
            }
        }
        self.frames += 1;
        if self.bench {
            let end = Instant::now();
            if self.frames > 60 {
                self.frame_times
                    .push((end - self.start).as_secs_f64() * 1000.);
            }
            self.start = end;
            if self.frames == 780 {
                self.frame_times.sort_unstable_by(f64::total_cmp);
                let seconds = self.frame_times.iter().sum::<f64>() / 1000.;
                let percentile =
                    |p: usize| self.frame_times[(p * self.frame_times.len()).div_ceil(100) - 1];
                println!(
                    "{} x {} surface, 720 presented frames in {:.3}s, {:.1} fps, frame ms p50 {:.2} p95 {:.2} p99 {:.2}",
                    gpu.window.inner_size().width,
                    gpu.window.inner_size().height,
                    seconds, 720. / seconds, percentile(50), percentile(95), percentile(99)
                );
                el.exit()
            }
        }
    }
}
impl ApplicationHandler for App {
    #[cfg(any(target_os = "android", target_os = "ios"))]
    fn suspended(&mut self, _: &ActiveEventLoop) {
        self.game.sound.quiet();
        self.drag = None;
        self.tap = None;
        self.keys.clear();
        self.touch_id = None;
        if self.game.mode == Mode::Fly && !self.game.track.open {
            self.game.back();
        }
        // Android invalidates the surface before the callback returns.
        #[cfg(target_os = "android")]
        {
            self.gpu = None;
        }
    }
    fn resumed(&mut self, el: &ActiveEventLoop) {
        #[cfg(target_arch = "wasm32")]
        {
            let window = gpu::Gpu::window(el);
            let pending = self.pending.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let gpu = gpu::Gpu::new(window.clone()).await;
                pending.replace(Some(gpu));
                window.request_redraw();
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        if self.gpu.is_none() {
            self.gpu = Some(pollster::block_on(gpu::Gpu::new(gpu::Gpu::window(el))));
            self.prev = Instant::now();
        }
    }
    fn about_to_wait(&mut self, _: &ActiveEventLoop) {
        if let Some(gpu) = &self.gpu {
            gpu.window.request_redraw()
        }
    }
    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, e: WindowEvent) {
        #[cfg(target_arch = "wasm32")]
        if self.gpu.is_none() {
            self.gpu = self.pending.take();
            self.prev = Instant::now();
        }
        let Some(gpu) = &mut self.gpu else { return };
        match e {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::Resized(s) => gpu.resize(s.width, s.height),
            WindowEvent::Focused(f) => {
                self.focused = f;
                if !f && self.game.mode == Mode::Story {
                    self.game.sound.quiet();
                }
                if !f && !self.bench {
                    self.keys.clear();
                    self.touch_id = None;
                    self.tap = None;
                    self.drag = None;
                    if self.game.mode == Mode::Fly && !self.game.track.open {
                        self.game.back()
                    }
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(key) = event.physical_key {
                    if event.state.is_pressed() {
                        if !event.repeat {
                            self.keys.insert(key);
                            if !cfg!(target_arch = "wasm32")
                                && key == Key::Escape
                                && self.game.mode == Mode::Menu
                                && self.gallery.is_none()
                                && self.intro >= 2.
                            {
                                el.exit()
                            } else {
                                self.key(key)
                            }
                        }
                    } else {
                        self.keys.remove(&key);
                    }
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor = v(position.x as f32, position.y as f32) / gpu.input_scale();
                if let Some(i) = ui::choice(gpu.draw.size, &self.game, self.cursor) {
                    self.game.select = i
                }
            }
            WindowEvent::MouseInput {
                button: MouseButton::Left,
                state,
                ..
            } => {
                if state == ElementState::Pressed {
                    self.mouse(true)
                } else {
                    self.release()
                }
            }
            WindowEvent::Touch(touch) => {
                let pos = v(touch.location.x as f32, touch.location.y as f32) / gpu.input_scale();
                if touch.phase == TouchPhase::Started {
                    // A second thumb can change zoom without moving or releasing
                    // the steering finger. Its release must never trigger a landing.
                    if self.game.mode == Mode::Fly
                        && !self.game.track.open
                        && self.gallery.is_none()
                        && self.intro >= 2.
                        && ui::choice(gpu.draw.size, &self.game, pos) == Some(2)
                    {
                        self.game.zoom.cycle();
                        return;
                    }
                    self.game.use_touch_controls();
                    if self.touch_id.is_none() {
                        self.touch_id = Some(touch.id);
                    }
                }
                if self.touch_id != Some(touch.id) {
                    return;
                }
                self.cursor = pos;
                match touch.phase {
                    TouchPhase::Started => self.mouse(true),
                    TouchPhase::Ended | TouchPhase::Cancelled => {
                        self.touch_id = None;
                        if touch.phase == TouchPhase::Ended {
                            self.release();
                        } else {
                            self.mouse(false);
                        }
                    }
                    TouchPhase::Moved => (),
                }
            }
            WindowEvent::RedrawRequested => self.redraw(el),
            _ => (),
        }
    }
}
#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn main() {
    #[cfg(target_arch = "wasm32")]
    std::panic::set_hook(Box::new(|panic| web::fail(&panic.to_string())));
    launch(EventLoop::new().unwrap(), story::directory())
}

fn launch(event_loop: EventLoop<()>, save_dir: Option<std::path::PathBuf>) {
    let args = |arg: &str| !cfg!(target_arch = "wasm32") && std::env::args().any(|a| a == arg);
    if args("--font-license") {
        println!("{}", include_str!("../../fonts/Vanilla.txt"));
        println!("{}", include_str!("../../fonts/OFL.txt"));
        return;
    }
    let bench = args("--benchmark");
    let reel = args("--story-reel");
    let sound = audio::Sound::new();
    #[cfg(target_arch = "wasm32")]
    sound.init_web();
    #[cfg(not(target_arch = "wasm32"))]
    let _stream = if bench || args("--silent") {
        None
    } else {
        sound
            .start()
            .map_err(|e| eprintln!("Audio unavailable: {e}"))
            .ok()
    };
    let seed = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_nanos() as u64;
    let mut game = Game::new(
        if bench { 3 } else { 0 },
        if bench { 745 } else { seed },
        sound,
    );
    if !bench {
        game.story = story::Story::load(save_dir);
        game.menu();
        if reel {
            game.watch_story();
        }
    }
    let app = App::new(game, Gilrs::new().ok(), bench, reel);
    #[cfg(not(target_arch = "wasm32"))]
    event_loop.run_app(&mut { app }).unwrap();
    #[cfg(target_arch = "wasm32")]
    {
        use winit::platform::web::EventLoopExtWebSys;
        event_loop.spawn_app(app);
    }
}

#[cfg(test)]
mod pointer_tests {
    use super::*;

    fn flight() -> App {
        let mut game = Game::new(1, 745, audio::Sound::new());
        game.hazards.clear();
        game.map.items.clear();
        let mut app = App::new(game, None, false, false);
        app.intro = 2.;
        app.drag = Some(FlightDrag::new(V::zeros()));
        app.cursor = v(80., 0.);
        app
    }

    fn step(app: &mut App) {
        let (dir, held) = app.input();
        app.acc += STEP;
        app.advance(dir, held);
    }

    #[test]
    fn releasing_a_steering_drag_glides_without_an_extra_beat() {
        let mut app = flight();
        step(&mut app);
        let beats = app.game.beats;
        app.release();
        step(&mut app);
        assert!(app.game.soaring);
        assert_eq!(app.game.beats, beats);
    }

    #[test]
    fn returning_to_the_drag_origin_is_not_a_landing_tap() {
        let mut app = flight();
        step(&mut app);
        app.cursor = V::zeros();
        app.release();
        step(&mut app);
        assert!(!app.game.resting && app.game.soaring);
    }

    #[test]
    fn short_swipes_count_once_but_a_later_landing_cancels_a_pending_flap() {
        let mut app = flight();
        let (dir, held) = app.input();
        app.acc = STEP * 0.5;
        app.advance(dir, held);
        app.release();
        step(&mut app);
        assert_eq!(app.game.beats, 1);
        app.drag = Some(FlightDrag::new(V::zeros()));
        app.release();
        app.drag = Some(FlightDrag::new(app.cursor));
        app.release();
        step(&mut app);
        assert!(app.game.resting);
    }
}
