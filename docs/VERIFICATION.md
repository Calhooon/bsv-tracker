# A6 #30 verification record

[SRC] Initial specification: bsv-stack-lean@24f22f808b1fb44ce9bf128ec89ac5c8839d9d60, `docs/charters/tracker.md`, `maps/tracker.json`, `lean/Tracker.lean`, `docs/APP-CONTRACT.md` and the seven named scenarios. Final machine pin: `f95520fcd85e066ec341faffa9dd8f1f8f35a37e`, including the landed #31 successful-recheck correction recorded at the end. SDK and ARC vocabulary: bsv-rs@7bc623c, `tests/vectors/arc_tx_status_verdicts.json`; the actual dependency is crates.io `bsv-rs` at the caret requirement `0.4.1` (the tracked `Cargo.lock` holds 0.4.1; the 0.3 line left at bsv-tracker 0.2.0) with only `transaction`, and `wasm` under this crate's `wasm` feature.

[X] New repository, `main`, no base commit, no remote. This is the lane's explicit exception to the shared worktree rule. No host integration or deployment is authorized by this lane.

## Witness before the transitions

[X] The seven tests compile and fail because the transition function is missing. All encounter `Unknown` instead of `Built` or `Mined`; the complete output below records every failure. Fixtures use synthetic two-leaf SDK paths and in-memory active header snapshots, no node or production data.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target CARGO_BUILD_JOBS=4 cargo test --test scenarios
    Updating crates.io index
     Locking 114 packages to latest compatible versions
      Adding generic-array v0.14.7 (available: v0.14.9)
   Compiling libc v0.2.190
   Compiling cfg-if v1.0.5
   Compiling zeroize v1.9.1
   Compiling version_check v0.9.5
   Compiling typenum v1.20.1
   Compiling subtle v2.6.1
   Compiling generic-array v0.14.7
   Compiling const-oid v0.9.6
   Compiling proc-macro2 v1.0.107
   Compiling unicode-ident v1.0.26
   Compiling quote v1.0.47
   Compiling getrandom v0.2.17
   Compiling rand_core v0.6.4
   Compiling block-buffer v0.10.4
   Compiling base64ct v1.8.3
   Compiling cpufeatures v0.2.17
   Compiling crypto-common v0.1.7
   Compiling zerocopy v0.8.62
   Compiling digest v0.10.7
   Compiling pem-rfc7468 v0.7.0
   Compiling syn v3.0.6
   Compiling der v0.7.10
   Compiling ff v0.13.1
   Compiling block-padding v0.3.3
   Compiling base16ct v0.2.0
   Compiling autocfg v1.5.1
   Compiling num-traits v0.2.19
   Compiling spki v0.7.3
   Compiling pkcs8 v0.10.2
   Compiling sec1 v0.7.3
   Compiling inout v0.1.4
   Compiling group v0.13.0
   Compiling hmac v0.12.1
   Compiling crypto-bigint v0.5.5
   Compiling getrandom v0.3.4
   Compiling cipher v0.4.4
   Compiling elliptic-curve v0.13.8
   Compiling serde_core v1.0.229
   Compiling memchr v2.8.3
   Compiling futures-core v0.3.34
   Compiling futures-sink v0.3.34
   Compiling futures-channel v0.3.34
   Compiling futures-macro v0.3.34
   Compiling ppv-lite86 v0.2.21
   Compiling rfc6979 v0.4.0
   Compiling signature v2.2.0
   Compiling universal-hash v0.5.1
   Compiling pin-project-lite v0.2.17
   Compiling futures-task v0.3.34
   Compiling slab v0.4.12
   Compiling zmij v1.0.23
   Compiling opaque-debug v0.3.1
   Compiling futures-io v0.3.34
   Compiling ecdsa v0.16.9
   Compiling polyval v0.6.2
   Compiling futures-util v0.3.34
   Compiling rand_core v0.9.5
   Compiling syn v2.0.119
   Compiling sha2 v0.10.9
   Compiling serde v1.0.229
   Compiling serde_json v1.0.151
   Compiling thiserror v1.0.69
   Compiling ghash v0.5.1
   Compiling num-integer v0.1.47
   Compiling thiserror-impl v1.0.69
   Compiling rand_chacha v0.3.1
   Compiling serde_derive v1.0.229
   Compiling futures-executor v0.3.34
   Compiling primeorder v0.13.6
   Compiling ctr v0.9.2
   Compiling aes v0.8.4
   Compiling aead v0.5.2
   Compiling itoa v1.0.18
   Compiling once_cell v1.21.4
   Compiling k256 v0.13.4
   Compiling aes-gcm v0.10.3
   Compiling p256 v0.13.2
   Compiling futures v0.3.34
   Compiling rand v0.8.8
   Compiling num-bigint v0.4.8
   Compiling async-trait v0.1.92
   Compiling cbc v0.1.2
   Compiling pbkdf2 v0.12.2
   Compiling ripemd v0.1.3
   Compiling sha1 v0.10.7
   Compiling bs58 v0.5.1
   Compiling urlencoding v2.1.3
   Compiling base64 v0.22.1
   Compiling lazy_static v1.5.1
   Compiling hex v0.4.3
   Compiling rand_xorshift v0.4.0
   Compiling rand v0.9.5
   Compiling rand_chacha v0.9.0
   Compiling bsv-rs v0.3.35
   Compiling regex-syntax v0.8.11
   Compiling bitflags v2.13.2
   Compiling unarray v0.1.4
   Compiling proptest v1.11.0
   Compiling bsv-tracker v0.1.0 (/Users/johncalhoun/bsv/bsv-tracker)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 11.15s
     Running tests/scenarios.rs (/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target/debug/deps/scenarios-a029baa32b53a4d2)

running 7 tests
test contract_3_tracker_word_only_chain_word ... FAILED
test contract_2_pending_wallet_call_tracker_projection ... FAILED
test reorg_announced_nobody_hears_go_server_ts_client_shape ... FAILED
test mined_orphaned_remined_broadcaster_latch ... FAILED
test contract_1_versioned_envelope_fails_loud ... FAILED
test production_proofs_orphaned_healed_without_a_hand ... FAILED
test contract_4_served_proof_tracker_projection ... FAILED

failures:

---- contract_3_tracker_word_only_chain_word stdout ----

thread 'contract_3_tracker_word_only_chain_word' (42999417) panicked at tests/scenarios.rs:98:55:
assertion `left == right` failed
  left: Unknown
 right: Built
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- contract_2_pending_wallet_call_tracker_projection stdout ----

thread 'contract_2_pending_wallet_call_tracker_projection' (42999416) panicked at tests/scenarios.rs:86:56:
assertion `left == right` failed
  left: Unknown
 right: Built

---- reorg_announced_nobody_hears_go_server_ts_client_shape stdout ----

thread 'reorg_announced_nobody_hears_go_server_ts_client_shape' (42999421) panicked at tests/common/mod.rs:43:49:
assertion `left == right` failed
  left: Unknown
 right: Built

---- mined_orphaned_remined_broadcaster_latch stdout ----

thread 'mined_orphaned_remined_broadcaster_latch' (42999419) panicked at tests/common/mod.rs:43:49:
assertion `left == right` failed
  left: Unknown
 right: Built

---- contract_1_versioned_envelope_fails_loud stdout ----

thread 'contract_1_versioned_envelope_fails_loud' (42999415) panicked at tests/common/mod.rs:36:5:
assertion `left == right` failed: word: Unknown
  left: None
 right: Some(100)

---- production_proofs_orphaned_healed_without_a_hand stdout ----

thread 'production_proofs_orphaned_healed_without_a_hand' (42999420) panicked at tests/common/mod.rs:36:5:
assertion `left == right` failed: word: Unknown
  left: None
 right: Some(100)

---- contract_4_served_proof_tracker_projection stdout ----

thread 'contract_4_served_proof_tracker_projection' (42999418) panicked at tests/common/mod.rs:36:5:
assertion `left == right` failed: word: Unknown
  left: None
 right: Some(100)


failures:
    contract_1_versioned_envelope_fails_loud
    contract_2_pending_wallet_call_tracker_projection
    contract_3_tracker_word_only_chain_word
    contract_4_served_proof_tracker_projection
    mined_orphaned_remined_broadcaster_latch
    production_proofs_orphaned_healed_without_a_hand
    reorg_announced_nobody_hears_go_server_ts_client_shape

test result: FAILED. 0 passed; 7 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--test scenarios`

exit: 101
```

[X] Witness formatting: `CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target CARGO_BUILD_JOBS=4 cargo fmt --all`, exit 0, empty output.

[D] At the initial specification pin, successful `Tracker.recheck` preserved `reask` (`lean/Tracker.lean:318-328`), while the charter and scenario table described clearing it. The implementation followed that definition at the time. [SRC] The landed #31 machine resolves this at the final pin, and the final crate follows it; see the final run section.

## Completion, 2026-10-09

[X] Witness commit: `f75c0d3084c8a2ce3f2411239ce60f3148a87830 test: record seven tracker witnesses before the transition machine`. Implementation commit: `4cc6999b249449033622b4496e84b95d042a2c89 feat: derive tracker words from checked proofs and target reasks`. New repository has no parent/base before the witness commit. Work is on the lane-authorized `main`, with no remote. The boundary correction and final runs are recorded below and in the subsequent local commit.

[X] The seven witness tests are now green. The complete final suite is 28 passed, 0 failed, 0 ignored: four property tests, seven scenario tests, nine branch/scheduler/boundary tests, two vocabulary tests and six documentation tests. Of the documentation tests, three reject unchecked construction/deserialization and three compile the host sketches. The ARC fixture has 20 cases and is byte-identical to its pin. Each named property runs 256 deterministic cases. Expected fixture roots and property observations call the SDK directly rather than echoing the tracker's root wrapper.

[X] Required gates: native suite, clippy with warnings denied, fmt check, wasm32 feature build and documentation with RUSTDOCFLAGS=-Dwarnings all exit 0. Environment:

```text
rustc 1.95.0 (59807616e 2026-04-14)
cargo 1.95.0 (f2d3ce0bd 2026-03-21)
```

[X] Dependency feature inspection:

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target CARGO_BUILD_JOBS=4 cargo tree -e features -i bsv-rs
bsv-rs v0.3.35
├── bsv-rs feature "primitives"
│   └── bsv-rs feature "script"
│       └── bsv-rs feature "transaction"
│           └── bsv-tracker v0.1.0 (/Users/johncalhoun/bsv/bsv-tracker)
│               └── bsv-tracker feature "default" (command-line)
├── bsv-rs feature "script" (*)
└── bsv-rs feature "transaction" (*)
```

[X] A local audit compared the README paragraph with charter section 0 at the stack pin, compared the ARC vector's bytes with bsv-rs@7bc623c, checked Cargo.lock's registry source/version, inspected the normal dependency tree for reqwest/tokio, checked the authored files for an em dash, and ran git diff --check. All passed. The earlier wording search returned no matches (exit 1). No CI, server, node, wallet, deployment, network transport or private-program material was used. The sole external issue read was `gh api repos/Calgooon/bsv-stack-lean/issues/30`; it succeeded and left the issue open.

[D] Unverified: host integrations, real feed delivery and no-feed polling, #32's final wire schema, cache invalidation/TTL/ETags/count attestations, wallet approval deadlines/cancellation, header freshness/validity/active-chain selection, trusted-node production policy, browser execution and JavaScript bindings, and formal Rust-to-Lean refinement. Local tracker projections do not upgrade the corpus's host-replay labels. `Headers` uses the charter's header projection; the SDK does not export a full transaction-module header type.

[D] Next: the captain reconciles #32's fields (including tip time/full headers/tipAge tip); then the app layer, overlay and wallet integration lanes run the three adapters. Proposed signatures: `fn app_badge(state: &State) -> BadgeWithVerifyPath`; `fn overlay_settlement(state: &State) -> SettlementDecision`; `fn wallet_spend_guard<H: Headers>(state: &mut State, params: &Params, headers: &H) -> Result<bool, CheckError>`. Owner ruling: approve the crate name `bsv-tracker` and proposed home `Calhooon/bsv-tracker`. The production independent-evidence policy and the new #31 spendability predicate remain host-lane questions.

[D] Semver 0.1.0 is a new unpublished API. Adoption requires the four host traits and explicit input routing. Stored paths are rechecked on named reads/events, bounded by the host's tracked transactions; the crate deserializes no trusted state. Rollback is reverting host adoption, outside this lane. No existing deployment or stored-state migration is changed.

## Validation commands and tails

### Witness formatting

[X] Command and tail, exit 0.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target CARGO_BUILD_JOBS=4 cargo fmt --all
(empty output)
```

### Seven witness tests after transitions

[X] Command and tail, exit 0.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target CARGO_BUILD_JOBS=4 cargo test --test scenarios
   Compiling bsv-tracker v0.1.0 (/Users/johncalhoun/bsv/bsv-tracker)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.74s
     Running tests/scenarios.rs (/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target/debug/deps/scenarios-a029baa32b53a4d2)

running 7 tests
test contract_2_pending_wallet_call_tracker_projection ... ok
test contract_3_tracker_word_only_chain_word ... ok
test contract_1_versioned_envelope_fails_loud ... ok
test contract_4_served_proof_tracker_projection ... ok
test reorg_announced_nobody_hears_go_server_ts_client_shape ... ok
test mined_orphaned_remined_broadcaster_latch ... ok
test production_proofs_orphaned_healed_without_a_hand ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

### Property/branch compile error, repaired by renaming the local reorg result

[X] Command and tail, exit 101.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target CARGO_BUILD_JOBS=4 cargo test --test properties --test transitions
   ::: tests/common/mod.rs:67:1
    |
 67 | pub fn reorg(height: u32) -> ChainEvent {
    | --------------------------------------- this function of the same name is available here, but it's shadowed by the local binding

error[E0618]: expected function, found `Vec<ChainUpdate>`
   --> tests/transitions.rs:105:38
    |
100 |     let reorg = tracker.on_chain(&h, reorg(3)); assert_eq!(reorg.len(), 2); assert_eq!(h.lookups.get(), 2);
    |         ----- `reorg` has type `Vec<ChainUpdate>`
...
105 |     assert!(tracker.on_chain(&inner, reorg(3)).is_empty());
    |                                      ^^^^^---
    |                                      |
    |                                      call expression requires function
    |
   ::: tests/common/mod.rs:67:1
    |
 67 | pub fn reorg(height: u32) -> ChainEvent {
    | --------------------------------------- this function of the same name is available here, but it's shadowed by the local binding

For more information about this error, try `rustc --explain E0618`.
error: could not compile `bsv-tracker` (test "transitions") due to 2 previous errors
warning: build failed, waiting for other jobs to finish...
```

### Four properties and seven transition witnesses

[X] Command and tail, exit 0.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target CARGO_BUILD_JOBS=4 cargo test --test properties --test transitions
   Compiling bsv-tracker v0.1.0 (/Users/johncalhoun/bsv/bsv-tracker)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.54s
     Running tests/properties.rs (/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target/debug/deps/properties-de7cb4f8a30b8928)

running 4 tests
test reorg_reasks_at_or_above ... ok
test hint_changes_no_chain_word ... ok
test mined_implies_checked_proof ... ok
test same_evidence_same_word ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.14s

     Running tests/transitions.rs (/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target/debug/deps/transitions-e7130c28c0d21cbd)

running 7 tests
test malformed_sdk_paths_are_rejected_before_root_reduction ... ok
test age_abandon_and_agreeing_hints_follow_the_lean_table ... ok
test envelopes_round_trip_and_reject_every_unknown_shape ... ok
test fork_tip_recheck_and_invalidation_retain_the_evidence_record ... ok
test proof_checks_fail_closed_and_bind_the_tracked_txid ... ok
test node_and_competitor_evidence_outrank_hints_but_reask_a_mined_word ... ok
test collection_routes_only_affected_heights_headers_and_suspects ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

### ARC vector and Arcade vocabulary

[X] Command and tail, exit 0.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target CARGO_BUILD_JOBS=4 cargo test --test verdicts
   Compiling bsv-tracker v0.1.0 (/Users/johncalhoun/bsv/bsv-tracker)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.26s
     Running tests/verdicts.rs (/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target/debug/deps/verdicts-1dd76d88a07b161d)

running 2 tests
test arcade_twelve_words_and_reorg_markers_remain_hints ... ok
test arc_p0_2_twenty_bodies_are_only_hints ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

### Formatting before full suite

[X] Command and tail, exit 0.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target CARGO_BUILD_JOBS=4 cargo fmt --all
(empty output)
```

### Full suite before lint repair

[X] Command and tail, exit 0.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target CARGO_BUILD_JOBS=4 cargo test
test collection_routes_only_affected_heights_headers_and_suspects ... ok
test node_and_competitor_evidence_outrank_hints_but_reask_a_mined_word ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/verdicts.rs (/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target/debug/deps/verdicts-1dd76d88a07b161d)

running 2 tests
test arcade_twelve_words_and_reorg_markers_remain_hints ... ok
test arc_p0_2_twenty_bodies_are_only_hints ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests bsv_tracker

running 6 tests
test src/evidence.rs - evidence::CheckedProof (line 101) - compile fail ... ok
test src/state.rs - state::Mined (line 8) - compile fail ... ok
test src/evidence.rs - evidence::CheckedProof (line 110) - compile fail ... ok
test src/lib.rs - (line 61) ... ok
test src/lib.rs - (line 30) ... ok
test src/lib.rs - (line 46) ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.03s
```

### Clippy collapsible-match finding, repaired by combining the age guard

[X] Command and tail, exit 101.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target CARGO_BUILD_JOBS=4 cargo clippy --all-targets -- -D warnings
    Checking regex-syntax v0.8.11
    Checking bitflags v2.13.2
    Checking unarray v0.1.4
    Checking bsv-rs v0.3.35
    Checking proptest v1.11.0
    Checking bsv-tracker v0.1.0 (/Users/johncalhoun/bsv/bsv-tracker)
error: this `if` can be collapsed into the outer `match`
   --> src/state.rs:199:17
    |
199 | /                 if self
200 | |                     .last_hint_at
201 | |                     .and_then(|t| t.checked_add(params.age_threshold))
202 | |                     .is_some_and(|deadline| deadline <= now)
203 | |                 {
204 | |                     self.reask = Some(Reask::Age);
205 | |                 }
    | |_________________^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.95.0/index.html#collapsible_match
    = note: `-D clippy::collapsible-match` implied by `-D warnings`
    = help: to override `-D warnings` add `#[allow(clippy::collapsible_match)]`

error: could not compile `bsv-tracker` (lib) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
```

### Formatting after lint repair

[X] Command and tail, exit 0.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target CARGO_BUILD_JOBS=4 cargo fmt --all
(empty output)
```

### Clippy after lint repair

[X] Command and tail, exit 0.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target CARGO_BUILD_JOBS=4 cargo clippy --all-targets -- -D warnings
    Checking bsv-tracker v0.1.0 (/Users/johncalhoun/bsv/bsv-tracker)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.71s
```

### Formatting check before wasm

[X] Command and tail, exit 0.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target CARGO_BUILD_JOBS=4 cargo fmt --all -- --check
(empty output)
```

### Wasm build before README labels were escaped

[X] Command and tail, exit 0.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target CARGO_BUILD_JOBS=4 cargo build --target wasm32-unknown-unknown --features wasm
   Compiling signature v2.2.0
   Compiling rfc6979 v0.4.0
   Compiling universal-hash v0.5.1
   Compiling sha2 v0.10.9
   Compiling polyval v0.6.2
   Compiling aes v0.8.4
   Compiling ghash v0.5.1
   Compiling ctr v0.9.2
   Compiling aead v0.5.2
   Compiling rand_chacha v0.3.1
   Compiling cbc v0.1.2
   Compiling aes-gcm v0.10.3
   Compiling rand v0.8.8
   Compiling pbkdf2 v0.12.2
   Compiling ripemd v0.1.3
   Compiling elliptic-curve v0.13.8
   Compiling ecdsa v0.16.9
   Compiling primeorder v0.13.6
   Compiling sha1 v0.10.7
   Compiling k256 v0.13.4
   Compiling p256 v0.13.2
   Compiling bsv-rs v0.3.35
   Compiling bsv-tracker v0.1.0 (/Users/johncalhoun/bsv/bsv-tracker)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 19.45s
```

### Rustdoc house-label link errors, repaired by escaping the labels

[X] Command and tail, exit 101.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target CARGO_BUILD_JOBS=4 RUSTDOCFLAGS=-Dwarnings cargo doc --no-deps
  --> src/../README.md:84:2
   |
84 | [SRC] A successful `Tracker.recheck` preserves its existing `reask` at `lean/Tracker.lean:328`, including `Spend`; the scenario tabl...
   |  ^^^ no item named `SRC` in scope
   |
   = help: to escape `[` and `]` characters, add '\' before them like `\[` or `\]`

error: unresolved link to `D`
  --> src/../README.md:84:389
   |
84 | ...reconcile that table sentence before integration [D]. Heights use the SDK's `u32` and times use `u64`, a finite projection of Lea...
   |                                                      ^ no item named `D` in scope
   |
   = help: to escape `[` and `]` characters, add '\' before them like `\[` or `\]`

error: unresolved link to `D`
  --> src/../README.md:98:321
   |
98 | ...at host's previous adapter, a host-lane rollback [D]. No CI is configured.
   |                                                      ^ no item named `D` in scope
   |
   = help: to escape `[` and `]` characters, add '\' before them like `\[` or `\]`

error: could not document `bsv-tracker`
```

### Full suite after lint repair

[X] Command and tail, exit 0.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target CARGO_BUILD_JOBS=4 cargo test
test node_and_competitor_evidence_outrank_hints_but_reask_a_mined_word ... ok
test collection_routes_only_affected_heights_headers_and_suspects ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/verdicts.rs (/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target/debug/deps/verdicts-1dd76d88a07b161d)

running 2 tests
test arcade_twelve_words_and_reorg_markers_remain_hints ... ok
test arc_p0_2_twenty_bodies_are_only_hints ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests bsv_tracker

running 6 tests
test src/state.rs - state::Mined (line 8) - compile fail ... ok
test src/evidence.rs - evidence::CheckedProof (line 101) - compile fail ... ok
test src/evidence.rs - evidence::CheckedProof (line 110) - compile fail ... ok
test src/lib.rs - (line 46) ... ok
test src/lib.rs - (line 61) ... ok
test src/lib.rs - (line 30) ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.75s
```

### Rustdoc after label repair

[X] Command and tail, exit 0.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target CARGO_BUILD_JOBS=4 RUSTDOCFLAGS=-Dwarnings cargo doc --no-deps
 Documenting bsv-tracker v0.1.0 (/Users/johncalhoun/bsv/bsv-tracker)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.71s
   Generated /Users/johncalhoun/bsv/targets/a6/bsv-tracker-target/doc/bsv_tracker/index.html
```

### Formatting of independent SDK-root fixtures

[X] Command and tail, exit 0.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target CARGO_BUILD_JOBS=4 cargo fmt --all
(empty output)
```

### Final full native suite

[X] Command and tail, exit 0.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target CARGO_BUILD_JOBS=4 cargo test
   Compiling bsv-tracker v0.1.0 (/Users/johncalhoun/bsv/bsv-tracker)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.18s
     Running unittests src/lib.rs (/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target/debug/deps/bsv_tracker-25e0a87c7ed6b7bd)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/properties.rs (/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target/debug/deps/properties-de7cb4f8a30b8928)

running 4 tests
test reorg_reasks_at_or_above ... ok
test hint_changes_no_chain_word ... ok
test same_evidence_same_word ... ok
test mined_implies_checked_proof ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.93s

     Running tests/scenarios.rs (/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target/debug/deps/scenarios-a029baa32b53a4d2)

running 7 tests
test contract_1_versioned_envelope_fails_loud ... ok
test contract_2_pending_wallet_call_tracker_projection ... ok
test contract_3_tracker_word_only_chain_word ... ok
test contract_4_served_proof_tracker_projection ... ok
test mined_orphaned_remined_broadcaster_latch ... ok
test production_proofs_orphaned_healed_without_a_hand ... ok
test reorg_announced_nobody_hears_go_server_ts_client_shape ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

     Running tests/transitions.rs (/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target/debug/deps/transitions-e7130c28c0d21cbd)

running 7 tests
test malformed_sdk_paths_are_rejected_before_root_reduction ... ok
test age_abandon_and_agreeing_hints_follow_the_lean_table ... ok
test envelopes_round_trip_and_reject_every_unknown_shape ... ok
test fork_tip_recheck_and_invalidation_retain_the_evidence_record ... ok
test proof_checks_fail_closed_and_bind_the_tracked_txid ... ok
test node_and_competitor_evidence_outrank_hints_but_reask_a_mined_word ... ok
test collection_routes_only_affected_heights_headers_and_suspects ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/verdicts.rs (/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target/debug/deps/verdicts-1dd76d88a07b161d)

running 2 tests
test arcade_twelve_words_and_reorg_markers_remain_hints ... ok
test arc_p0_2_twenty_bodies_are_only_hints ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests bsv_tracker

running 6 tests
test src/state.rs - state::Mined (line 8) - compile fail ... ok
test src/evidence.rs - evidence::CheckedProof (line 101) - compile fail ... ok
test src/evidence.rs - evidence::CheckedProof (line 110) - compile fail ... ok
test src/lib.rs - (line 61) ... ok
test src/lib.rs - (line 46) ... ok
test src/lib.rs - (line 30) ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.71s
```

### Final clippy

[X] Command and tail, exit 0.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target CARGO_BUILD_JOBS=4 cargo clippy --all-targets -- -D warnings
    Checking bsv-tracker v0.1.0 (/Users/johncalhoun/bsv/bsv-tracker)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.60s
```

### Final formatting check

[X] Command and tail, exit 0.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target CARGO_BUILD_JOBS=4 cargo fmt --all -- --check
(empty output)
```

### Final wasm build

[X] Command and tail, exit 0.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target CARGO_BUILD_JOBS=4 cargo build --target wasm32-unknown-unknown --features wasm
   Compiling bsv-tracker v0.1.0 (/Users/johncalhoun/bsv/bsv-tracker)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.66s
```

### Rustdoc after evidence wording was scoped

[X] Command and tail, exit 0.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target CARGO_BUILD_JOBS=4 RUSTDOCFLAGS=-Dwarnings cargo doc --no-deps
 Documenting bsv-tracker v0.1.0 (/Users/johncalhoun/bsv/bsv-tracker)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.96s
   Generated /Users/johncalhoun/bsv/targets/a6/bsv-tracker-target/doc/bsv_tracker/index.html
```

## Snapshot override boundary and final gates, 2026-10-09

[X] A boundary review found that a host could override `Headers::check` with a cached capability. With current headers unavailable, the pre-fix transition wrongly returned `Ok(())` and wrote a mined word. The added witness failed for that reason. Own and competitor transitions now invoke the default `Headers::check` through an internal wrapper forwarding current snapshot lookups; that method remains the only capability constructor. The witness now passes, preserving `Unknown`, returning `CheckError::Headers` and scheduling `ProofFailed(10)` for both kinds of proof.

### Boundary witness before the fix

[X] Command and tail, exit 101.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target CARGO_BUILD_JOBS=4 cargo test --test transitions cached_host_check_cannot_bypass_fail_closed_snapshot_lookup
   Compiling bsv-tracker v0.1.0 (/Users/johncalhoun/bsv/bsv-tracker)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.04s
     Running tests/transitions.rs (/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target/debug/deps/transitions-e7130c28c0d21cbd)

running 1 test
test cached_host_check_cannot_bypass_fail_closed_snapshot_lookup ... FAILED

failures:

---- cached_host_check_cannot_bypass_fail_closed_snapshot_lookup stdout ----

thread 'cached_host_check_cannot_bypass_fail_closed_snapshot_lookup' (43561431) panicked at tests/transitions.rs:287:5:
Ok(())
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    cached_host_check_cannot_bypass_fail_closed_snapshot_lookup

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 7 filtered out; finished in 0.00s

error: test failed, to rerun pass `--test transitions`
```

### Boundary witness after the fix

[X] Command and tail, exit 0.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target CARGO_BUILD_JOBS=4 cargo test --test transitions cached_host_check_cannot_bypass_fail_closed_snapshot_lookup
   Compiling bsv-tracker v0.1.0 (/Users/johncalhoun/bsv/bsv-tracker)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.07s
     Running tests/transitions.rs (/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target/debug/deps/transitions-e7130c28c0d21cbd)

running 1 test
test cached_host_check_cannot_bypass_fail_closed_snapshot_lookup ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 7 filtered out; finished in 0.00s
```

### Formatting after the boundary fix

[X] Command and tail, exit 0.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target CARGO_BUILD_JOBS=4 cargo fmt --all
(empty output)
```

### Final native suite after the boundary fix

[X] Command and tail, exit 0.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target CARGO_BUILD_JOBS=4 cargo test
   Compiling bsv-tracker v0.1.0 (/Users/johncalhoun/bsv/bsv-tracker)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.69s
     Running unittests src/lib.rs (/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target/debug/deps/bsv_tracker-25e0a87c7ed6b7bd)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/properties.rs (/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target/debug/deps/properties-de7cb4f8a30b8928)

running 4 tests
test reorg_reasks_at_or_above ... ok
test hint_changes_no_chain_word ... ok
test same_evidence_same_word ... ok
test mined_implies_checked_proof ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.92s

     Running tests/scenarios.rs (/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target/debug/deps/scenarios-a029baa32b53a4d2)

running 7 tests
test contract_2_pending_wallet_call_tracker_projection ... ok
test contract_3_tracker_word_only_chain_word ... ok
test contract_1_versioned_envelope_fails_loud ... ok
test reorg_announced_nobody_hears_go_server_ts_client_shape ... ok
test contract_4_served_proof_tracker_projection ... ok
test mined_orphaned_remined_broadcaster_latch ... ok
test production_proofs_orphaned_healed_without_a_hand ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/transitions.rs (/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target/debug/deps/transitions-e7130c28c0d21cbd)

running 8 tests
test age_abandon_and_agreeing_hints_follow_the_lean_table ... ok
test malformed_sdk_paths_are_rejected_before_root_reduction ... ok
test fork_tip_recheck_and_invalidation_retain_the_evidence_record ... ok
test envelopes_round_trip_and_reject_every_unknown_shape ... ok
test cached_host_check_cannot_bypass_fail_closed_snapshot_lookup ... ok
test proof_checks_fail_closed_and_bind_the_tracked_txid ... ok
test node_and_competitor_evidence_outrank_hints_but_reask_a_mined_word ... ok
test collection_routes_only_affected_heights_headers_and_suspects ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/verdicts.rs (/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target/debug/deps/verdicts-1dd76d88a07b161d)

running 2 tests
test arcade_twelve_words_and_reorg_markers_remain_hints ... ok
test arc_p0_2_twenty_bodies_are_only_hints ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests bsv_tracker

running 6 tests
test src/state.rs - state::Mined (line 8) - compile fail ... ok
test src/evidence.rs - evidence::CheckedProof (line 101) - compile fail ... ok
test src/evidence.rs - evidence::CheckedProof (line 110) - compile fail ... ok
test src/lib.rs - (line 63) ... ok
test src/lib.rs - (line 32) ... ok
test src/lib.rs - (line 48) ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.76s
```

### Final clippy after the boundary fix

[X] Command and tail, exit 0.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target CARGO_BUILD_JOBS=4 cargo clippy --all-targets -- -D warnings
    Checking bsv-tracker v0.1.0 (/Users/johncalhoun/bsv/bsv-tracker)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.58s
```

### Final formatting check after the boundary fix

[X] Command and tail, exit 0.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target CARGO_BUILD_JOBS=4 cargo fmt --all -- --check
(empty output)
```

### Final wasm build after the boundary fix

[X] Command and tail, exit 0.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target CARGO_BUILD_JOBS=4 cargo build --target wasm32-unknown-unknown --features wasm
   Compiling bsv-tracker v0.1.0 (/Users/johncalhoun/bsv/bsv-tracker)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.62s
```

### Final rustdoc after the boundary fix

[X] Command and tail, exit 0.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target CARGO_BUILD_JOBS=4 RUSTDOCFLAGS=-Dwarnings cargo doc --no-deps
 Documenting bsv-tracker v0.1.0 (/Users/johncalhoun/bsv/bsv-tracker)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.65s
   Generated /Users/johncalhoun/bsv/targets/a6/bsv-tracker-target/doc/bsv_tracker/index.html
```

[X] Boundary-fix total: 27 passed, 0 failed, 0 ignored. This is four properties, seven scenarios, eight branch/scheduler/boundary tests, two vocabulary tests and six documentation tests. The previous 26-test runs above are the recorded implementation history before the additional boundary witness.

## Landed #31 recheck correction and final gates, 2026-10-09

[SRC] While the lane ran, the stack advanced from the initial pin to `f95520fcd85e066ec341faffa9dd8f1f8f35a37e`. The only change to the transition's behavior is at `lean/Tracker.lean:340`: a matching recheck clears the completed `reask` as well as `suspect`. Charter sections 1 to 6 and the lane brief are unchanged. The added spendability theorem and its depth/application-rule predicate are outside this lane's host integration scope [D]. The scheduling projection exposes the age threshold; the host supplies its confirmation-depth policy separately.

[X] The new `successful_recheck_clears_completed_spend_and_fork_triggers` witness failed on the old Rust reduction with `Some(Spend)` instead of `None`. The fix clears the trigger on a matching root. The successful spend branch of the scenario of record and the successful suspect-tip branch now expect no pending trigger. An unavailable header still returns a fault and keeps the pending recheck; a stale word still keeps its spend trigger when there is no mined proof to recheck. The retained evidence is unchanged.

### Landed-rule witness before the fix

[X] Command and tail, exit 101.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target CARGO_BUILD_JOBS=4 cargo test --test transitions successful_recheck_clears_completed_spend_and_fork_triggers
   Compiling bsv-tracker v0.1.0 (/Users/johncalhoun/bsv/bsv-tracker)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.05s
     Running tests/transitions.rs (/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target/debug/deps/transitions-e7130c28c0d21cbd)

running 1 test
test successful_recheck_clears_completed_spend_and_fork_triggers ... FAILED

failures:

---- successful_recheck_clears_completed_spend_and_fork_triggers stdout ----

thread 'successful_recheck_clears_completed_spend_and_fork_triggers' (43686409) panicked at tests/transitions.rs:185:5:
assertion `left == right` failed
  left: Some(Spend)
 right: None
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    successful_recheck_clears_completed_spend_and_fork_triggers

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 8 filtered out; finished in 0.00s

error: test failed, to rerun pass `--test transitions`
```

### Landed-rule witness after the fix

[X] Command and tail, exit 0.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target CARGO_BUILD_JOBS=4 cargo test --test transitions successful_recheck_clears_completed_spend_and_fork_triggers
   Compiling bsv-tracker v0.1.0 (/Users/johncalhoun/bsv/bsv-tracker)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.19s
     Running tests/transitions.rs (/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target/debug/deps/transitions-e7130c28c0d21cbd)

running 1 test
test successful_recheck_clears_completed_spend_and_fork_triggers ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 8 filtered out; finished in 0.00s
```

### Formatting after the landed-rule fix

[X] Command and tail, exit 0.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target CARGO_BUILD_JOBS=4 cargo fmt --all
(empty output)
```

### Final native suite at the final stack pin

[X] Command and tail, exit 0.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target CARGO_BUILD_JOBS=4 cargo test
   Compiling bsv-tracker v0.1.0 (/Users/johncalhoun/bsv/bsv-tracker)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.58s
     Running unittests src/lib.rs (/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target/debug/deps/bsv_tracker-25e0a87c7ed6b7bd)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/properties.rs (/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target/debug/deps/properties-de7cb4f8a30b8928)

running 4 tests
test reorg_reasks_at_or_above ... ok
test hint_changes_no_chain_word ... ok
test same_evidence_same_word ... ok
test mined_implies_checked_proof ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.94s

     Running tests/scenarios.rs (/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target/debug/deps/scenarios-a029baa32b53a4d2)

running 7 tests
test contract_2_pending_wallet_call_tracker_projection ... ok
test contract_3_tracker_word_only_chain_word ... ok
test contract_4_served_proof_tracker_projection ... ok
test contract_1_versioned_envelope_fails_loud ... ok
test mined_orphaned_remined_broadcaster_latch ... ok
test reorg_announced_nobody_hears_go_server_ts_client_shape ... ok
test production_proofs_orphaned_healed_without_a_hand ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/transitions.rs (/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target/debug/deps/transitions-e7130c28c0d21cbd)

running 9 tests
test age_abandon_and_agreeing_hints_follow_the_lean_table ... ok
test successful_recheck_clears_completed_spend_and_fork_triggers ... ok
test fork_tip_recheck_and_invalidation_retain_the_evidence_record ... ok
test envelopes_round_trip_and_reject_every_unknown_shape ... ok
test cached_host_check_cannot_bypass_fail_closed_snapshot_lookup ... ok
test malformed_sdk_paths_are_rejected_before_root_reduction ... ok
test node_and_competitor_evidence_outrank_hints_but_reask_a_mined_word ... ok
test collection_routes_only_affected_heights_headers_and_suspects ... ok
test proof_checks_fail_closed_and_bind_the_tracked_txid ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/verdicts.rs (/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target/debug/deps/verdicts-1dd76d88a07b161d)

running 2 tests
test arcade_twelve_words_and_reorg_markers_remain_hints ... ok
test arc_p0_2_twenty_bodies_are_only_hints ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests bsv_tracker

running 6 tests
test src/state.rs - state::Mined (line 8) - compile fail ... ok
test src/evidence.rs - evidence::CheckedProof (line 101) - compile fail ... ok
test src/evidence.rs - evidence::CheckedProof (line 110) - compile fail ... ok
test src/lib.rs - (line 32) ... ok
test src/lib.rs - (line 48) ... ok
test src/lib.rs - (line 63) ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.78s
```

### Final clippy at the final stack pin

[X] Command and tail, exit 0.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target CARGO_BUILD_JOBS=4 cargo clippy --all-targets -- -D warnings
    Checking bsv-tracker v0.1.0 (/Users/johncalhoun/bsv/bsv-tracker)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.58s
```

### Final formatting check at the final stack pin

[X] Command and tail, exit 0.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target CARGO_BUILD_JOBS=4 cargo fmt --all -- --check
(empty output)
```

### Final wasm build at the final stack pin

[X] Command and tail, exit 0.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target CARGO_BUILD_JOBS=4 cargo build --target wasm32-unknown-unknown --features wasm
   Compiling bsv-tracker v0.1.0 (/Users/johncalhoun/bsv/bsv-tracker)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.68s
```

### Final rustdoc at the final stack pin

[X] Command and tail, exit 0.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-target CARGO_BUILD_JOBS=4 RUSTDOCFLAGS=-Dwarnings cargo doc --no-deps
 Documenting bsv-tracker v0.1.0 (/Users/johncalhoun/bsv/bsv-tracker)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.67s
   Generated /Users/johncalhoun/bsv/targets/a6/bsv-tracker-target/doc/bsv_tracker/index.html
```

[X] Total at base `60cc768`: 28 passed, 0 failed, 0 ignored: four properties, seven scenarios, nine transition/scheduler/boundary tests, two vocabulary tests and six documentation tests. All five required gates exit 0. The older 26/27-test runs are history; the envelope reconciliation below supersedes this base count.


## Envelope reconciliation (2026-10-09)

[X] Repository `/Users/johncalhoun/bsv/bsv-tracker`, no remote. Base `60cc7686b1ed748afa591cdc4094ee2f9e38cebd`; branch `a6-30/envelope-reconcile`; worktree `/Users/johncalhoun/bsv/targets/a6/bsv-tracker-envelope`. This section is committed with the implementation that follows witness commit `dcc70f8` (`test: pin six emitter envelopes to expose tracker schema drift`). Main remains at the base; no push, PR, stash, transport, wallet operation or sub-agent was used.

[SRC] Both reference files were read only through `git -C /Users/johncalhoun/bsv/rust-chaintracks show a62f9ed:<path>`. Schema: `docs/CHAIN-EVENTS.md:13-35`; exact H/outpoint/event widths: `src/events.rs:13-85`; shape checks: `src/events.rs:125-185`; host fault rule: `docs/CHAIN-EVENTS.md:200-206`; six examples: `docs/CHAIN-EVENTS.md:265,269,273,277,281,285`. The examples match the stack's `docs/p0/a3-32-chain-event-envelope.md` copy byte for byte, and the fixture files preserve them with a trailing newline.

[X] The six example witnesses fail before implementation: five have unknown fields or header/outpoint maps where the old projection expects strings; invalidated fails direct ChainEvent serde on the previously unsupported `v`. After implementation, all six parse and round-trip through ChainEvent, ChainEnvelope and decode_envelope. Invalidated/frozen also match example bytes; header-bearing cases compare JSON values because object key order is not a schema rule. Four additional tests cover typed future-kind/version faults, malformed known shapes/legacy fields, inclusive reorg routing with historical evidence, and a tip payload that cannot bypass a failed checked snapshot.

[X] Base suite 28/28; final suite 38/38 (ten envelope tests, four properties at 256 cases each, seven scenarios, nine transition/boundary tests, two vocabulary tests and six doc tests). All final gates exit 0. The transient rustdoc failure was three unescaped [SRC] labels in API documentation, corrected below; no machine behavior changed in that repair.

[X] `src/evidence.rs`, `src/state.rs`, `src/tracker.rs`, Cargo.toml and Cargo.lock are byte-identical to the base. The decoder accepts the pinned shape, including required H fields and exactly two competing headers; it validates relationships and returns UnknownKind/UnknownVersion/UnknownShape instead of an event on a fault. Headers::check still supplies checked inclusion evidence. Reorg routing uses forkHeight, inclusive of the deactivated headers' heights, while retaining the original checked proof record. The 0.1.0 changelog records the correction; complete field changes and caller migration are in docs/CHAIN-EVENTS.md.

[D] This is an unpublished 0.1.0 Rust/accepted-shape API correction; after publication it would require a minor release. No stored-state migration is involved: old proofs still re-enter through targeted checking, bounded by tracked rows. Risk before shipping: hosts must report a returned fault and preserve its unacknowledged cursor; the crate has no transport to enforce that behavior. Live emitter delivery, cursor persistence, host adapters and browser bindings remain unverified. Next: local branch review, then the app badge, overlay settlement and wallet spend adapters. Rollback: return a host to its previous adapter, keeping the old hash-only projection disconnected from this emitter.

### Exact validation commands and tails

[X] Every run below used the worktree and the explicit target directory with four build jobs. Logs live alongside that target directory, named `bsv-tracker-envelope-target-<run>.log`.


### baseline

[X] Exit 0. Total: 28 passed, 0 failed, 0 ignored.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-envelope-target CARGO_BUILD_JOBS=4 cargo test --workspace

running 6 tests
test src/state.rs - state::Mined (line 8) - compile fail ... ok
test src/evidence.rs - evidence::CheckedProof (line 110) - compile fail ... ok
test src/evidence.rs - evidence::CheckedProof (line 101) - compile fail ... ok
test src/lib.rs - (line 32) ... ok
test src/lib.rs - (line 63) ... ok
test src/lib.rs - (line 48) ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.69s
```


### red

[X] Exit 101. Total: 0 passed, 6 failed, 0 ignored.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-envelope-target CARGO_BUILD_JOBS=4 cargo test --test chain_events
   Compiling bsv-tracker v0.1.0 (/Users/johncalhoun/bsv/targets/a6/bsv-tracker-envelope)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.50s
     Running tests/chain_events.rs (/Users/johncalhoun/bsv/targets/a6/bsv-tracker-envelope-target/debug/deps/chain_events-422d103fce1076d1)

running 6 tests
test pinned_fork_round_trip ... FAILED
test pinned_tip_round_trip ... FAILED
test pinned_reorg_round_trip ... FAILED
test pinned_frozen_round_trip ... FAILED
test pinned_tip_age_round_trip ... FAILED
test pinned_invalidated_round_trip ... FAILED

failures:

---- pinned_fork_round_trip stdout ----

thread 'pinned_fork_round_trip' (43951397) panicked at tests/chain_events.rs:8:50:
the pinned envelope must decode: UnknownShape { version: Some(1), detail: "invalid type: map, expected a string" }

---- pinned_tip_round_trip stdout ----

thread 'pinned_tip_round_trip' (43951402) panicked at tests/chain_events.rs:8:50:
the pinned envelope must decode: UnknownShape { version: Some(1), detail: "unknown field `header`, expected `height` or `hash`" }

---- pinned_reorg_round_trip stdout ----

thread 'pinned_reorg_round_trip' (43951400) panicked at tests/chain_events.rs:8:50:
the pinned envelope must decode: UnknownShape { version: Some(1), detail: "unknown field `deactivatedHeaders`, expected one of `forkHeight`, `depth`, `deactivated`, `newTip`" }

---- pinned_frozen_round_trip stdout ----

thread 'pinned_frozen_round_trip' (43951398) panicked at tests/chain_events.rs:8:50:
the pinned envelope must decode: UnknownShape { version: Some(1), detail: "invalid type: map, expected a string" }

---- pinned_tip_age_round_trip stdout ----

thread 'pinned_tip_age_round_trip' (43951401) panicked at tests/chain_events.rs:8:50:
the pinned envelope must decode: UnknownShape { version: Some(1), detail: "unknown field `tip`, expected `seconds`" }
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- pinned_invalidated_round_trip stdout ----

thread 'pinned_invalidated_round_trip' (43951399) panicked at tests/chain_events.rs:9:57:
ChainEvent serde must gate v:1: Error("unknown field `v`, expected `blockHash`", line: 0, column: 0)


failures:
    pinned_fork_round_trip
    pinned_frozen_round_trip
    pinned_invalidated_round_trip
    pinned_reorg_round_trip
    pinned_tip_age_round_trip
    pinned_tip_round_trip

test result: FAILED. 0 passed; 6 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--test chain_events`
```


### green-examples

[X] Exit 0. Total: 6 passed, 0 failed, 0 ignored.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-envelope-target CARGO_BUILD_JOBS=4 cargo test --test chain_events
   Compiling bsv-tracker v0.1.0 (/Users/johncalhoun/bsv/targets/a6/bsv-tracker-envelope)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 2.13s
     Running tests/chain_events.rs (/Users/johncalhoun/bsv/targets/a6/bsv-tracker-envelope-target/debug/deps/chain_events-422d103fce1076d1)

running 6 tests
test pinned_invalidated_round_trip ... ok
test pinned_frozen_round_trip ... ok
test pinned_tip_age_round_trip ... ok
test pinned_fork_round_trip ... ok
test pinned_reorg_round_trip ... ok
test pinned_tip_round_trip ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```


### fmt-apply

[X] Exit 0.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-envelope-target CARGO_BUILD_JOBS=4 cargo fmt --all
(empty output)
```


### green

[X] Exit 0. Total: 10 passed, 0 failed, 0 ignored.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-envelope-target CARGO_BUILD_JOBS=4 cargo test --test chain_events
   Compiling bsv-tracker v0.1.0 (/Users/johncalhoun/bsv/targets/a6/bsv-tracker-envelope)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.45s
     Running tests/chain_events.rs (/Users/johncalhoun/bsv/targets/a6/bsv-tracker-envelope-target/debug/deps/chain_events-422d103fce1076d1)

running 10 tests
test pinned_invalidated_round_trip ... ok
test pinned_frozen_round_trip ... ok
test pinned_tip_age_round_trip ... ok
test pinned_reorg_round_trip ... ok
test future_kind_and_version_are_typed_host_faults ... ok
test pinned_tip_round_trip ... ok
test pinned_fork_round_trip ... ok
test pinned_tip_header_cannot_bypass_the_checked_snapshot ... ok
test pinned_reorg_keeps_the_inclusive_height_routing_and_evidence_record ... ok
test known_shapes_refuse_legacy_fields_and_malformed_headers ... ok

test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```


### fmt-apply-final

[X] Exit 0.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-envelope-target CARGO_BUILD_JOBS=4 cargo fmt --all
(empty output)
```


### test

[X] Exit 0. Total: 38 passed, 0 failed, 0 ignored.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-envelope-target CARGO_BUILD_JOBS=4 cargo test --workspace

running 6 tests
test src/state.rs - state::Mined (line 8) - compile fail ... ok
test src/evidence.rs - evidence::CheckedProof (line 101) - compile fail ... ok
test src/evidence.rs - evidence::CheckedProof (line 110) - compile fail ... ok
test src/lib.rs - (line 32) ... ok
test src/lib.rs - (line 63) ... ok
test src/lib.rs - (line 48) ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.74s
```


### clippy

[X] Exit 0.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-envelope-target CARGO_BUILD_JOBS=4 cargo clippy --all-targets -- -D warnings
    Checking proptest v1.11.0
    Checking bsv-tracker v0.1.0 (/Users/johncalhoun/bsv/targets/a6/bsv-tracker-envelope)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 5.32s
```


### fmt

[X] Exit 0.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-envelope-target CARGO_BUILD_JOBS=4 cargo fmt --all -- --check
(empty output)
```


### wasm

[X] Exit 0.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-envelope-target CARGO_BUILD_JOBS=4 cargo build --target wasm32-unknown-unknown --features wasm
   Compiling bsv-rs v0.3.35
   Compiling bsv-tracker v0.1.0 (/Users/johncalhoun/bsv/targets/a6/bsv-tracker-envelope)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 19.75s
```


### doc-failed

[X] Exit 101.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-envelope-target CARGO_BUILD_JOBS=4 RUSTDOCFLAGS=-Dwarnings cargo doc --no-deps
 Documenting bsv-tracker v0.1.0 (/Users/johncalhoun/bsv/targets/a6/bsv-tracker-envelope)
error: unresolved link to `SRC`
 --> src/events.rs:7:6
  |
7 | /// [SRC] rust-chaintracks@a62f9ed docs/CHAIN-EVENTS.md:13-23;
  |      ^^^ no item named `SRC` in scope
  |
  = help: to escape `[` and `]` characters, add '\' before them like `\[` or `\]`
  = note: `-D rustdoc::broken-intra-doc-links` implied by `-D warnings`
  = help: to override `-D warnings` add `#[allow(rustdoc::broken_intra_doc_links)]`

error: unresolved link to `SRC`
  --> src/events.rs:25:6
   |
25 | /// [SRC] rust-chaintracks@a62f9ed src/events.rs:43-48.
   |      ^^^ no item named `SRC` in scope
   |
   = help: to escape `[` and `]` characters, add '\' before them like `\[` or `\]`

error: unresolved link to `SRC`
  --> src/events.rs:34:6
   |
34 | /// [SRC] rust-chaintracks@a62f9ed docs/CHAIN-EVENTS.md:24-35.
   |      ^^^ no item named `SRC` in scope
   |
   = help: to escape `[` and `]` characters, add '\' before them like `\[` or `\]`

error: could not document `bsv-tracker`
```


### doc

[X] Exit 0.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-envelope-target CARGO_BUILD_JOBS=4 RUSTDOCFLAGS=-Dwarnings cargo doc --no-deps
 Documenting bsv-tracker v0.1.0 (/Users/johncalhoun/bsv/targets/a6/bsv-tracker-envelope)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.53s
   Generated /Users/johncalhoun/bsv/targets/a6/bsv-tracker-envelope-target/doc/bsv_tracker/index.html
```


### final-test

[X] Exit 0. Total: 38 passed, 0 failed, 0 ignored.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-envelope-target CARGO_BUILD_JOBS=4 cargo test --workspace

running 6 tests
test src/evidence.rs - evidence::CheckedProof (line 110) - compile fail ... ok
test src/state.rs - state::Mined (line 8) - compile fail ... ok
test src/evidence.rs - evidence::CheckedProof (line 101) - compile fail ... ok
test src/lib.rs - (line 48) ... ok
test src/lib.rs - (line 63) ... ok
test src/lib.rs - (line 32) ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.70s
```


### final-clippy

[X] Exit 0.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-envelope-target CARGO_BUILD_JOBS=4 cargo clippy --all-targets -- -D warnings
    Checking bsv-tracker v0.1.0 (/Users/johncalhoun/bsv/targets/a6/bsv-tracker-envelope)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.58s
```


### final-fmt

[X] Exit 0.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-envelope-target CARGO_BUILD_JOBS=4 cargo fmt --all -- --check
(empty output)
```


### final-wasm

[X] Exit 0.

```text
$ CARGO_TARGET_DIR=/Users/johncalhoun/bsv/targets/a6/bsv-tracker-envelope-target CARGO_BUILD_JOBS=4 cargo build --target wasm32-unknown-unknown --features wasm
   Compiling bsv-tracker v0.1.0 (/Users/johncalhoun/bsv/targets/a6/bsv-tracker-envelope)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.43s
```

## Envelope version 2: `split` and `splitResolved` (2026-10-17)

[X] Worktree `/Volumes/Lanes/worktrees/bsv-tracker/tracker-v2`, branch `lane/tracker-v2`, base `5f5bd94`; Calhooon/bsv-tracker #11. No push, PR, tag, publish or stash.

[SRC] The emitter was read only through `git -C /Volumes/Lanes/targets/l2/ct-public-v0.4.1 show v0.4.1:<path>`: `src/events.rs:50-57` (`SplitTip`), `95-107` (the two variants), `130-146` (the version gate), `157-161,210-232` (the relationship checks); `docs/SPLITS.md:68-101`; `docs/CHAIN-EVENTS.md:1-8,204-221`; `migrations/0010_rung_tips.sql:63-74,82-87` (the emitted key order). The state rule's source is `bsv-stack-lean docs/RULINGS-2026-10-12.md:323-329`.

| change | witness | result |
|---|---|---|
| `ChainEvent::Split`, `ChainEvent::SplitResolved`, `SplitTip`, `ChainEvent::version()`; serialization carries the kind's version | `pinned_split_round_trip`, `pinned_split_resolved_round_trip` (byte equal) | pass |
| gate: `v: 1` six kinds, `v: 2` two split kinds; other `v` `UnknownVersion`, crossed kinds `UnknownKind` | `future_kind_and_version_are_typed_host_faults`, `version_one_kinds_under_version_two_are_refused_with_valid_bodies` | pass |
| the emitter's split relationship checks | `split_shapes_mirror_the_emitter_relationship_checks` (41 refused shapes, the tip-at-`forkHeight` boundary admitted) | pass |
| split: suspect plus `Reask::Fork { height: forkHeight }` at or above, no word moves | `split_marks_a_mined_word_suspect_and_never_stale`, `split_writes_no_word` (256 ChaCha traces, emptied snapshot) | pass |
| splitResolved: recheck of suspect words at or above through the snapshot | `split_resolved_rechecks_through_the_snapshot` (clear, stale, unavailable, untouched) | pass |
| tracker routing `at_or_above(forkHeight)` for both kinds | `tracker_routes_splits_to_the_mined_range_at_or_above` | pass |
| the six version-1 kinds unchanged | the six `pinned_*_round_trip` and every earlier test, unmodified except three assertions that named `v: 2` as an unknown version, now `v: 3` | pass |

[X] Gate, each exit 0, logs under `/Volumes/Lanes/out/bsv-tracker/tracker-v2/`: `cargo fmt --check`; `cargo +1.99.0 clippy --all-targets -- -D warnings` (and the default stable); `cargo test`, 43 passed (chain_events 14, properties 4, scenarios 7, splits 4, transitions 9, verdicts 2, doc tests 3); `cargo +1.88.0 check`; `cargo build --target wasm32-unknown-unknown --features wasm`; `actionlint .github/workflows/ci.yml`. The `vectors` job's command, run locally: `test result: ok. 8 passed`.

[D] The two split vectors are synthetic in the documented shape: the emitter publishes no literal example and no beta envelope was captured. The decoder refuses a version-1 kind under `v: 2`, which the emitter's own reader admits; the emitter never writes one. The Lean machine has no split input, so the rule is a projection of the ruling, unproved in Lean. Unverified: live delivery from the beta, a host adapter, the stack's corpus scenario for the rule.

## The doubts' test of record: the journals' states after every row (#51, 2026-11-28)

[X] Worktree `bsv-tracker-trk-51-2`, branch `lane/trk-51-2`, base `3e792c1` (beta, with the doubts' state and reducer of #51 landed). The test is `tests/journal_states.rs`; the reducer is `bsv_tracker::doubts`, unchanged by this section.

[SRC] The stack: bsv-stack-lean at `7213ef4a`, `lean/Headers/Doubts.lean` (`raw`, `prune`, `step`, `run`) and the journal driver `tools/journal/JournalRun.lean`, whose line the states files hold: `<cursor> tip=<t> splits=[..] rivals=[..] summary=<fork:tip or ->`. The totals are those of `docs/DECISIONS-2026-10-19.md` 28.22: production 6,254 rows, the beta 39,686 rows, eleven of them unreadable.

The journals and the states files are private to the estate and nothing of them is committed: no row, no states line, no cursor, hash or height, no fixture cut from them. The test reads them in place from `BSV_TRACKER_JOURNALS_DIR` (`production.events.jsonl`, `beta.events.jsonl`) and `BSV_TRACKER_JOURNAL_STATES_DIR` (`production.states.txt`, `beta.states.txt`).

What the test does, for each journal: from `Doubts::cold(0)` under `Bounds::new(400)`, each row (an object of exactly `cursor`, a string of digits, and `event`) is decoded by the crate's own `decode_envelope`, folded by `doubts::step`, and compared with the next states line two ways: the ruled comparison (the cursor, the tip, the splits in order, the rivals as a set with no pair twice, the summary) and the line byte for byte against `format!("{cursor} {ds}")`, which pins the rivals' order. A delivered `unreadable` row is not an envelope; it is counted and skipped, as the driver skips it, and consumes no states line. A decoder refusal, a kind the driver writes no line for, a states line too many or too few, or a total other than the stack's fails the test. A failure names the journal, the line's number and the names of the fields that differ (`cursor`, `tip`, `splits`, `rivals`, `summary`, `line`), never a value. `a_wrong_line_is_named_by_its_fields` pins that naming on a hand-built `Doubts` and hand-written lines, with nothing of a journal.

With `BSV_TRACKER_JOURNALS_DIR` unset (CI's run) the test prints its `SKIPPED` line and passes; with the journals named and `BSV_TRACKER_JOURNAL_STATES_DIR` unset it fails, so a half-named run never reads as green.

[X] The run of record, on the host that mounts both folders (the SDK of rule 10 named for the link):

```text
$ BSV_TRACKER_JOURNALS_DIR=<journals> BSV_TRACKER_JOURNAL_STATES_DIR=<states> \
    cargo test --locked --test journal_states -- --nocapture
running 2 tests
test a_wrong_line_is_named_by_its_fields ... ok
JOURNAL STATES production: rows 6254, unreadable skipped 0, folded 6254, states lines compared 6254, equal 6254 (the rivals as a set), byte-equal 6254
JOURNAL STATES beta: rows 39686, unreadable skipped 11, folded 39675, states lines compared 39675, equal 39675 (the rivals as a set), byte-equal 39675
test journals_reproduce_the_states_after_every_row ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.78s
```

[X] With the variable unset:

```text
$ cargo test --locked --test journal_states
running 2 tests
SKIPPED journals_reproduce_the_states_after_every_row: BSV_TRACKER_JOURNALS_DIR is unset (the header service's journals are private to the estate; nothing of them is committed)
test journals_reproduce_the_states_after_every_row ... ok
test a_wrong_line_is_named_by_its_fields ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

[X] Every row of both journals but the eleven unreadable ones passes the crate's decoder, and every folded row's state equals its states line both ways: the reducer reproduces the state after every row of the header service's two journals from a cold start.

[D] The journals exercise `tip`, `fork`, `reorg` and `tipAge` rows alone, and no `reorg` among them removes more than one header; the `split` and `splitResolved` arms, a reorg of several headers or of none, and a start that is not cold are pinned by `tests/doubts_rows.rs`, not here.

## The doubts' theorems as properties (#51, 2026-11-28)

[X] Worktree `bsv-tracker-trk-51-4`, branch `lane/trk-51-4`, from beta with the doubts' reducer, the keyed splits, the bound, the depth, the guard and the snapshot of #51 landed. The test is `tests/doubts_properties.rs`: 31 tests, each named for the Lean theorem it mirrors, 256 cases each from the explicit ChaCha seed with no failure persistence, as `tests/properties.rs`. No case is a journal row.

[SRC] The stack: bsv-stack-lean at `08ce467d` (`08ce467d2251c14f8a32719deb5f6e904d869bc4`), `lean/Headers/Doubts.lean` and `lean/Headers/Host.lean` (sections 6 and 12), read as they stand there, and `docs/p0/reorg-proof-cut2-2026-11-18.md`, its parts "Cut 1f" and "Cut 1g".

The draw: rows over heights 0 to 600 (half the cases anywhere in that range, half within 40 of a drawn base, where rivals, splits and tips meet), under a settled line of 2, 5 or 400; a `tip` row half the time, a `fork`, a well-formed `reorg` of up to 24 removed headers, now and then the hand-built `reorg` that removes none, a `split` and a `splitResolved`, each split row naming one of four keys, two of which are one key in two cases. A start is any value `Doubts::new` holds: no invariant is asked of it. The headers are `TestHeaders` with a drawn tip, above or below the feed's; the guard's cases add mined words whose root the headers carry, mined words whose root has since moved, paths at heights the headers do not carry, and each word that claims nothing of the chain, under no rule or one of two rules. Every height from 0 to 645 is asked. The Lean's `runUnpruned`, `dropped`, `effDepthFeedTip`, `Tracker.spendable`, `Tracker.stillConfirmed` and `Tracker.rootChecks`, which are not items of the crate, are mirrored in the test under their names, as is the host's page loop (`readC`), which is the host's.

| test | the Lean's theorem (`Doubts.lean` unless said) | what is checked |
|---|---|---|
| `safe_either_lag` | `effDepth_le_depth`, `safe_either_lag`, `effDepth_le_lead_headers` | on a start, its run and its unpruned run: `eff <= depth(headers' tip, x)`; for every held entry forking at or below `x`, `eff` at most the feed's tip, and at most the headers' tip, less its tip (stopped at zero) |
| `no_feed_is_today` | `no_feed_is_today`, `live_no_feed` | cold doubts at any tip, 0 included, and any doubts with no rival, split or summary: `eff == depth`; `spendable_eff` equals today's guard (`Tracker.spendable`); `may_enter` is "the root checks and two deep" |
| `run_safe` | `run_safe` | from cold, any rows, any headers, every `x`: `eff(run) <= eff(unpruned)` |
| `run_safe_from` | `run_safe_from` | the same from any start |
| `run_exact` | `run_exact` | from cold, `N` from 1 to 8: when every dropped entry's tip plus `N` is at most the lesser of the run's tip and the headers' tip, `N <= eff(run)` exactly when `N <= eff(unpruned)`; the hypothesis is met with something dropped in some case (checked) |
| `state_bound` | `state_bound` | from cold, after every prefix: the held entries forking at or below the tip number at most the settled line plus two |
| `reorg_holds_until_headers` | `reorg_holds_until_headers` | from any start, a `reorg` row at `fh` whose removed branch tops at `m`, then any rows, the headers' tip at most `m`: `eff == 0` at every height from `fh` up |
| `stale_feed_only_unseen` | `stale_feed_only_unseen` | two hosts, the stale one's tip not above the fresh one's: where the stale passes `N` and the fresh refuses, the fresh holds an open split (an entry, key and height) at or below `x` the stale lacks, or an entry forking at or below `x`, fewer than `N` below the lesser of its tip and the headers', that no entry of the stale covers; asked at the least such `N`, since the conclusion only weakens as `N` rises |
| `lesser_cost_bound` | `lesser_cost_bound`, `effDepth_le_feedTip`, `effDepth_eq_feedTip` | `eff <= effFeedTip <= eff + (feed tip - headers' tip)`, equal when the feed is not ahead |
| `safety` | `safety`, `spendableEff_imp_spendable` | under any doubts: `spendable_eff` true implies today's guard true; `may_enter` true implies the root checks and the path is two deep under the headers |
| `coldFrom_safe` | `Host.lean` `coldFrom_safe`, `least_covers` | `U` the unpruned run from any start: `Snapshot::least(U)` covers `U` (its tip, every open split, every held entry covered), and the run from its doubts over later rows passes nothing `unpruned(U, later)` refuses |
| `least_enough` | `Host.lean` `least_enough` | the same from cold: against the unpruned run of all the rows |
| `least_fold_coversK` | `Host.lean` `least_fold_tip_splits`, `least_fold_coversK` | the service's fold (`Snapshot::fold`) of the least snapshot has the tip and the open splits of the least snapshot of the run, exactly, and covers that run by key |
| `split_row_holds` | `split_row_holds` | after any `split` row, from any doubts: `eff == 0` from its fork height up, under headers that fault too (`Ok(0)`, no header read) |
| `split_new_key` | `split_new_key` | a key not open goes to the front at the row's height |
| `split_open_key` | `split_open_key` | a key open keeps its place and takes the lower of its height and the row's |
| `split_adds_rival` | `split_adds_rival` | a `split` row's rivals are a `fork` row's at its fork height with its lower witness tip as the competitor; tip and summary stay |
| `splitResolved_mem` | `splitResolved_mem`, `splitResolved_ends_key` | after a `splitResolved` the open entries are the old ones of other keys, in order, and the key is not open |
| `splitResolved_unknown` | `splitResolved_unknown` | for a key not open, `raw` changes nothing |
| `splitResolved_reads_no_height` | `splitResolved_reads_no_height` | two fork heights, one answer |
| `splitResolved_keeps_other` | `splitResolved_keeps_other` | every open entry of another key still holds from its height up |
| `split_holds_until_resolved` | `split_holds_until_resolved`, `run_keeps_hold` | with no `splitResolved` for its key, an open split stays open at its height or lower and holds from its height up, through any rows |
| `splits_never_shrink` | `splits_never_shrink` | no row but a `splitResolved` lowers the count of open splits |
| `run_perm` | `run_perm` | two starts alike but for the order of their rivals and their splits: after any rows the same rivals and splits as sets, one tip, one summary, one depth at every height |
| `trips_iff` | `Host.lean` `trips_iff`, `within_never_trips`, `run_splits` | under a named number `n` (0 to 3): `run_checked` is out exactly when some row leaves more than `n` keys open in the unpruned run; its doubts are `run`'s either way; out in some case (checked) |
| `trips_none` | `Host.lean` `trips_none`, `absent_is_today` | with the number absent: `Checked::Within(run)` |
| `out_passes_nothing` | `Host.lean` `out_passes_nothing` | out: `eff_c == 0` at every height; no `mined` word passes `spendable_c` under a spend depth of 1 or more; a word with no height is today's guard |
| `effC_le` | `Host.lean` `effC_le` | within, `eff_c` is `eff_depth`; out, never above it |
| `accepts_iff` | `Host.lean` `accepts_iff`, `refuse_version`, `refuse_unreadable`, `overfull_refused`, `refuse_tip` | `accepts` takes a served snapshot exactly on its five conditions (at the host's cursor or past it; a version `Params::versions` names; readable through its own cursor; within `Params::bound`; its tip the host's header by height and hash); `start_from` gives its doubts and cursor or builds none; a refusal names the earliest failing condition in the Lean's order (the crate's own promise) |
| `starts_le_reads` | `Host.lean` `starts_le_reads`, `readC_counts`, `in_never_starts`, `leaves_out`, `refused_stays` | over the page loop, mirrored on the crate's `run_checked` and `start_from`: each read counts one read and at most one start; a host in its contract makes no start; an out host that takes a snapshot is in at its doubts and cursor, one refused or unanswered stays as it was; starts at most reads (both a taken and a refused start occur, checked) |
| `registerAncestor_is_onProof` | `registerAncestor_is_onProof` | see below |

[X] The run (the SDK of rule 10 named for the link; the lines in name order):

```text
$ cargo test --locked --test doubts_properties
running 31 tests
test accepts_iff ... ok
test coldFrom_safe ... ok
test effC_le ... ok
test least_enough ... ok
test least_fold_coversK ... ok
test lesser_cost_bound ... ok
test no_feed_is_today ... ok
test out_passes_nothing ... ok
test registerAncestor_is_onProof ... ok
test reorg_holds_until_headers ... ok
test run_exact ... ok
test run_perm ... ok
test run_safe ... ok
test run_safe_from ... ok
test safe_either_lag ... ok
test safety ... ok
test splitResolved_keeps_other ... ok
test splitResolved_mem ... ok
test splitResolved_reads_no_height ... ok
test splitResolved_unknown ... ok
test split_adds_rival ... ok
test split_holds_until_resolved ... ok
test split_new_key ... ok
test split_open_key ... ok
test split_row_holds ... ok
test splits_never_shrink ... ok
test stale_feed_only_unseen ... ok
test starts_le_reads ... ok
test state_bound ... ok
test trips_iff ... ok
test trips_none ... ok

test result: ok. 31 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.42s
```

In the full suite (`cargo test --locked`) the total is 161 passed, 0 failed, against 129 at the base: these 31 and the key-case test of the source change (`a_mixed_case_key_is_held_in_lower_case`).

[X] Five faults planted in `src/doubts.rs`, one at a time and reverted after, each fail some of these tests: the summary not re-keyed by a `reorg` row (`run_safe`, `run_safe_from`, `coldFrom_safe`, `least_enough`, `least_fold_coversK` fail); a key already open keeping its stored height (`split_row_holds`, `split_open_key`); the lead read under the feed's tip alone (`safe_either_lag`, `reorg_holds_until_headers`); the readable cursor unchecked (`accepts_iff`); the summary not read by the depth (six fail).

The theorems issue #51 names, each by its test: `safe_either_lag`, `reorg_holds_until_headers`, `run_safe`, `run_exact`, `state_bound` and `lesser_cost_bound` are each a test of the same name. None is left without one.

`registerAncestor` (section 6) is no new item of the crate: it is the tracker's own proof step on a new state, `State::measured(bytes)` stepped with `Evidence::Proof(Proof::new(bytes, path))`, since the host holds the ancestor's bytes (they came in the BEEF). The test builds the ancestor from its txid with a proof on a stated length, the road of a host with no bytes, whose answer at an unmeasured state's door is the same header check. `registerAncestor_is_onProof` pins that: the word is `mined` at the path's height with the path and the header it was checked against as its evidence, not suspect and with no re-ask, exactly when the path's leaf is the txid and the headers carry its root at its height; otherwise the step is an error and the word stays `unknown` with no evidence. The crate's check also asks the headers' tip at or above the height, which the Lean's `onProof` does not; every header the test draws is at or below the tip, where the two agree.

What changed since the plan wrote appendix C, mirrored as the Lean states it now:

- The open splits are entries, a key and a fork height (cut 1f). `stale_feed_only_unseen` reads "an open split the stale host lacks" as an entry `p ∉ ds.splits`; the snapshot's `Covers` reads entries; cut 1g's `CoversK` reads each key at its height or lower (`SplitCov`).
- The lead is read under the lesser of the feed's and the headers' tip (cut 1e): `run_exact`'s hypothesis, `stale_feed_only_unseen`'s bound and `safe_either_lag`'s headers' side read it so.
- `reorg_holds_until_headers` holds from any start, not only from cold; the test draws any start.
- The plan's test names were descriptions; each test here carries its theorem's name (`eff_depth_never_above_the_depth_or_a_lead` is `safe_either_lag`, `spendable_eff_never_passes_what_today_refuses` is `safety`, `cold_from_the_least_snapshot_is_safe` is `coldFrom_safe` and `least_enough`).
- Cut 1f's laws of the keyed split and cut 1g's bound, out host, snapshot conditions and page loop are new rows of the table: the properties a host's safety rests on.
- The Lean's guards name a word `handed` that the crate has no word for; the mirrors read the crate's words. The Lean compares a snapshot's tip hash with `==`; the crate compares it in either case; the draw's hashes are in lower case, where the two agree.

Not mirrored here: `Host.lean`'s hosts over a journal (`host_is_run`, `two_hosts`, `reachC_holds`, `no_silent_drop`, `reachC_safe` and the rest of its `Reach` and `ReachC` statements), the recheck after a gap, the impossibility of section 8 and the load of a page read: they quantify over the host's journals and page reads, which are the host's, and the crate holds no journal. `fold_coversK` from a snapshot other than the least is not drawn. The pair of `Snapshot.least` over a run, which the Lean leaves owed, is not a theorem and has no test.

## The `compile_fail` doc tests and their error codes

[SRC] Nine doc tests name an error code: `compile_fail,E0004` on `CheckError` (`src/evidence.rs`), on `Word`, `HostAction` and `Reask` (`src/state.rs`), and on `HintStatus` and `VerdictError` (`src/hints.rs`); `compile_fail,E0451` on `CheckedProof` (`src/evidence.rs`); `compile_fail,E0639` on `Params` (`src/state.rs`) and `Verdict` (`src/hints.rs`). On the stable toolchain such a block passes for any compile error, and its code is checked on nightly alone (the rustdoc book, "Error numbers for compile-fail doctests", among its unstable features), so each block pins that the code does not compile, and the reason it names is checked by reading it.

## The length rule as properties and goldens (GHSA-jjhc-7hvh-c3hm, BRC-237, 2026-11-28)

A transaction of exactly 64 bytes is never taken as proven by a merkle path (BRC-237's condition for an anchor; bsv-rs enforces it in its own verifier, its public advisories GHSA-jjhc-7hvh-c3hm and GHSA-3h6g-mj4h-rw57). The crate measures the transaction: `State::tx_len`, the two constructors of `Proof` and the doors that read a length. This section is the rule's randomized statements and its compact goldens; the tables and the witness are `tests/measure.rs` and `tests/proof_length.rs`.

[SRC] The stack: bsv-stack-lean at `901e9dfa` (`901e9dfaac42b5dafdf5d5f2c552933dc1c28cd4`), `docs/DECISIONS-2026-10-19.md` 32.13 for the rule's words. `lean/Tracker.lean` there holds no measured length (no `txLen` in any Lean file): every name in the table below is ahead of the Lean and a proposal, apart from `txLen`, whose name is ruled.

[X] Worktree `bsv-tracker-trk-64-3`, branch `lane/trk-64-3`, from beta with the measure (lane 1) and the constructors and doors (lane 2) landed. A tests-only change: no line of `src` moves. The test is `tests/length_properties.rs`: ten tests, 256 cases each from the explicit ChaCha seed with no failure persistence, as `tests/properties.rs`.

The draw: a subject (`Subject` in `tests/common/mod.rs`: a txid alone, or bytes of 63, 64, 65 or 191, born measured or born from its txid), held by a `Tracker` beside a mined bystander, and up to 59 acts among: its own proof built from its bytes, stated at its length, stated at a length drawn among 0, 63, 64, 65, 190 and 191, stated at a length that is not its own, or taken out of a record; a competitor's proof from its bytes, stated, or out of a record; the measure (`Tracker::track_bytes`); a restore (`Tracker::restore`) of the state's own version 2 bytes, of its version 1 bytes, of a row born apart from its txid and mined on a length that is not its own (through either version), of the state's bytes with the length field set by hand, or of a measured birth; and a host act, a hint, a chain event, a recheck and a verdict. Headers carry each proof's root, or cannot answer. Each statement is asked after every act.

| test | the theorem's proposed name | what is checked |
|---|---|---|
| `ambiguous_never_mined` | I1 `ambiguous_never_mined` | a state whose length reads 64 does not read `mined` or `stale` and holds no record, whatever the road (either constructor, a record's proof, a competitor's, the measure, a restore through either version, a hand-set field); a state that held a proof and is measured at 64 occurs (checked) |
| `txLen_once` | I2 `txLen_once` | a length once held is held after every later act, refusals and restores included |
| `txLen_only_by_bytes` | I3 `txLen_only_by_bytes` | the length moves only by the measure, by a proof built from the subject's bytes (to the count of those bytes), or by a restore of a row that carries a length (to that length) |
| `mined_read_a_length` | I4 `mined_read_a_length` | a proof that writes a fresh `mined` word read a length: on a measured state the stated length equals the measure; on an unmeasured state the length is absent after it exactly when it was stated; a record's proof never mines an unmeasured state (`Unmeasured`); a fresh `mined` word comes from a proof or a restore alone; both unmeasured roads occur (checked) |
| `mismatch_refused` | I5 `mismatch_refused` | a measured state offered a proof stated at another length answers `LengthMismatch { measured, offered }`, keeps its word and record and asks again (`Reask::ProofFailed`); measured at 64 it answers `AmbiguousLength` and is left whole |
| `competitor_needs_bytes` | I6 `competitor_needs_bytes` | a competitor's proof not built from its bytes is `Unmeasured`, the word and the record kept; one built from its bytes meets no length fault, and is taken by a state measured at 64 (checked): the competitor is judged by its own length |
| `measure_moves_no_word` | I7 `measure_moves_no_word` | the measure changes the length alone, except at 64 on an unmeasured state that held a proof: the fault road (the keeper's K4), where the call returns `AmbiguousLength` AND the record is dropped, a `mined` or `stale` word reads `unknown` with no mark and no re-ask, and any other word keeps its word and re-ask (occurs, checked); a state holding another length refuses the measure, `LengthMismatch`, left whole |
| `record_carries_no_length` | I8 `record_carries_no_length` | a record's proof, as built and as restored from the bytes, is refused `Unmeasured` by `Headers::check`, by `doubts::may_enter` and by an unmeasured state; a state measured at its own length takes it (occurs, checked), one measured at 64 answers `AmbiguousLength` |
| `restore_leaves_the_index_describing_the_held_state` | none (the tracker's indexes are the crate's own) | for every pair of a held state and a restored row (the row stepped apart, then through version 2 bytes, version 1 bytes, or a hand-set length field): after `Tracker::restore` the tracker's indexes describe the state it then holds, read through its public doors on a copy (the height a fork reaches it at, the header hash an invalidation reaches it by, whether a new tip reaches it); on `Ok` the replaced state is returned; on `AmbiguousLength` the row is held unsaid; on `LengthMismatch` nothing moved; the bystander's indexes do not move; each of the three roads occurs (checked) |
| `every_act_leaves_the_index_describing_the_state` | none | the same reading of the indexes after every act of the trace |

The generators of `tests/properties.rs` and `tests/compact.rs` draw the same subject, its own proof by either constructor at a length that agrees with it or not, and the measure at random places. The four properties of `tests/properties.rs` keep their names and statements; `mined_implies_checked_proof` also reads that a `mined` state is never measured at 64, `hint_changes_no_chain_word` that a hint moves no length, and `same_evidence_same_word` that two states fed the same evidence hold the same length. In `stale_iff_header_inactive` half of the mined words are tracked from their bytes and measured by their proof and some states are measured at 64, which take no proof. `compact_round_trip_over_256_random_states` reads the length back and reaches unmeasured states, states measured at 64 and measured `mined` states (checked); `every_proper_prefix_is_truncated_and_a_suffix_is_trailing` runs over the generator as well as its fixed state, so a prefix that ends inside the length field is asked.

Three goldens in `tests/compact_golden.rs`, each beside the bytes of a twin born from the same txid without its bytes and stepped alike, which differ in the last field alone:

| golden | the state | the length field |
|---|---|---|
| `measured_unknown` | `State::measured(&tx_bytes(7, 191))` | `01bf01` |
| `measured_at_64` | `State::measured(&tx_bytes(7, 64))`, built | `0140` (no proof beside it, so it is read) |
| `mined_measured_by_its_proof` | born from `txid_of(&tx_bytes(7, 191))`, mined by `proof_of` at height 10; its twin mined by the same path on a stated length | `01bf01`; the record carries no length, so the rest is the twin's |

The txids of the two byte strings were checked apart from the crate with python's hashlib (the double SHA-256 reversed): `b6e3a84f...c109` for 191 bytes and `7f6b1704...98b7` for 64.

The witness, BRC-237's `T64`, as lane 2 recorded it (`tests/proof_length.rs`, `brc237_t64_is_never_proven`). At its base `bd95b1e`, through the constructor that took a txid alone, before the constructors read a length:

```text
BASE WITNESS: len 64 txid 6444bf849ea4136a9608b60996cc7d552d65d94c7183ae4f71a678add2de1e02: step Ok(()), word mined Some(950008)
```

At its tip, `Proof::new(T64, path)` and `Proof::with_stated_len(txid, 64, path)` answer `Err(AmbiguousLength)`, and `State::measured(T64)` refuses a proof stated at 63 or 65 and stays whole:

```text
$ cargo test --locked --test proof_length -- --exact brc237_t64_is_never_proven
test brc237_t64_is_never_proven ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 8 filtered out; finished in 0.00s
```

[X] The run:

```text
$ cargo test --locked --test length_properties
running 10 tests
test ambiguous_never_mined ... ok
test competitor_needs_bytes ... ok
test every_act_leaves_the_index_describing_the_state ... ok
test measure_moves_no_word ... ok
test mined_read_a_length ... ok
test mismatch_refused ... ok
test record_carries_no_length ... ok
test restore_leaves_the_index_describing_the_held_state ... ok
test txLen_once ... ok
test txLen_only_by_bytes ... ok

test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.57s
```

In the full suite (`cargo test --locked`) the total is 210 passed, 0 failed, against 197 at the base: these ten and the three goldens.

[X] Thirteen faults planted in the arms of `src`, one at a time and reverted after (`git diff --stat -- src` empty at the end), each failing some of the tests (the full suite run each time):

| the fault | failed |
|---|---|
| the proof door of a state measured at 64 takes the proof | `ambiguous_never_mined` and the nine other properties; `stale_iff_header_inactive`; `a_state_measured_at_64_refuses_every_proof`, `measure_after_birth`, `the_proof_door_pairings`, `brc237_t64_is_never_proven` |
| `Proof::with_stated_len` takes a stated 64 | `constructors_by_length`, `brc237_t64_is_never_proven` |
| `Proof::new` takes 64 bytes | the ten properties; `mined_implies_checked_proof`, `compact_round_trip_over_256_random_states`, `constructors_by_length`, `brc237_t64_is_never_proven` |
| a measured state takes a proof stated at another length | `mismatch_refused`, `mined_read_a_length`, `the_proof_door_pairings`, `a_measured_state_against_a_stated_length_proof` |
| a proof built from bytes does not measure an unmeasured state | `mined_read_a_length`, `mined_measured_by_its_proof`, `the_proof_door_pairings` |
| the competitor door takes a stated proof | `competitor_needs_bytes`, `the_competitor_door` |
| the compact decoder reads a length of 64 beside a stored proof | `ambiguous_never_mined`, `tx_length_field` |
| a measure of 64 on a state that held a proof does not unsay it | the ten properties; `mined_implies_checked_proof`, `compact_round_trip_over_256_random_states`; `measure_after_birth`, `a_measure_of_64_on_a_tracked_mined_word_returns_the_fault_and_moves_the_indexes`, `a_mined_row_of_version_1_restores_unmeasured_and_stays_mined`, `restore_carries_the_held_measure` |
| `Tracker::restore` does not carry the held measure | `txLen_once`, `txLen_only_by_bytes`, `restore_leaves_the_index_describing_the_held_state`, `restore_carries_the_held_measure` |
| an unmeasured state takes a record's proof | `record_carries_no_length`, `mined_read_a_length`, `the_proof_door_pairings` |
| `Headers::check` takes a record's proof | `record_carries_no_length`, `the_doors_with_no_state` |
| `doubts::may_enter` takes a record's proof | `record_carries_no_length`, `the_doors_with_no_state` |
| `Tracker::restore` takes a row of another length | `txLen_once`, `restore_leaves_the_index_describing_the_held_state`, `restore_carries_the_held_measure` |

What no length rule closes, a transaction of any length posing one level below a real 64-byte leaf, is not a statement here and is not claimed by any test.

## The word `handed`'s tests of record (for #56, 2026-11-28)

The tenth word, `Word::Handed`, its list `State::handed_to`, its three acts and its re-ask landed in an earlier change; this section is their tests of record: the Lean's executable rows as a rows file with its replay, and its theorems as properties. A tests-only change: no line of `src` moves.

[SRC] The stack: bsv-stack-lean at `a7ef91de` (`a7ef91de104944e3b02c920a935e8549c19dcc89`), `lean/Tracker.lean` (blob `c2a6045a`), the section "The word `handed`" and the statements it names, and the namespace `Tracker.HandedRows`; `lean/Tracker/Scenarios.lean` asks nothing of the word. The file is the blob the plan of these lanes read, so nothing in it moved since.

[X] The rows of the word, counted at that commit: `HandedRows` holds 93 `#guard` lines; the 46 from the heading "The hand-over" through "The spend gate" are the word's (the count the plan gave: no difference), and the 47 after them, from "The competitor's proof goes on the record", are the record's and the door's, with the 5 of `Tracker.LeafRows`, which this file does not hold yet. `lean/Tracker.lean` holds 110 `#guard` lines in all.

**The rows file**, `tests/vectors/tracker/rows_of_record.json` (schema `bsv-tracker-rows/1`, sha256 `6c9169e2041ca60d437dbb239ea67d197b3dd970d25f218e3517b9e0f7fa4ff7`). One row, one `#guard`, in the source's order, its text verbatim in the row's `lean`; nothing invented. A row names the machine it runs under (all 46 under `step`, the machine without the recheck of `conflicted`: `State::step` under `Params::new(10, 1)`, the source's `P`), a start (`State.init "T"`), a trace of inputs each under named headers (`h0`, `hX`, `hT`, as the source defines them), and what the `#guard` asserts: the word, the list, the re-ask, the state's equality with another trace's, or the spend guard's answer (`doubts::spendable_eff` under `Doubts::cold` at the headers' tip). The tracked transaction "T" is a txid nobody has bytes for, so its proof is stated (the tests' `proof`); the competitor "X" is the bytes `tx_bytes(2, 191)` and its proof is built from them (the tests' `competitor`); a root a header names is the root of the file's proof that names it, and "root-Y" is a root no proof reduces to. The Lean's `mempoolPresent` carries no source; the crate's carries one, the hint's own.

**The replay**, `tests/tracker_rows.rs`, `rows_of_record_handed`. A row the crate's public items cannot spell would be listed by name with its reason and printed; none of the 46 is. The one row of the Lean known to be unspellable, `LeafRows`' competitor named "C" with another leaf's proof, is not among them.

```text
$ cargo test --locked --test tracker_rows -- --exact --nocapture rows_of_record_handed
running 1 test
rows_of_record_handed: 46 rows under step, 0 divergences, 0 not spelled
test rows_of_record_handed ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

The `vectors` job runs it by name and greps that line: its named passes go from 12 to 13.

**The properties**, `tests/handed_properties.rs`: 23 tests, each named for the Lean theorem it mirrors (one is the crate's own, named as such), 256 cases each from the explicit ChaCha seed with no failure persistence, as `tests/properties.rs`. Every state is reached by a random trace of up to 79 acts from the subject's birth (a txid alone, or bytes of 63, 64, 65 or 191, born measured or from its txid) over `step`, under an age threshold of 10: the three acts of the hand-over (to three instances, a discharge of one of them or of one never handed to, the end of a hold) at the trace's clock, every other host act, a tick at which the oldest hand-over is due, drawn often, every hint status from one of the instances, the subject's own proof by either constructor with and without its header, a competitor's proof from its bytes, both node verdicts, a reorg, a fork, a tip, a recheck with a moved root and with headers that cannot answer, and the measure. A statement of one act is asked of that act played on a copy of every state of the trace; a statement of one step, of every step; an invariant, of every state. Each statement's premise is met in some case (checked). The Lean's `buildWord`, `abandonWord`, `handWord`, `endHoldWord`, `oldestHandOver` and `Word.chainClaim` are mirrored in the test under their names.

| test | the Lean's theorem | what is checked |
|---|---|---|
| `handOver_writes_handed` | `handOver_writes_handed` (statement 7) | from `unknown` or `built`, a hand-over writes `handed` and the instance with its time is on the list |
| `handOver_renews` | `handOver_renews` | on `handed`, a hand-over keeps the word, the instance with its new time is on the list, once (a renewal in place occurs, checked) |
| `handOver_writes_no_other_word` | `handOver_writes_no_other_word` | from every other word, a hand-over leaves the word |
| `handOver_clears_reannounce` | `handOver_clears_reannounce` | on every word but `abandoned`, a hand-over clears a pending `reannounce`; a pending `reannounce` beside a word other than `handed` occurs (checked) |
| `abandoned_never_handed` | `abandoned_never_handed` (statement 11) | on `abandoned`, a hand-over leaves the same state |
| `abandon_refused_once_handed` | `abandon_refused_once_handed` (statement 6) | on `handed`, the abort leaves `handed` |
| `discharge_returns_built` | `discharge_returns_built` (statement 8) | on `handed` with one instance, its discharge writes `built` |
| `discharge_keeps_while_held` | `discharge_keeps_while_held` (statement 9) | on `handed` with another instance held, a discharge leaves `handed` |
| `discharge_spares_others` | `discharge_spares_others` | on every word but `handed`, a discharge leaves the same state |
| `endHold_ends` | `endHold_ends` | from `unknown`, `built` or `handed`, the end of a hold writes `abandoned` |
| `endHold_refused_after_take` | `endHold_refused_after_take` | from every other word, it leaves the same state |
| `handed_reannounces` | `handed_reannounces` (statement 4, corrected) | on `handed`, a tick at least one threshold after the oldest hand-over writes `reannounce` |
| `built_never_ages` | `built_never_ages` | on `built`, a tick at any time leaves the same state |
| `presence_from_handed` | `presence_from_handed` (statement 3) | on `handed`, a courier's presence writes `announced` and leaves the re-ask |
| `hint_never_lowers_handed` | `hint_never_lowers_handed` | on `handed`, after each of the ten hint statuses the word is `handed`, `announced` or `seen` |
| `hint_moves_only_hint_tier` | `hint_moves_only_hint_tier` | on every state, each hint leaves the word, raises `built` or `handed` to `announced`, or `built`, `handed` or `announced` to `seen` |
| `handed_only_by_handOver` | `handed_only_by_handOver` (statement 10, over `step`) | a step that writes a fresh `handed` was a hand-over (the measure included) |
| `handed_leaves` | `handed_leaves` | a step that leaves `handed` is a hint to `announced` or `seen`, a discharge to `built`, the end of a hold to `abandoned`, or evidence to a chain word; each of the four occurs (checked) |
| `handed_abandoned_only_by_endHold` | `handed_abandoned_only_by_endHold` | a step from `handed` to `abandoned` was the end of a hold |
| `handedNamed_run` | `handedNamed_run` (`HandedNamed`) | along every run, a `handed` word holds a non-empty list |
| `onHost_word` | `onHost_word` | on every state, each of nine host acts leaves the word or writes `buildWord`, `abandonWord`, `handWord` or `endHoldWord` of it, or returns `handed` to `built` |
| `onEvidence_word` | `onEvidence_word` | an evidence step leaves the word or writes a chain word |
| `handed_to_only_beside_handed` | none: the crate's own (the converse of `HandedNamed` the decoder refuses, the plan's K3) | along every run, a non-empty list stands beside `handed` or beside `conflicted`, which keeps it for its return (occurs, checked); over `step` alone |

The four properties of `tests/properties.rs` keep their names and statements over a trace whose host acts include the three of the hand-over: `hint_changes_no_chain_word` allows `built` or `handed` to `announced` or `seen`, and reads that a hint that moves the word empties the list and one that does not leaves it; `mined_implies_checked_proof` reads that a `mined` state holds no list. The generator of `tests/compact.rs` draws the three acts; `compact_round_trip_over_256_random_states` reads the list back and reaches `handed` states and `conflicted` states that keep a list (checked). The shared draw of the three acts is `hand_act` in `tests/common/mod.rs`.

**The goldens and the refusals**, `tests/compact_golden.rs`, each byte string spelled field by field, the length's byte (`00`) at the end:

| golden | the state | the bytes after the txid |
|---|---|---|
| `handed_to_one_with_reannounce` | a hand-over to "arc" at 5, a tick at 65 (the threshold 60) | `09 00 00 00 00 0107 01 03617263 05 00 00 00` |
| `handed_to_two_one_renewed` | "arc" at 5, "taal" at 6, "arc" at 9 | `09 00 00 00 00 00 02 03617263 09 047461616c 06 00 00 00` |
| `built_after_discharge` | a hand-over to "arc" and its discharge | `01 00 00 00 00 00 00 00 00 00`, the bytes of a state only ever built: a discharge leaves no trace |

`handed_refusals` pins each refusal as bytes beside the golden it departs from: word tag `9` and re-ask tag `7` under version 1 (`word tag`, `re-ask tag`), re-ask tag `8`, a `handed` word with no instance, an instance named twice, one instance beside word tags `0`, `1`, `2`, `3`, `5`, `8` and `6` with an empty reason, a count of competitors and a prior word that are not `0`, and the bytes without the length's byte (`Truncated`). `an_instance_beside_each_word_of_record` writes one instance into each of the ten states of record: refused beside every word but `conflicted`, where it restores and writes the same bytes. `tests/scenarios.rs` adds W4, `abort_during_a_post_in_flight_is_refused`, with the trace before the hand-over kept beside it.

[X] Sixteen faults planted in the arms of `src` the word added, one at a time and reverted after (`git diff --stat -- src` empty at the end), the full suite run each time; each fails some of this change's tests (the `handed_arm_*` and `version_2_refusals` names are the earlier change's):

| the fault | failed |
|---|---|
| a hand-over on `abandoned` writes `handed` | `abandoned_never_handed`, `handOver_writes_no_other_word`, `onHost_word`, `rows_of_record_handed`; `handed_arm_hand_over_leaves_abandoned_whole_and_writes_no_other_word` |
| the discharge of the last instance keeps `handed` | `built_after_discharge`, `discharge_returns_built`, `handedNamed_run`, `handed_leaves`, `handed_reannounces`, `rows_of_record_handed`; `handed_arm_discharge_keeps_while_held_then_returns_built` |
| a hint that moves the word keeps the list | `abort_during_a_post_in_flight_is_refused`, `handed_to_only_beside_handed`, `hint_changes_no_chain_word`, `rows_of_record_handed`; two `handed_arm_*` |
| the re-announce due one tick late | `handed_reannounces`, `handed_refusals`, `handed_to_one_with_reannounce`, `rows_of_record_handed`; two `handed_arm_*`, `version_2_refusals` |
| the end of a hold ends an `announced` word | `endHold_refused_after_take`, `onHost_word`, `rows_of_record_handed`; `handed_arm_abandon_refused_end_hold_ends` |
| a renewal appends a named instance again | `handOver_renews`, `handed_refusals`, `handed_to_two_one_renewed`, `rows_of_record_handed`; `handed_arm_hand_over_renews_in_place` |
| a hand-over on another word keeps a pending `reannounce` | `handOver_clears_reannounce`; `handed_arm_hand_over_leaves_abandoned_whole_and_writes_no_other_word` |
| a proof that writes `mined` keeps the list | `compact_round_trip_over_256_random_states`, `handed_to_only_beside_handed`, `mined_implies_checked_proof`, `rows_of_record_handed`; `handed_arm_evidence_leaves_and_the_list_follows` |
| a node's `rejected` keeps the list | `compact_round_trip_over_256_random_states`, `handed_to_only_beside_handed`, `rows_of_record_handed`; `handed_arm_evidence_leaves_and_the_list_follows` |
| the abort allowed on `handed` | `abandon_refused_once_handed`, `abort_during_a_post_in_flight_is_refused`, `handed_abandoned_only_by_endHold`, `handed_leaves`, `handed_to_only_beside_handed`, `rows_of_record_handed`; `handed_arm_abandon_refused_end_hold_ends` |
| a sighting leaves `handed` where it is | `rows_of_record_handed`; `handed_arm_hints_raise_and_never_lower` |
| the decoder reads a `handed` word with no instance | `handed_refusals`; `version_2_refusals` |
| the decoder reads an instance named twice | `handed_refusals`; `version_2_refusals` |
| the decoder reads instances beside any word | `an_instance_beside_each_word_of_record`, `handed_refusals`; `version_2_refusals` |
| a competitor's proof empties the list | `rows_of_record_handed`; `handed_arm_evidence_leaves_and_the_list_follows` |
| the doubts' guard refuses `handed` under a rule that names it | `rows_of_record_handed` |

At the opening run the seventh fault was caught by the earlier change's example alone: the trace reached a pending `reannounce` beside another word than `handed` in no case. The draw now ticks at the due time five codes in thirty, and `handOver_clears_reannounce` checks that premise is met; it fails on that fault.

Not mirrored here, each a host's: the wallet's statements over the word (`lean/Wallet/Handed.lean`, `TakenOnlyHanded`), the merge rank of `handed`, the held answer `heldAnswer .handed`, the refusal of the end of a hold for an action of the host's own (the crate cannot see an origin), and the gate vectors' rows that name `handed`. The rows and the statements of the recheck of `conflicted` (`stepRecheck`, `handed_written_cases`, `returnHanded`) are not in this section.

## A restored version 1 `conflicted` row under the door (for #47, 2026-11-28)

[SRC] bsv-stack-lean `lean/Tracker.lean` at `9a727a64` (`9a727a64653b602377b6c3acad543e6997544bfb`): a `State` stored before the record existed reads with `rivals := []` and `prior := none`, and `recheckConflict` leaves a `conflicted` word with no record as it is. `onCompetitor` and `onVerdict` join such a word with `keptRivals`, which keeps the record as it was: the word then lists the stored competitors and the record holds the joined one alone, so the stored ones do not stand once the joined one's root is gone. The crate names them instead, and builds ahead of the Lean there.

[X] `cargo test --locked`, each answer at the pull request's base before the cure and after it:

| test | what is checked | before | after |
|---|---|---|---|
| `a_version_1_conflicted_row_keeps_its_competitors_under_the_door` `[AHEAD OF THE LEAN]` | the published `conflicted` row of record (`tests/compact_golden.rs`'s `VERSION_1`), the door on, a checked competitor Z joins, a reorg removes Z's root: the word stays `conflicted` on the row's two competitors, Z marked gone on the record, no `Reask::CompetitorGone`; a later reorg, a recheck and a tip leave it | red: the word read `unknown` with `CompetitorGone` | green |
| `a_version_1_conflicted_row_is_latched_with_the_door_off` | the same row and join with the door off: the reorg leaves the state whole | green | green |
| `a_version_1_conflicted_row_nothing_joins_never_leaves_and_writes_back_whole` | the row restored and never joined, the door on, two reorgs, a recheck and a tip: the state as restored, its record empty, and its bytes the version 1 row with the opening byte `02` and four empty fields, spelled as a literal | green | green |
| `a_conflicted_word_and_its_record_name_the_same_competitors` (`tests/compact.rs`) `[AHEAD OF THE LEAN]` | over the round trip's generator (256 cases), every other case born a restored version 1 row on `hash(9)`, each step under the door or the latch: after every step a `conflicted` word's ids and its record's standing ids are one set unless the record is empty, an empty record stands beside the row's own word alone, and a restored row returns only from a later conflict begun after the subject's own proof ended the row's | red | green: 129 restored rows, 46 joins on a restored row, 1 return of a later conflict |

## The recheck of `conflicted`'s tests of record (for #47, 2026-11-29)

The record of a conflict, the prior word and the door behind `Params::recheck_conflicted` landed in an earlier change; this section is their tests of record: the Lean's executable rows of both machines in the rows file with their replay, and the theorems of the section "The recheck of `conflicted`" as properties. The crate is one machine with a mode (the keeper's ruling, on the condition that its tests run the Lean's rows of both machines): the replay runs each row under the machine its source runs it in.

[SRC] The stack: bsv-stack-lean at `a7ef91de` (`a7ef91de104944e3b02c920a935e8549c19dcc89`), `lean/Tracker.lean` (blob `c2a6045a`), the namespaces `Tracker.HandedRows` and `Tracker.LeafRows` and the section "The recheck of `conflicted`". Its `main` on this host's clone is the same commit, read without a fetch: `onCompetitor` and `onVerdict` still keep the record of a restored version 1 row as it was, so the crate's named join stays `[AHEAD OF THE LEAN]`.

[X] The rows, counted at that commit with `grep -c '^#guard'`: 110 in the file; `HandedRows` 93, of which the 47 from "The competitor's proof goes on the record" to the namespace's end are the record's and the door's (the plan's 47); `LeafRows` 5. 52 rows of the Lean, against the plan's 52 (which counted 47, 4 of `LeafRows` and 1 of the crate's own): all 52 are transcribed, one of them is not spelled, and the crate's own row comes beside them, 53 in all.

**The rows file**, `tests/vectors/tracker/rows_of_record.json` (sha256 `0e8f13056b9fd5dfd0785f870c0347f1565a918176216f87313c6ec9fec2d3e1`). Each row names its group (`handed`, `recheck`, `leaf`, `crate`) and the machine it runs under (`step`, the latch, `State::step` under `Params::new(10, 1)`; `recheck`, the door, the same with `with_recheck_conflicted(true)`), and each input of a new row's trace the machine the source passes it through: the source's `runH` and `run P` are `step`, its `runR` is `recheck`. The `LeafRows` rows run under `⟨0, 1⟩` (`params: P0`). The headers are the source's (`h0`, `hX`, `hY`, `hT`, `hXZ`, `hYZ`, `hA`, `hA'`, `hB`), a block's hash is its name's bytes read as a number, and `root-B`, `LeafRows`' block holding T and X, is the root of two proofs that name each other as their sibling. The competitors are bytes (`X`, `Z`; `V` is named by a verdict alone) and their proofs are built from them. The new asserts read the prior word, the mark, the record (each competitor's txid, its checked proof's height, root, leaf and header), the marks in order, the evidence of another trace's state, the Lean's `view` (`word.chain()`, `evidence()`, `suspect()`) against another's, and `conflictReads` as the header reads of one recheck under the door, counted. The Lean's machine answers no error; the crate's error beside a state is printed and the row judges the state (a row of the word's 46 names none, and an error there is a divergence).

| group | rows | under `recheck` | under `step` |
|---|---|---|---|
| `handed` | 46 | | 46 |
| `recheck` | 47 | 45 | 2 (`returned.5`, the latch's reorg on `conflictedT`; `other_words.1`, `staleT` built by `run P`) |
| `leaf` | 5 | | 5 (`leaf.4` not spelled) |
| `crate` | 1 | | 1 (`self_competitor_refused`) |

Not spelled, by name: `leaf.4`, a competitor named "C" offered X's proof. `Evidence::Competitor(Proof)` names the competitor by its proof's own txid, so a proof of another leaf cannot be offered for C.

**The replay**, `tests/tracker_rows.rs`. `rows_of_record_handed` is as before. `rows_of_record_recheck` runs the 53 rows each under its own machine, then every row of the latch in the file (54: the word's 46, the two of the door's group, the leaf rows and the crate's) a second time with the flag on wherever the Lean's `stepRecheck_eq_step` states the two machines agree: its premise, that a step meets a word that is not `conflicted` or an input that is neither a chain event nor a recheck, is read at every step of the row's trace and of a trace it compares with; a row where it fails is printed as not covered and not judged, since no theorem states the machines agree there. No row starts from a state stored before the record existed (every row starts at `State.init "T"`), so no row is one the crate answers ahead of the Lean by its named join: the count is 0.

```text
$ cargo test --locked --test tracker_rows -- --exact --nocapture rows_of_record_handed rows_of_record_recheck
rows_of_record_handed: 46 rows under step, 0 divergences, 0 not spelled
not spelled: leaf.4: a competitor named C offered X's proof: the crate names a competitor by its proof's own txid (Evidence::Competitor(Proof)), so a proof of another leaf cannot be offered for C
the crate's error beside the state: fail_closed.1: the step ["reorg",100,1,["B100"],"B101b"] answered Unavailable(100)
the crate's error beside the state: leaf.1: the step ["proof",100,"root-B","X"] answered TxidMismatch
the crate's error beside the state: self_competitor_refused: the step ["competitor","T",101,"root-T","T"] answered TxidMismatch
rows_of_record_recheck: 53 rows, 45 under recheck and 8 under step, 0 divergences, 1 not spelled, 0 ahead of the Lean
not covered by stepRecheck_eq_step: returned.5: a conflicted word meets ["reorg",100,1,["B100"],"B101b"]
rows_of_record_latch_through_the_door: 52 of 54 rows of the latch covered by stepRecheck_eq_step and replayed under recheck, 1 not covered, 0 divergences, 1 not spelled
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

(Lines of the same kind for `fail_closed.2` to `.4` and `leaf.2` are left out above.) The `vectors` job runs both by name and greps the three count lines: its named passes go from 13 to 14.

**The properties**, `tests/recheck_properties.rs`: 26 tests, 23 named for the Lean theorems they mirror and 3 of the crate's own, 256 cases each from the explicit ChaCha seed with no failure persistence. Every trace of up to 59 acts runs from the subject's birth under both machines: every host act and the three of the hand-over, every hint status, the subject's own proof by either constructor with and without its header, the proofs of two competitors (`tx_bytes(2, 191)`, `tx_bytes(3, 191)`) built from their bytes with and without their header, both verdicts (a `conflicted` one naming one of the two or a competitor no proof is offered for), the competitors' roots moved, dropped and put back, reorgs, forks, tips, splits, resolved splits, invalidations, rechecks under headers that answer, have no header and fault, and the measure. An act's statement is asked of it played on a copy of every state under the trace's headers, the same with every root moved, and headers that answer nothing. Each premise is met in some case (checked). The Lean's `rootGone`, `unanswered`, `rivalAtOrAbove` and `leaveWord` are mirrored in the test under their names.

| test | the Lean's theorem | what is checked |
|---|---|---|
| `step_conflicted_latched` | `step_conflicted_latched` | over the latch, every chain event and recheck leaves a `conflicted` state as it is |
| `stepRecheck_eq_step` | `stepRecheck_eq_step` | on every step its premise covers, the two machines give the same state and answer (a `conflicted` word meeting another input occurs) |
| `recheckConflict_spares_others` | `recheckConflict_spares_others`, by the crate's road (`stepRecheck_of_not_conflicted`) | off `conflicted`, the door's chain rows and recheck are the latch's |
| `recheckConflict_leaves_iff` | `recheckConflict_leaves_iff` | a recheck returns exactly when the record is not empty and each competitor is gone or its root is gone (both sides occur) |
| `conflict_leaves_to_prior` | `conflict_leaves_to_prior` | a return writes `leaveWord prior`, `CompetitorGone` of the word's competitors, the mark cleared, the evidence and the record's length kept |
| `conflict_no_header_fails_closed` | `conflict_no_header_fails_closed` | an unanswered competitor keeps `conflicted`, `Reask::Recheck`, the mark as it was, and a fault |
| `verdict_named_never_leaves` | `verdict_named_never_leaves` | a standing named competitor keeps `conflicted` under every recheck and chain row |
| `rootGone_iff` | `rootGone_iff`, `markGone_gone` | a recheck marks a competitor gone exactly when it was or a header at its height has another root; order, txids and proofs kept |
| `rootGone_iff_competitor_stale` | `rootGone_iff_competitor_stale` | the competitor's own state, `mined` on the record's proof, reads `stale` at a recheck exactly when ours marks it gone (both occur) |
| `conflict_reorg_exact` | `conflict_reorg_exact` | a reorg at each fork height 0 to 7 returns exactly when a standing competitor with a proof is at or above it and all are gone |
| `conflict_reorg_spares_below` | `conflict_reorg_spares_below` | a reorg above every standing competitor leaves the state as it is |
| `conflict_tip_unmarked` | `conflict_tip_unmarked` | a tip on an unmarked `conflicted` word leaves it as it is |
| `onChainConflict_keeps` | `onChainConflict_keeps` | the feed on `conflicted` keeps the evidence, the txid and the measure |
| `conflicted_exits` | `conflicted_exits` | a door step leaving `conflicted` is the own proof (to `mined` at its height), `rejected`, or a return to `leaveWord prior` with all gone (each occurs) |
| `hint_never_moves_conflicted` | `hint_never_moves_conflicted` | no hint status moves a `conflicted` word |
| `handed_written_cases` | `handed_written_cases` | a door step writes a fresh `handed` by a hand-over or by a return from `conflicted` with prior `handed`, with its list (both occur) |
| `evidenced_runRecheck` | `evidenced_runRecheck` | along the door, a `mined` word holds a checked proof at its height whose header carries its root |
| `mined_rests_on_its_leaf` | `mined_rests_on_its_leaf` | along the door from the birth, a `mined` word's proof is of the tracked txid |
| `competitor_is_another` | `competitor_is_another` | in either machine, a competitor's proof of the tracked txid is `TxidMismatch`, the state as it was but `ProofFailed` at its height |
| `returned_then_mined` | `returned_then_mined` | from every state of the door, the own proof under a header carrying it writes `mined` at its height; the crate's length rule beside it (no subject of 64 bytes, no stated lie) |
| `conflictReads_le` | `conflictReads_le` | a recheck of `conflicted` reads one header a standing competitor with a proof, no more than the record holds; a tip on an unmarked word reads none |
| `reorg_touches_only_the_recheck_sets` | `reorg_touches_only_the_recheck_sets` | over `Tracker::on_chain` with the door and up to seven tracked states, a reorg leaves untouched every state neither selection names |
| `conflictReask_only` | `conflictReask_only`, `conflictReask_bounded` | the reorg's updates are exactly the `mined` at or above and the `conflicted` with a standing competitor at or above, each once, no more than tracked |
| `a_competitors_length_is_its_own` | none: the crate's own (the length rule's K4 scope, ahead of the Lean) | a competitor's step never moves the tracked measure, 64 included; a checked competitor enters the record at its own 191 |
| `no_run_lists_an_id_whose_only_entry_is_gone` | none: the crate's own (the decoder's third shape, left as it is) | along every run from the birth, every id of a `conflicted` list stands on a non-empty record |
| `conflicted_from_handed_keeps_its_list` | none: the crate's own (the ground of the decoder's refusal below) | along every run of either machine, `conflicted` with prior `handed` holds a non-empty list |

The plan named 22 properties, counting `conflictReask_only` with `conflictReask_bounded` and leaving `conflictReads_le` beside them; here they are 23 and the bounded statement rides `conflictReask_only`.

**Over the latch alone**: `same_evidence_same_word` (`tests/properties.rs`) runs over the latch alone, since theorem (iv) is a statement of `step` and the Lean's `sameViewOtherRecord` shows equal views part over the door: two hosts agree on the word under the door only where they hold the same record of the conflict. Its three companions run each trace under both machines, with the two competitors; `tests/compact.rs`'s generator runs each step under either machine; `tests/scenarios.rs` runs the three scenarios of record under both and compares the states step by step.

**The goldens and the refusals**, `tests/compact_golden.rs`, on the layout the record rides at version 2 (no prerelease reads version 2 yet, so no version 3), each spelled from field pieces:

| golden | the state | the record and the fields beside it |
|---|---|---|
| `conflicted_with_a_checked_competitor` | built, an acceptance from "arc", X's proof at 10 | `01`, X's id, its length `01 bf01`, its checked proof, `00`; prior `01 02`; the tracked transaction's field `00` |
| `conflicted_from_handed` | measured at 65 bytes, handed to "arc" at 5, X's proof | the instance `01 03617263 05` kept; X at `01 bf01`; prior `01 09`; the tracked field `01 41` |
| `conflicted_named_by_a_node` | built, a verdict naming X | X's id, `00 00 00` (no length, no proof, standing); prior `01 01` |
| `returned_with_the_record_marked` | `conflicted_with_a_checked_competitor`'s state, X's root moved, the reorg at 10 under the door | word `02`; re-ask `01 08 01` and X's id; X at `01 bf01` marked `01`; prior `01 02` |

`record_refusals`: a checked proof with no length, a competitor's length of 64, a prior word `mined` and one `conflicted`, a length beside no proof, a named competitor marked gone, a competitor that is the tracked transaction, one whose proof is another's, and `conflicted` from `handed` with no instance; and the record with no prior word read back whole. `a_record_with_no_prior_word_is_written_by_a_run_and_restores`: the published version 1 `conflicted` row, a competitor joined, its bytes restored equal.

**Issue 57's rows of the earlier change.** The decoder now refuses `conflicted` whose prior word is `handed` with no instance (`Malformed("conflicted from handed with no instance")`), whose return would give `handed` with none; `conflicted_from_handed_keeps_its_list` says no run writes it. A record with no prior word is read, pinned by the run above. A list naming an id whose only entry is gone is left to the decoder as it is, and `no_run_lists_an_id_whose_only_entry_is_gone` says no run writes it. The property `a_conflicted_word_and_its_record_name_the_same_competitors` read its flag from the same step it checked; it now reads the row's conflict before the step, asserts a return of a later conflict occurs, and fails when the named join is removed (below). The named join and the door's selection keep their ids in a set; behaviour unchanged.

[X] Eight faults planted in the arms the door added, one at a time and reverted after (`git diff origin/beta -- src` at the end holds the two source changes above alone), the full suite run each time; each fails some of this change's tests:

| the fault | this change's tests that failed | others |
|---|---|---|
| the return when one competitor still stands (`standing.len() <= 1`) | `conflict_no_header_fails_closed`, `conflict_reorg_exact`, `conflicted_exits`, `recheckConflict_leaves_iff`, `verdict_named_never_leaves`, `rows_of_record_recheck`, `a_conflicted_word_and_its_record_name_the_same_competitors` | five of the earlier change |
| the prior word read without the cap of `seen` | `conflict_leaves_to_prior`, `rows_of_record_recheck` | two |
| the self refusal removed | `competitor_is_another` | one |
| a verdict-named competitor marked gone at a recheck | `conflict_reorg_exact`, `conflicted_exits`, `recheckConflict_leaves_iff`, `rootGone_iff`, `verdict_named_never_leaves`, `rows_of_record_recheck`, `a_conflicted_word_and_its_record_name_the_same_competitors`, `compact_round_trip_over_256_random_states`, `every_proper_prefix_is_truncated_and_a_suffix_is_trailing` | four |
| the record dropped on a hint | `hint_changes_no_chain_word`, `no_run_lists_an_id_whose_only_entry_is_gone`, `a_conflicted_word_and_its_record_name_the_same_competitors` | none |
| the named join removed | `a_conflicted_word_and_its_record_name_the_same_competitors` | one |
| the decoder's new refusal removed | `record_refusals` | none |
| a competitor's length read as the tracked transaction's measure | `a_competitors_length_is_its_own`, `conflicted_from_handed`, `compact_round_trip_over_256_random_states`, `every_proper_prefix_is_truncated_and_a_suffix_is_trailing` | eleven of the length rule's |

The self refusal removed is caught by a property and not by the row `self_competitor_refused`: the tracked transaction of the file has no bytes, so its proof offered as a competitor's is refused by the length rule as well (`Unmeasured`, with the same re-ask), and the row, which judges the state, cannot tell the two refusals apart.

Not mirrored here, each a host's: the wallet over the door (`settleR`, `relock`, `ReturnSettles`, `returnBreaksFree`), the current depth of a kept competitor's proof against the tip (for the keeper to rule), and theorem (iv) over the door, which the Lean does not state.

## The take's door, a verdict's own id and the pace (2026-12-24)

[SRC] bsv-stack-lean at `d97c7b2d2b2fe3035f2bdec086ac197969b03fa3`, `lean/Tracker.lean` (blob `2e9fd159fd0de8e40c889edf4d7a374d7db78d36`). `Params::recheck_conflicted` in the sections above is `Params::doors` since this change.

**The rows file** (sha256 `7ab5ce6216799924e56686b11ebdac9c0579cd00ba0dc30421588ea6dad79880`) gains two groups after the 99 rows it held, which are byte for byte as they were: `take`, 25 rows from the 20 `#guard` lines of the door (the guard of the mark is six conjuncts, one row each), and `subject`, 4 rows of `subjectAndAnother`. Three expectations are new: `hints`, `last_hint_at`, `retaken`. `tests/tracker_rows.rs` holds the file to that sha256 and the rows it ran, as written and through the doors, to the file's own counts and names the rows it does not spell (`leaf.4`) or that `stepRecheck_eq_step` does not cover (`w4_abort_during_a_post.3`, `returned.5`, `endedThenPresentedAgain.11`); the theorem's premise now leaves out a take on an `abandoned` word.

**The properties**, 256 cases each under both machines, in `tests/recheck_properties.rs`. Each was run against the source with one arm changed, and failed:

| test | the change it fails under |
|---|---|
| `take_recovers_abandoned` | the arm removed; the latch hears it too; a claimed block counted a take; a courier's presence not counted one |
| `take_records_as_a_hint` | the word written with no hint on the record; the pending re-ask cleared; the record of a conflict cleared |
| `take_recovers_no_other_dead_word` | `rejected` heard; `conflicted` heard |
| `hand_over_never_recovers` | a hand-over raises `abandoned`; a hand-over clears its re-ask |
| `take_recovers_once` | `EndHold` ends `announced`; `Abandon` ends `seen` |
| `retaken_only_by_the_door` | any raise writes the mark; the door does not write it; a later conflict clears it |
| `never_its_own_competitor` | the verdict written whole; the id compared in one case only |
| `conflict_verdict_still_writes` | an empty list writes nothing |
| `conflict_verdict_of_the_subject_alone` | a verdict of the subject alone writes nothing |

`a_conflict_that_names_nobody_returns_when_the_one_that_joined_is_gone` (`tests/compact_golden.rs`) pins the limit of a verdict that names nobody: it stands alone under a reorganisation and a recheck; a competitor's checked proof joins and its block is reorganised away; the word returns to `announced`, or to `unknown` from a version 1 row, with `retaken` false; the same road from a verdict that names another stays `conflicted`.

Two of the crate's own fail the same way: `a_conflicted_row_that_lists_itself_is_read_without_itself` (the stored list read whole) and `the_named_join_never_names_the_tracked_transaction` (a unit test of `src/state.rs`: the reader and the verdict's door keep that arm out of any public road).

**The compact form**, `tests/compact_golden.rs`. The version 2 goldens of 0.9.0-beta.11 stand unmoved as rows that restore; version 3 is checked as their relation (the opening byte `03`, one byte `00` at the end) and spelled whole for a retaken state and a fresh one. Every prefix, one byte too many, a mark that is no flag and version 4 are refused. A mined state whose path holds a duplicate leaf, a coinbase's one leaf and three levels each restores to the state that wrote it.

**The pace**, `tests/pace_rows.rs`: the copy's sha256, its 53 rows through `pace::next_act`, its defaults, and a wait under one second refused.

## The age clock, the re-asks that post and the un-saying of a `seen` (2026-12-28)

[SRC] bsv-stack-lean at `66c54151a80203f901633b30b0589bdc25e9254c`, `lean/Tracker.lean` (blob `6d424040`). `docs/SPEC.md`, "The age clock and the one slot", is the table of what each item answers.

**The rows file** (sha256 `d855977022c78f3c73490d0139bd5603b2af09b92c1e135457ff6a793f3e88aa`) gains one group after the 128 rows it held, which are as they were in every field: `clock`, the 77 `#guard` lines of `Tracker.HandedRows` from "The age clock (#272)" through the row `conflictedA`. No expected value of an older row moved. A row of the group may start from `merged.<word>`, a word and nothing else, which the replay reads from its compact bytes. Of the group, 27 rows run under the latch and 50 under the machine with the doors; the 27 run through the doors as well.

**The pace's rows** (sha256 `4fa61e93495f935c64eb8488fccbeceace072bccd00f16873951e2bd6f403a0e`): the same 53 rows with the same answers. The words of two rows (`taken-no-push-block-0`, `taken-pushed-received`), of one field and the file's date, record and pins moved.

**The scenario** `reorg_announced_nobody_hears_go_server_ts_client_shape` (`tests/scenarios.rs`), rows 11 and 12: a `stale` word that meets a spend attempt reads the pending hint's re-ask, where it read `spend`.

**Three passes a host makes**, `tests/age_clock.rs`, each red on the code before this change: a named competitor and the age ask are both owed; a return from a conflict asks again and posts nothing; a spend attempt leaves the pending re-ask.

**The compact form**, `tests/compact_golden.rs`. The version 2 goldens stand unmoved, version 3 is checked as their relation and as rows that restore, and version 4 as the relation of that (the opening byte `04`, one byte `00` at the end), spelled whole for a state whose `seen` was un-said at 100. Twelve rows the machine of 0.9.0 wrote are pinned as bytes with the word, the clock and the re-ask each reads back to. A stored `age` or `reannounce` beside a word it is not owed on is dropped from a row of versions 1, 2, 3 and 4. A return from a conflict stored with its old clock, under version 2 and 3, loads with none and waits one threshold from its first tick (`a_return_stored_by_an_earlier_release_waits_from_its_first_tick`, red before the load emptied it). The same return that a 0.9.0 tick past the threshold left holding `age` loads with no clock, keeps the `age` and refuses the replacement (`a_return_stored_with_its_age_keeps_it_and_starts_no_clock`, a fence: green on `18086dba`, never seen red). A clock beside no record, beside a standing competitor and in a version 4 row is kept (`a_stored_clock_of_no_return_is_kept`).

**The properties**, 256 cases each, in `tests/recheck_properties.rs`: `ageOnly_runRecheck`, `reannounceOnly_runRecheck`, `unmovedWordFallsDue`, `return_empties_clock`, `unsaidAt_only_by_unsaying`, `replacement_refused_and_kept`.

**The height a `Reask::Reorg` names** is the word's own, as `recheck` writes it (line 587): `a_reorg_from_below_re_asks_at_the_words_own_height` (`tests/reorg_by_root.rs`; mined at 105, a reorganization from 100) read 100 before the change. No row of record moved: the two that hold the number, `staleU.2` and `staleU.4`, have the word and the fork both at 101. A number 0.9.0 stored is read as stored (`a_stored_reorg_reads_the_number_it_holds`).

[X] Sixteen faults planted in `src/state.rs`, one at a time and reverted after, the full suite run each time:

| the fault | the tests that failed |
|---|---|
| the clock moved by every hint | `a_couriers_mempool_presence_announces_a_built_word_and_writes_no_chain_word`, `a_hint_on_a_word_it_does_not_move_starts_no_clock`, `a_hint_that_moves_nothing_restarts_nothing`, `a_hint_that_moves_the_word_starts_the_clock` and 14 more |
| a tick starts no clock | `a_return_from_a_conflict_is_no_reason_to_replace`, `a_seen_word_nobody_unsaid_is_refused_at_every_moment`, `a_tick_starts_an_empty_clock_and_schedules_nothing_then`, `a_word_with_no_clock_is_shut_until_a_tick_and_one_threshold` and 3 more |
| the tick that starts the clock also asks | `a_tick_starts_an_empty_clock_and_schedules_nothing_then`, `return_empties_clock`, `rows_of_record_recheck`, `witness_2_a_return_from_a_conflict_asks_again_and_posts_nothing` |
| a return keeps the clock | `a_return_from_a_conflict_is_no_reason_to_replace`, `a_tick_starts_an_empty_clock_and_schedules_nothing_then`, `return_empties_clock`, `returned_with_the_record_marked` and 2 more |
| a pending `Age` outlives the evidence | `ageOnly_runRecheck`, `evidence_that_ends_a_payment_clears_the_reasks_that_post`, `rows_of_record_recheck` |
| a pending `Reannounce` outlives the evidence | `evidence_that_ends_a_payment_clears_the_reasks_that_post`, `handOver_clears_reannounce`, `reannounceOnly_runRecheck`, `rows_of_record_recheck` |
| a take keeps a pending `Reannounce` | `a_take_and_the_last_discharge_clear_a_reannounce`, `handOver_clears_reannounce`, `handed_arm_hand_over_leaves_abandoned_whole_and_writes_no_other_word`, `presence_from_handed` and 2 more |
| the last discharge keeps it | `a_take_and_the_last_discharge_clear_a_reannounce`, `reannounceOnly_runRecheck`, `rows_of_record_recheck` |
| a spend attempt asks on `stale` too | `a_spend_attempt_writes_spend_on_mined_and_conflicted_alone`, `reorg_announced_nobody_hears_go_server_ts_client_shape`, `rows_of_record_recheck` |
| a spend attempt asks on `mined` alone | `a_spend_attempt_writes_spend_on_mined_and_conflicted_alone`, `rows_of_record_recheck` |
| every hint that is no `seen` writes the un-saying | `a_return_from_a_conflict_is_no_reason_to_replace`, `a_seen_word_nobody_unsaid_is_refused_at_every_moment`, `after_the_last_seen_is_unsaid_it_waits_one_threshold`, `an_announced_word_is_open_one_threshold_after_it_moved` and 11 more |
| the guard passes a `seen` word nobody un-said | `a_seen_word_nobody_unsaid_is_refused_at_every_moment`, `unsaid_at_at_version_4` |
| the guard waits for no un-saying | `a_seen_word_nobody_unsaid_is_refused_at_every_moment`, `after_the_last_seen_is_unsaid_it_waits_one_threshold` |
| the guard reads no newest word | `after_the_last_seen_is_unsaid_it_waits_one_threshold`, `replacement_refused_and_kept` |
| a load keeps a stored `Age` | `a_row_of_0_9_0_reads_back_to_its_word`, `a_stored_reask_that_posts_is_dropped_beside_another_word` |
| a load keeps a stored `Reannounce` | `a_row_of_0_9_0_reads_back_to_its_word`, `a_stored_reask_that_posts_is_dropped_beside_another_word` |
