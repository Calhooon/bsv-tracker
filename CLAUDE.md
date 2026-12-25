# bsv-tracker

A transaction evidence state machine, published on crates.io. For each transaction it keeps one word (`built`, `announced`, `mined`, `conflicted` and six more), the evidence behind it and the next thing to ask. The host brings headers, proofs, hints and time; the crate fetches nothing, reads no clock and stores nothing. Who it is for and what winning looks like: `NORTH-STAR.md`.

## Build and test

```sh
cargo test --locked
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
RUSTDOCFLAGS=-Dwarnings cargo doc --locked --no-deps
cargo build --locked --target wasm32-unknown-unknown --features wasm
```

The pull request's checks decide. Green is the bar to land; red is fixed in the change, never worked around.

## What no check can hold

- **The stack's model leads.** The transitions mirror `lean/Tracker.lean` of bsv-stack-lean. A change to what an input does to a word is ruled there before it is built here. Where the crate is ahead of the model, `docs/SPEC.md` says so.
- **The rows of record are never edited to make a test pass.** `tests/vectors/` holds them. A row that no longer passes is a finding: stop and say so.
- **Code that can change a word is read twice**, each read cold, the second on another model. That is `src/state.rs`, `src/tracker.rs`, `src/evidence.rs`, `src/hints.rs`, `src/compact.rs`, and the guard in `src/doubts.rs`. A wrong word lets go of a coin.
- **A stored row outlives the release that wrote it.** A change to the compact form is a new version that still reads the old ones.
- **What a host must change goes in one place**: the Hosts list at the top of `CHANGELOG.md`.
- **A vulnerability is never described in public before its fix is released**: `SECURITY.md`.

## Two branches

Every change is born on `beta`, by pull request. `main` is the stable line: it takes the cut of a release and a few kinds of urgent fix. `RELEASING.md` has the steps.

## Where things are

`src/state.rs` is the machine, `src/tracker.rs` the index over many states, `src/evidence.rs` proofs and headers, `src/compact.rs` the stored form, `src/doubts.rs` the depth a host may trust, `src/pace.rs` when to offer again. `docs/SPEC.md` pairs each item with the model; `docs/VERIFICATION.md` is what was proven and how.
