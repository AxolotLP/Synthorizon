# Third-party components

The license in `LICENSE` covers only the code of Synthorizon. The AppImage also contains these separate components
under their own licenses:

| Component | License | Source code |
|---|---|---|
| Rust crates (egui, winit, glow, rustfft and others) | mostly MIT or Apache 2.0 | list and license texts in the AppImage under `usr/share/licenses/crates` |
| Fonts of egui (Ubuntu Light and symbols) | Ubuntu Font License 1.0 and others, see the crate `epaint_default_fonts` | <https://github.com/emilk/egui> |

Run `./Synthorizon-x86_64.AppImage --appimage-extract` to unpack the AppImage and read everything in there.
