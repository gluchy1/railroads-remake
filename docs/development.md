# Build instructions

Requirements: [Rust](https://rustup.rs) 1.95 or newer and a C compiler.

```sh
git clone https://github.com/gluchy1/railroads-remake.git
cd railroads-remake
cargo run --release -p smr-game
```

This builds Classic from the `main` branch. Extended is on `next`.

Tests:

```sh
cargo test --workspace --lib --bins
```

Add `-- --include-ignored` to also run the tests that need the original game with patch 1.1.

The game finds the original by itself. To use another folder, name it in `SMR_GAME_DIR`.

Before you open a pull request, read [CONTRIBUTING.md](../CONTRIBUTING.md).

## Headless runs

Pass `--headless` to run automated checks without opening a window, taking focus, opening sound, or
showing message boxes. Every frame counts a fixed 1/60 s and draws at full speed into an offscreen
target of the exact `--size` in pixels. Settings, saves and reports stay in a fresh temporary folder
unless `--user-dir DIR` is given (reading a save named with `--load` still works).

`--headless` requires an option that ends the run, such as `--shots`, `--frames`, or `--screenshot`.
Take several frames of a scripted run in one launch:

```sh
cargo run --release -p smr-game -- --headless --demo --size 1280x720 --shots 60,240,900 /tmp/shots
```

This writes `/tmp/shots/f000060.png`, `/tmp/shots/f000240.png` and `/tmp/shots/f000900.png` and exits
with code 0. Run a saved game for a fixed number of frames in its own folder:

```sh
cargo run --release -p smr-game -- --headless --load /path/to/save.json --user-dir /tmp/run --frames 180
```
