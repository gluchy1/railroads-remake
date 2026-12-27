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

Fixes go to `main`, new features to `next`. Pull requests must not contain files of the original game.
