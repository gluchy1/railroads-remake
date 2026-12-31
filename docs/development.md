# Build instructions

Requirements: [Rust](https://rustup.rs) 1.95 or newer and a C compiler.

```sh
git clone -b next https://github.com/gluchy1/railroads-remake.git
cd railroads-remake
cargo run --release -p smr-game
```

This builds Extended from the `next` branch. Classic is on `main`.

Tests:

```sh
cargo test --workspace --lib --bins
```

Add `-- --include-ignored` to also run the tests that need the original game with patch 1.1.

The game finds the original by itself. To use another folder, name it in `SMR_GAME_DIR`.

Before you open a pull request, read [CONTRIBUTING.md](../CONTRIBUTING.md).

## Metal on macOS

Extended can run the same terrain, models, effects and interface through ANGLE's Metal backend.
The game issues OpenGL ES 3 calls and ANGLE translates them and the shaders to Metal at runtime. Apple OpenGL
remains the default.

Use matching `libEGL.dylib` and `libGLESv2.dylib` from a trusted Metal-enabled ANGLE build for the architecture
of the running game. The libraries are loaded as executable code. They are not included in the macOS package.
Set the absolute directory for one launch.

```sh
SMR_ANGLE_DIR=/absolute/path/to/angle cargo run --release -p smr-game
```

The startup log should identify `ANGLE Metal Renderer` and the GPU. An explicit Metal request fails at startup
if the libraries or required device capabilities are missing. Unset `SMR_ANGLE_DIR` to return to Apple OpenGL.
A saved multisample count above the GPU's limit is reduced for the session.

For a smoke test with installed game data, run

```sh
SMR_ANGLE_DIR=/absolute/path/to/angle cargo run --release -p smr-game -- --screenshot /tmp/metal.png
cargo test --manifest-path vendor/miniquad/Cargo.toml --lib
```

Check the scene, reflections and interface at Retina scale. Check the log for shader and framebuffer errors.
The vendored miniquad tests run separately from workspace tests.

## Headless runs

Pass `--headless` to run automated checks without opening a window, taking focus, opening sound, or
showing message boxes. Every frame counts a fixed 1/60 s and draws at full speed into an offscreen
target of the exact `--size` in pixels. Settings, saves and reports stay in a fresh temporary folder
unless `--user-dir DIR` is given (reading a save named with `--load` still works).

`--headless` requires an option that ends the run, such as `--shots`, `--frames`, `--screenshot`, or
`--script`. Take several frames of a scripted run in one launch:

```sh
cargo run --release -p smr-game -- --headless --demo --size 1280x720 --shots 60,240,900 /tmp/shots
```

This writes `/tmp/shots/f000060.png`, `/tmp/shots/f000240.png` and `/tmp/shots/f000900.png` and exits
with code 0. Run a saved game for a fixed number of frames in its own folder:

```sh
cargo run --release -p smr-game -- --headless --load /path/to/save.json --user-dir /tmp/run --frames 180
```
