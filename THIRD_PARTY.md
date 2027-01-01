# Third-party components

The license in `LICENSE` covers only the code of Synthorizon. The downloads also contain these separate components
under their own licenses:

| Component | License | Source code |
|---|---|---|
| Rust crates (egui, winit, glow, rustfft and others) | mostly MIT or Apache 2.0 | list and license texts in the folder `licenses/crates` |
| Fonts of egui (Ubuntu Light and symbols) | Ubuntu Font License 1.0 and others, see the crate `epaint_default_fonts` | <https://github.com/emilk/egui> |

The license texts are in every download:

- Linux: run `./Synthorizon-x86_64.AppImage --appimage-extract` and look into `usr/share/licenses`
- Windows: folder `licenses` next to the installed program
- macOS: `Synthorizon.app/Contents/Resources/licenses`
