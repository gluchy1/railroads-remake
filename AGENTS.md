# AGENTS.md

A remake of Sid Meier's Railroads! (2006) in Rust. It reads the files of the player's own copy of the game.
Classic is on `main`, Extended on `next`.

## Rules

- Read [CONTRIBUTING.md](CONTRIBUTING.md) before you commit or open a pull request. It says which branch to use.
- Classic plays like the original, without its bugs. Don't change a rule there because another one seems better.
- Never add files of the original game, and never write to its folder.
- Older saves and options must keep loading. Give every new saved field a default (`#[serde(default)]`).
- To see a change in the game, run it with [`--headless`](docs/development.md#headless-runs). It opens no window and leaves
  the player's saves alone.
- In the pull request, say what you saw in the game and what only the tests checked.

## Where to look

The game is in `crates/smr-game/src`. Most files start with a comment that says what they do. Read it before you change one.

| What | Files |
|---|---|
| State of a game, one step of it, saving | `game.rs` |
| Trains, track, stations | `train.rs`, `network.rs`, `depots.rs` |
| Railroads and their accounts | `players.rs` |
| Money, industries, shares, events, goals | `economy.rs`, `industries.rs`, `stocks.rs`, `events.rs`, `goals.rs` |
| AI players | `ai.rs` |
| Window, input, the main loop | `main.rs` |
| Screens | `menu.rs`, `options.rs`, `routeui.rs`, `reports.rs`, `slide.rs`, drawn with `ui.rs` |
| Names on the map, tooltips, translations | `labels.rs`, `tips.rs`, `lang.rs` |
| Drawing | `scene3d.rs`, `render_model.rs`, `meshes.rs`, `light.rs`, `passes.rs`; night lights: `panes.rs`, `panes_table.rs`, `lamps.rs` |
| Sound | `sound.rs`, `trainsound.rs` |
| Finding and reading the original's files | `locate.rs`, `files.rs`, `assets.rs`, and the other crates |

Only in Extended (`next`):

| What | Files |
|---|---|
| Rules a player can change | `rules.rs`, `rulesui.rs`, `nowui.rs` |
| How trains choose their way | `ways.rs`, `traffic.rs` |
| What a line is worth to an AI player | `worth.rs` |
| New cars: which engine pulls them, how they are made | `steel.rs`, `freight.rs`, `bake.rs` |
| Bridges drawn wider in sharp curves for long cars | `wide_bridge.rs` |
| Mods and custom maps | `files.rs`, `installers.rs`, `maps.rs`, `mapengines.rs`, [modding guide](docs/modding.md) |

`cargo run --release --bin smr-check` plays every scenario without a window and reports what breaks. It needs the original game.
`vendor/` has two libraries with our changes. `Cargo.toml` says why.
