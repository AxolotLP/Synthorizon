# Synthorizon

> This branch contains only the code for Windows. It is made from the branch `main` with `packaging/only.py`.

A retro landscape that dances to the music playing on your computer. Runs on Linux, Windows and macOS.

![Flying over neon mountains towards a striped sun](docs/horizon.png)

## Features

- Reacts to everything you hear: browser, music player, games. No setup needed
- Three scenes: horizon, bars and waves
- Five color themes
- Adjusts itself to quiet and loud music
- Can also listen to the microphone
- Full screen, the controls disappear by themselves

| Bars | Waves |
|---|---|
| ![Glowing bars with a reflection](docs/bars.png) | ![Shining sound waves](docs/waves.png) |

The sound is only used for the picture. It is neither stored nor sent anywhere.

## Download

Get the file for your system from [Releases](https://github.com/AxolotLP/Synthorizon/releases/latest):

| System | File |
|---|---|
| Linux (x86_64) | `Synthorizon-x86_64.AppImage` |
| Windows 10 and 11 (x86_64) | `Synthorizon-Windows-x86_64-Setup.exe` |
| macOS 14.4 or newer (Apple Silicon) | `Synthorizon-macOS-arm64.dmg` |

**Linux:** Make the file executable and start it. The button "Add to app menu" creates a menu entry, so the app also
gets its icon in the task bar.

```sh
chmod +x Synthorizon-x86_64.AppImage
./Synthorizon-x86_64.AppImage
```

**Windows:** Run the installer, it does not need administrator rights. The app is not signed with a paid certificate,
so Windows may show a warning. Click "More info" and then "Run anyway".

**macOS:** Open the file and drag Synthorizon into the Applications folder. The app is not signed with a paid Apple account,
so macOS blocks it at first. Try to open it once, then go to System Settings → Privacy & Security and click
"Open Anyway".

It needs a graphics card with OpenGL 3.3 or OpenGL ES 3.0. On Linux it also needs PipeWire or PulseAudio, which nearly
every desktop uses. macOS asks once whether Synthorizon may record the system audio. Without this permission
the landscape does not move to the music.

## Keys

| Key | |
|---|---|
| `1` `2` `3` | horizon, bars, waves |
| `C` | next colors |
| `F` or `F11`, double-click | full screen |
| `Esc` | leave full screen |

## Building

Synthorizon is written in Rust.

```sh
./build.sh
```

The script downloads Rust and Zig into `build/` and installs nothing on your system. It needs `bash`, `curl`,
`python3`, `desktop-file-validate` and a C compiler. For development, `cargo run` and `cargo test` are enough.

The Windows version is built with `build-windows.ps1`, the macOS version with `build-macos.sh`, each on that system.

The branch `main` contains the code for all systems. These branches contain only the code for one of them:
[`build/linux`](https://github.com/AxolotLP/Synthorizon/tree/build/linux), [`build/windows`](https://github.com/AxolotLP/Synthorizon/tree/build/windows) and [`build/macos`](https://github.com/AxolotLP/Synthorizon/tree/build/macos).
They are made from `main` with `packaging/only.py`.

`cargo run --example pictures FOLDER` creates the pictures above.

## License

Everyone may use, modify and share Synthorizon for free, including commercially. **Condition:** anyone who publishes the
app, a modified version or substantial parts of the code must include a clearly visible link to
<https://github.com/AxolotLP/Synthorizon>. This does not apply to pictures and videos you create with the app.
The text in [LICENSE](LICENSE) is binding.

The downloads contain other free software under their own licenses, see [THIRD_PARTY.md](THIRD_PARTY.md).
