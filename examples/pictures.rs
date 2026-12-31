//! Saves pictures of all scenes: cargo run --example pictures FOLDER
//! Uses a built-in piece of music, so nothing has to be playing.
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

use eframe::egui::{self, ColorImage, ViewportCommand};
use synthorizon::analysis::{Analyzer, RATE, demo};
use synthorizon::gui::{self, App};
use synthorizon::scene::{Scene, THEMES};

struct Camera {
    app: App,
    dir: PathBuf,
    shots: Vec<(Scene, usize)>,
    number: usize,
    since: Instant,
    asked: bool,
    images: (Sender<ColorImage>, Receiver<ColorImage>),
    frames: u32,
}

impl eframe::App for Camera {
    fn logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.app.logic(ctx, frame);
        self.frames += 1;
        let Some(&(scene, theme)) = self.shots.get(self.number) else {
            ctx.send_viewport_cmd(ViewportCommand::Close);
            return;
        };
        self.app.hide_controls();
        self.app.show(scene, theme);
        if let Ok(im) = self.images.1.try_recv() {
            let name = format!("{scene:?}_{theme}.png").to_lowercase();
            let (w, h) = (im.width() as u32, im.height() as u32);
            let path = self.dir.join(name);
            image::save_buffer(path, im.as_raw(), w, h, image::ColorType::Rgba8).unwrap();
            let fps = self.frames as f32 / self.since.elapsed().as_secs_f32();
            println!("{scene:?} {theme}: {fps:.0} frames/s");
            self.number += 1;
            self.since = Instant::now();
            self.asked = false;
            self.frames = 0;
        } else if !self.asked && self.since.elapsed() > Duration::from_millis(1100) {
            self.asked = true;
            let tx = self.images.0.clone();
            ctx.request_screenshot(move |im| _ = tx.send((*im).clone()));
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        self.app.ui(ui, frame);
    }
}

fn main() {
    let dir = PathBuf::from(std::env::args().nth(1).expect("folder is missing"));
    let mut shots = vec![(Scene::Bars, 0), (Scene::Waves, 0)];
    shots.extend((0..THEMES.len()).map(|t| (Scene::Horizon, t)));
    let create: eframe::AppCreator = Box::new(|cc| {
        let app = App::silent(cc);
        let state = app.state();
        std::thread::spawn(move || {
            let (mut a, start) = (Analyzer::default(), Instant::now());
            for step in 0..usize::MAX {
                let block: Vec<_> = (0..512).map(|i| demo(step * 512 + i)).collect();
                *state.lock().unwrap() = a.push(&block);
                let next = Duration::from_secs_f64((step * 512) as f64 / f64::from(RATE));
                std::thread::sleep(next.saturating_sub(start.elapsed()));
            }
        });
        Ok(Box::new(Camera {
            app,
            dir,
            shots,
            number: 0,
            since: Instant::now(),
            asked: false,
            images: channel(),
            frames: 0,
        }))
    });
    eframe::run_native("Pictures", gui::options(), create).unwrap();
}
