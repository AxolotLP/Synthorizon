//! Operates the real interface without a window.
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use synthorizon::gui::App;

#[test]
fn controls() {
    let mut h = Harness::builder()
        .with_size([1280.0, 720.0])
        .with_max_steps(2)
        .build_eframe(|cc| App::silent(cc));
    for i in 0..30 {
        h.hover_at(eframe::egui::pos2(600.0 + (i % 2) as f32, 300.0));
        h.step();
    }
    for name in [
        "Horizon",
        "Bars",
        "Waves",
        "Full screen (F11)",
        "Listen to",
        "Strength",
    ] {
        assert!(h.query_all_by_label(name).next().is_some(), "{name}");
        for n in h.query_all_by_label(name) {
            let r = n.rect();
            let fits = r.left() >= 0.0 && r.right() <= 1280.0 && r.bottom() <= 720.0;
            assert!(fits, "{name} {r:?}");
        }
    }
    if let Some(dir) = std::env::var_os("SHOTS") {
        let path = std::path::Path::new(&dir).join("bar.png");
        h.render().unwrap().save(path).unwrap();
    }
}
