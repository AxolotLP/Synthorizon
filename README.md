# Synthorizon

A retro landscape that dances to the music playing on your computer. Runs on Linux (x86_64) as a single AppImage file.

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

Get the AppImage from [Releases](https://github.com/AxolotLP/Synthorizon/releases/latest), make it executable and start it:

```sh
chmod +x Synthorizon-x86_64.AppImage
./Synthorizon-x86_64.AppImage
```

The button "Add to app menu" creates a menu entry, so the app also gets its icon in the task bar.

It needs PipeWire or PulseAudio, which nearly every Linux desktop uses, and a graphics card with OpenGL 3.3
or OpenGL ES 3.0.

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
`cargo run --example pictures FOLDER` creates the pictures above.

## License

Everyone may use, modify and share Synthorizon for free, including commercially. **Condition:** anyone who publishes the
app, a modified version or substantial parts of the code must include a clearly visible link to
<https://github.com/AxolotLP/Synthorizon>. This does not apply to pictures and videos you create with the app.
The text in [LICENSE](LICENSE) is binding.

The AppImage contains other free software under their own licenses, see [THIRD_PARTY.md](THIRD_PARTY.md).
