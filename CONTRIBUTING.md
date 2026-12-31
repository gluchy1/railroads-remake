# Contributing

Bug reports, ideas and code are all welcome.

## Bugs and ideas

Open a [new issue](https://github.com/gluchy1/railroads-remake/issues/new/choose) for a bug. The form says what to attach.
For questions and ideas, use [Discussions](https://github.com/gluchy1/railroads-remake/discussions).

## Pull requests

- For a bug fix, start from `main` (Classic) and open the pull request to `main`. I bring it over to `next` (Extended).
- For a new feature, or a bug that only Extended has, start from `next` and open it to `next`.
- Ask in Discussions before you start on something big, so you don't build something I can't merge.
- One pull request, one change. Two small ones get merged faster than one big one.
- If a feature changes how the game looks or plays, make it an option that is off by default.
- Don't add models, textures, sounds or maps, neither from the original game nor from a mod.
- The title says what changes: `Show the engine that set a speed record on its page`.

Before you open it:

```sh
cargo fmt
cargo clippy --workspace --lib --bins
cargo test --workspace --lib --bins
```

CI runs these on Windows, macOS and Linux, and also checks the spelling.

[AGENTS.md](AGENTS.md) shows where things are in the code. The [build instructions](docs/development.md) have the rest.
