# COOKOFF: The Skibidi Chef Saga

A little top-down 2D cooking quest game I built with my daughter during a kids codeoff event. You play as Chef Rizz, the last hope of Flavortown, on a mission to defeat Emperor Brainrot and restore flavor to all food by cooking the Legendary Gyatt Stew.

## How to Play

```
cargo run
```

Walk around, talk to NPCs, pick up ingredients, cook dishes at stove stations, and complete quests to save Flavortown.

| Key | Action |
|-----|--------|
| WASD / Arrows | Move |
| E | Talk / Pick up / Confirm |
| I | Inventory |
| Q | Quest log |
| C | Cook (near a stove) |
| Enter / Space | Advance dialogue |
| ESC | Menu |

## Building

Requires Rust.

```
cargo build            # debug build
cargo build --release  # optimized build
cargo test             # run tests
cargo clippy           # lint
```
