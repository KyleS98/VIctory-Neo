# Contributing

Thanks for helping. A few rules keep review quick and main safe.

## What a pull request needs

- **Bundled by area.** Send a few pull requests, each covering one area (for example descriptors, the submit path, or texture formats), not one pull request per small change.
- **Shown, not only described.** Each pull request comes with either a measurement or a test that fails without the change:
  - a measurement: before and after, on a named scene, with the command line and the hardware;
  - a test: one that fails on main and passes with the change.

  Single small optimizations usually can't be seen in game: the frame rate on the test PC moves by about 1 frame a second between runs on its own.
- **Green CI before review.** CI runs these on every pull request; run them before you send it:

  ```powershell
  cargo clippy --workspace --all-targets --locked -- -D warnings
  cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
  cargo test --workspace --locked
  ```

  A maintainer may need to approve the first CI run of a new contributor.

## Things to say in the pull request

- **Log wording.** Some lines are read by scripts and launchers: the per-second frame-rate line, `frame times:`, the long-frame lines, and the `memory` line with "left to commit". Don't change their wording or meaning without saying so.
- **The shader cache.** Changes to the translator's sources (`crates/victory-shader/src`, and what `crates/victory-gpu/build.rs` hashes) change the translator fingerprint, which empties every player's shader cache once. Say so; such changes are merged together, with an update that needs a new preload anyway.
- **Code from another project.** Name where it comes from and its licence.

## What not to include

No binaries, game files, saves, keys or screenshots of the game.

## Reporting a problem

See [Reporting a problem](README.md#reporting-a-problem) in the README.
