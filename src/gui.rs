//! Window and controls
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use eframe::egui::{self, Align2, Color32, Key, Sense, ViewportCommand, vec2};
use eframe::egui_glow;

use crate::analysis::State;
use crate::audio::{Listener, Source};
use crate::desktop::Menu;
use crate::scene::{Colors, Renderer, Scene, THEMES, View};

const NAME: &str = "Synthorizon";
const SCENES: [Scene; 3] = [Scene::Horizon, Scene::Bars, Scene::Waves];
/// The controls disappear when the mouse has not moved for this long
const REST: Duration = Duration::from_millis(2500);

pub struct App {
    ctx: egui::Context,
    state: Arc<Mutex<State>>,
    listener: Option<Listener>,
    source: Source,
    renderer: Option<Result<Arc<Renderer>, String>>,
    scene: Scene,
    theme: usize,
    /// Colors glide to the chosen theme
    colors: Colors,
    strength: f32,
    start: Instant,
    last: Instant,
    travel: f32,
    moved: Instant,
    over_controls: bool,
    fullscreen: bool,
    /// Set when there is no menu entry yet
    menu: Option<Menu>,
    /// Result of adding the entry and when it happened
    added: Option<(&'static str, Instant)>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext) -> Self {
        let mut app = Self::silent(cc);
        app.listen(Source::System);
        app
    }

    /// Without a connection to the sound service, for tests
    pub fn silent(cc: &eframe::CreationContext) -> Self {
        style(&cc.egui_ctx);
        let now = Instant::now();
        Self {
            ctx: cc.egui_ctx.clone(),
            state: Arc::default(),
            listener: None,
            source: Source::System,
            renderer: cc.gl.as_ref().map(|gl| Renderer::new(gl).map(Arc::new)),
            scene: Scene::Horizon,
            theme: 0,
            colors: THEMES[0],
            strength: 1.0,
            start: now,
            last: now,
            travel: 0.0,
            moved: now,
            over_controls: false,
            fullscreen: false,
            menu: Menu::find().filter(Menu::is_missing),
            added: None,
        }
    }

    pub fn state(&self) -> Arc<Mutex<State>> {
        Arc::clone(&self.state)
    }

    pub fn show(&mut self, scene: Scene, theme: usize) {
        self.scene = scene;
        self.theme = theme;
        self.colors = THEMES[theme];
    }

    pub fn hide_controls(&mut self) {
        self.moved = Instant::now() - REST * 2;
    }

    fn listen(&mut self, source: Source) {
        self.source = source;
        self.listener = None;
        *self.state.lock().unwrap() = State::default();
        self.listener = Some(Listener::start(source, self.state()));
    }

    fn set_fullscreen(&mut self, on: bool) {
        self.fullscreen = on;
        self.ctx.send_viewport_cmd(ViewportCommand::Fullscreen(on));
    }

    /// Sound with the chosen strength
    fn current(&self) -> State {
        let mut s = self.state.lock().unwrap().clone();
        let k = self.strength;
        for v in s.bands.iter_mut().chain(&mut s.peaks) {
            *v = (*v * k).min(1.0);
        }
        for v in &mut s.wave {
            *v = (*v * k).clamp(-1.0, 1.0);
        }
        for v in [&mut s.bass, &mut s.treble, &mut s.beat] {
            *v = (*v * k).min(1.0);
        }
        s
    }

    fn keys(&mut self) {
        let pressed = |k| self.ctx.input(|i| i.key_pressed(k));
        let scene = [Key::Num1, Key::Num2, Key::Num3].map(pressed);
        let next = pressed(Key::C);
        let full = pressed(Key::F11) || pressed(Key::F);
        let escape = pressed(Key::Escape);
        if let Some(i) = scene.iter().position(|p| *p) {
            self.scene = SCENES[i];
        }
        if next {
            self.theme = (self.theme + 1) % THEMES.len();
        }
        if full {
            self.set_fullscreen(!self.fullscreen);
        } else if escape && self.fullscreen {
            self.set_fullscreen(false);
        }
    }

    fn picture(&mut self, ui: &mut egui::Ui, state: State) {
        let (rect, response) = ui.allocate_exact_size(ui.available_size(), Sense::click());
        if response.double_clicked() {
            self.set_fullscreen(!self.fullscreen);
        }
        let message = if let Some(Err(e)) = &self.renderer {
            Some((
                format!("{}\n\n{e}", "The graphics card cannot display the scenes"),
                1.0,
            ))
        } else if !state.connected {
            Some(("No connection to the sound service".to_owned(), 1.0))
        } else {
            let k = self
                .ctx
                .animate_bool_with_time(egui::Id::unique("quiet"), state.silent, 0.8);
            (k > 0.0).then(|| ("Play some music!".to_owned(), k))
        };
        if let Some(Ok(r)) = &self.renderer {
            let r = Arc::clone(r);
            let view = View {
                scene: self.scene,
                colors: self.colors,
                state,
                time: self.start.elapsed().as_secs_f32() % 3600.0,
                travel: self.travel,
            };
            let draw = move |info: egui::PaintCallbackInfo, p: &egui_glow::Painter| {
                let v = info.viewport_in_pixels();
                let area = [v.left_px, v.from_bottom_px, v.width_px, v.height_px];
                r.draw(p.gl(), area, &view);
            };
            ui.painter().add(egui::PaintCallback {
                rect,
                callback: Arc::new(egui_glow::CallbackFn::new(draw)),
            });
        }
        if let Some((text, k)) = message {
            let font = egui::FontId::proportional(24.0);
            let white = Color32::WHITE.gamma_multiply(k);
            let text = ui.painter().layout(text, font, white, rect.width() - 80.0);
            let at = rect.center_top() + vec2(0.0, rect.height() * 0.12);
            let place = Align2::CENTER_CENTER.anchor_size(at, text.size());
            let back = Color32::from_black_alpha((150.0 * k) as u8);
            ui.painter()
                .rect_filled(place.expand2(vec2(22.0, 12.0)), 12.0, back);
            ui.painter().galley(place.min, text, white);
        }
    }

    fn controls(&mut self) {
        let shown = self.moved.elapsed() < REST || self.over_controls;
        let id = egui::Id::unique("controls");
        let k = self.ctx.animate_bool_with_time(id, shown, 0.25);
        if k == 0.0 {
            if self.fullscreen {
                self.ctx.set_cursor_icon(egui::CursorIcon::None);
            }
            return;
        }
        let mut popup = false;
        let ctx = self.ctx.clone();
        let area = egui::Area::new(egui::Id::unique("bar"))
            .anchor(Align2::CENTER_BOTTOM, [0.0, -18.0])
            .constrain(true)
            .show(&ctx, |ui| {
                ui.set_opacity(k);
                let frame = egui::Frame::new()
                    .fill(Color32::from_rgba_unmultiplied(14, 8, 24, 225))
                    .corner_radius(14)
                    .inner_margin(12);
                frame.show(ui, |ui| {
                    ui.horizontal(|ui| {
                        for (s, name) in SCENES.iter().zip(["Horizon", "Bars", "Waves"]) {
                            ui.selectable_value(&mut self.scene, *s, name);
                        }
                        ui.separator();
                        let names = ["Synthwave", "Matrix", "Fire", "Ocean", "Candy"];
                        popup |= combo(ui, "colors", "Colors", &names, &mut self.theme);
                        let before = usize::from(self.source == Source::Microphone);
                        let mut source = before;
                        let names = ["Computer sound", "Microphone"];
                        popup |= combo(ui, "source", "Listen to", &names, &mut source);
                        if source != before {
                            self.listen([Source::System, Source::Microphone][source]);
                        }
                        ui.separator();
                        ui.label("Strength");
                        ui.spacing_mut().slider_width = 90.0;
                        let slider = egui::Slider::new(&mut self.strength, 0.3..=1.7);
                        let r = ui.add(slider.show_value(false));
                        r.widget_info(|| egui::WidgetInfo::slider(true, 1.0, "Strength"));
                        if r.on_hover_text("Double-click to reset").double_clicked() {
                            self.strength = 1.0;
                        }
                        ui.separator();
                        if self.menu.is_some()
                            && ui.button("Add to app menu").clicked()
                            && let Some(menu) = self.menu.take()
                        {
                            let text = match menu.add() {
                                Ok(()) => "Added! Icon at next start",
                                Err(_) => "Could not be added",
                            };
                            self.added = Some((text, Instant::now()));
                        }
                        if let Some((text, since)) = self.added {
                            ui.label(text);
                            if since.elapsed() > Duration::from_secs(6) {
                                self.added = None;
                            }
                        }
                        if ui.button("Full screen (F11)").clicked() {
                            self.set_fullscreen(!self.fullscreen);
                        }
                    });
                });
            });
        let mouse = self.ctx.input(|i| i.pointer.hover_pos());
        self.over_controls = popup || mouse.is_some_and(|p| area.response.rect.contains(p));
    }
}

impl eframe::App for App {
    fn logic(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.keys();
        if ctx.input(|i| i.pointer.time_since_last_movement() < 0.1 || i.pointer.any_down()) {
            self.moved = Instant::now();
        }
        let dt = self.last.elapsed().as_secs_f32().min(0.1);
        self.last = Instant::now();
        for (now, goal) in self
            .colors
            .as_flattened_mut()
            .iter_mut()
            .zip(THEMES[self.theme].as_flattened())
        {
            *now += (goal - *now) * (dt * 5.0).min(1.0);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        let state = self.current();
        let dt = ui.input(|i| i.stable_dt).min(0.1);
        // The pattern of the landscape repeats after 512 rows
        self.travel = (self.travel + dt * (1.2 + 3.5 * state.bass + 2.0 * state.beat)) % 512.0;
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(Color32::BLACK))
            .show(ui, |ui| self.picture(ui, state));
        self.controls();
        self.ctx.request_repaint();
    }

    fn on_exit(&mut self, gl: Option<&eframe::glow::Context>) {
        self.listener = None;
        if let (Some(gl), Some(Ok(r))) = (gl, &self.renderer) {
            r.destroy(gl);
        }
    }
}

/// Selection without a visible label, returns whether the list is open
fn combo(
    ui: &mut egui::Ui,
    id: &str,
    label: &str,
    names: &[impl AsRef<str>],
    i: &mut usize,
) -> bool {
    let r = egui::ComboBox::from_id_salt(id)
        .selected_text(names[*i].as_ref())
        .height(420.0)
        .show_ui(ui, |ui| {
            for (n, name) in names.iter().enumerate() {
                ui.selectable_value(i, n, name.as_ref());
            }
        });
    let open = r.inner.is_some();
    r.response
        .widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, label));
    r.response.on_hover_text(label);
    open
}

fn style(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|s| {
        for font in s.text_styles.values_mut() {
            font.size *= 1.12;
        }
        s.spacing.item_spacing = vec2(8.0, 8.0);
        s.spacing.button_padding = vec2(10.0, 5.0);
        s.spacing.interact_size.y = 26.0;
        s.visuals.selection.bg_fill = Color32::from_rgb(190, 20, 120);
        s.visuals.selection.stroke.color = Color32::WHITE;
        s.visuals.slider_trailing_fill = true;
        s.visuals.override_text_color = Some(Color32::from_gray(235));
    });
}

pub fn options() -> eframe::NativeOptions {
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/synthorizon.png"));
    eframe::NativeOptions {
        renderer: eframe::Renderer::Glow,
        viewport: egui::ViewportBuilder::default()
            .with_title(NAME)
            .with_app_id("synthorizon")
            .with_inner_size([1280.0, 720.0])
            .with_min_inner_size([1000.0, 400.0])
            .with_icon(icon.unwrap_or_default()),
        ..Default::default()
    }
}

pub fn run(fullscreen: bool) -> Result<(), String> {
    eframe::run_native(
        NAME,
        options(),
        Box::new(move |cc| {
            let mut app = App::new(cc);
            if fullscreen {
                app.set_fullscreen(true);
            }
            Ok(Box::new(app))
        }),
    )
    .map_err(|e| format!("The window cannot be opened: {e}"))
}
