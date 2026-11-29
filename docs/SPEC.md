# Mapping to the executable charter

[SRC] All Lean citations on this page refer to `bsv-stack-lean@f95520fcd85e066ec341faffa9dd8f1f8f35a37e lean/Tracker.lean`, apart from the section "The length of a transaction", which names its own commit. The charter is `docs/charters/tracker.md` at the same pin. The Rust projection is an implementation under test, not a new node rule.

| definition | Rust surface | reading |
|---|---|---|
| `State.init` | `State::new` | private state prevents direct writes |
| `hintWord`, `agrees`, `onHint`, lines 252, 259, 270 | `State::on_hint` | three upward hint moves, newest received hint, agreeing hint keeps pending trigger |
| `onHost`, line 295 | `State::on_host` | build and abandon only in the host tier; spend and age produce triggers |
| `onProof`, line 306 | `State::on_proof`, `Headers::check` | reduce a real SDK path, bind the txid, match the active header, keep it |
| `onCompetitor`, line 320 | `State::on_competitor` | the host identifies a competing input spend; a mined word stands and re-asks |
| `recheck`, line 334 | `State::recheck` | matching root clears suspect and the completed trigger, mismatch makes stale, unavailable keeps word |
| `onReorg`, `onFork`, lines 346, 353 | `State::on_chain` | at-or-above comparison bounds the words; a reorg or an invalidation runs `recheck`, stale only when the stored root is not the active header's root (ruling (5), 2026-10-20 19:4xZ) |
| `onInvalidated`, line 361 | `State::on_chain` | match the checked header hash; keep the old evidence |
| `onChain`, line 370 | `State::on_chain`, `Tracker::on_chain` | tip touches suspect only; frozen and tipAge move no word |
| `onVerdict`, line 385 | `State::on_verdict` | mined proof outranks a node's mempool verdict; new competitors precede old ones |
| `step`, `run`, lines 398, 406 | `State::step`, sequential calls | headers are a snapshot per input, with no internal effect loop |
| `reorgReask`, line 705 | `Tracker` mined-height range index | exactly affected txids, bounded by what the host tracks |

[D] Differences of representation: real owned BRC-74 paths replace Lean's reduced `(height, root)`; `Mined` wraps an immutable checked capability and derives its height; the capability and state's record share an allocation. Header and proof failures add a returned `CheckError` after the Lean-compatible re-ask update. Header freshness and tip coherence are host obligations; checking a proof above the host's tip fails closed. The retained depth is a snapshot annotation, not a Lean word field. Rust heights and times are finite. An overflowing age deadline remains not due, matching the natural-number comparison. Raw `Verdict` metadata is retained beside its reduced hint and never read by evidence transitions.

## The four test explainers

[X] `cached_host_check_cannot_bypass_fail_closed_snapshot_lookup` exercises a host returning an old capability from its `check` override while current header lookups fault. Own and competitor proofs fail closed. Transitions wrap the host's snapshot methods and invoke the default `Headers::check`, preserving the single capability constructor and current-snapshot check.

`mined_implies_checked_proof` checks every prefix of randomized evidence, hint and host traces. A mined word's stored path is for its own txid and height, computes the retained header's merkle root, and has positive depth. The only writing transition constructs both the word and retained record from the same checked capability. This corresponds to the invariant at Lean lines 666-670. It does not establish that the host's header snapshot is the node's active chain.

`stale_iff_header_inactive` (0.7.0, in place of `reorg_reasks_at_or_above`; ruling (5) of 2026-10-20 19:4xZ) generates registries containing mined and unmined words at random heights and a new branch that moves the roots at a random subset of the heights at or above the fork. It compares the indexed result set to the exact at-or-above set, asserts stale plus the reorg trigger for every selected word whose root moved, full state equality for every selected word whose root holds, and full state equality for every other transaction. This exercises `reorg_spares_below`, `reorg_spares_unmined`, `reorgReask_only`, the bound and the stale-by-the-root rule.

`hint_changes_no_chain_word` inserts random hints into random evidence and host traces. It compares chain words, retained evidence and suspect marks before and after each hint, and checks that any changed hint-tier word is one of the three allowed moves. This is the charter's theorem (iii), including the no-new-claim half.

`same_evidence_same_word` feeds two instances identical evidence and header snapshots but independently generated hints and host acts around each evidence input. It compares the chain words, evidence and suspect marks after every prefix. It intentionally does not compare `Announced` with `Seen`, matching `Word.chain` and theorem (iv).

[X] Each property has 256 cases with an explicit deterministic ChaCha seed, failure persistence disabled, and random trace lengths up to 79 inputs. The full local results are in `VERIFICATION.md`. These Rust checks are not a formal Lean refinement proof or an execution of the Lean evaluator; that link remains unverified [D].

## Landed recheck rule

[SRC] The earlier stack pin retained a successful recheck's trigger. At the final pin, `lean/Tracker.lean:340` clears `reask` along with `suspect`, matching the charter and scenario table. [X] The crate follows this rule; `successful_recheck_clears_completed_spend_and_fork_triggers` failed on the old Rust transition, then passed after the correction. Unavailable headers continue to keep the mined word and schedule `Recheck`.

[D] The new #31 spendability predicate and host confirmation-depth policy remain host adapter work under this lane's integration exclusion. `Params` holds the age threshold and, as the Lean's `Params.spendDepth`, the host's spend depth, which `doubts::spendable_eff` reads (for #51).

## The doubts

[SRC] `bsv_tracker::doubts` mirrors `lean/Headers/Doubts.lean` and `lean/Headers/Host.lean` of the stack, not `lean/Tracker.lean`, and sits beside the reducer above, never inside it. Its page is [DOUBTS.md](DOUBTS.md): every public item beside the Lean name it mirrors at the stack's commit, the stored form, the printed line, the feed's named number and the snapshot, what is not mirrored, and the test of record.

## The length of a transaction

A transaction of exactly 64 bytes is never taken as proven by a merkle path (BRC-237's condition for an anchor; bsv-rs enforces it in its own verifier, its public advisory GHSA-jjhc-7hvh-c3hm). This crate holds a txid and a path and compares the root with the host's header itself, so no library it pins applies the rule here: the crate is told the transaction's length, measured from its bytes or stated by its host, and every door that takes a proof reads it.

[SRC] The rule's words are bsv-stack-lean's `docs/DECISIONS-2026-10-19.md` 32.13 at `9a727a64653b602377b6c3acad543e6997544bfb`. `lean/Tracker.lean` at that commit holds no length (no `txLen` in any Lean file): every item below but `State::new` is ahead of the Lean, marked `[AHEAD]`. The Lean names in the table are proposals for its mirror, apart from `State.txLen`, whose name is ruled.

### The items

| # | Rust surface | the Lean's name to mirror | new or changed | what it answers |
|---|---|---|---|---|
| 1 | `AMBIGUOUS_TX_LEN: u64 = 64`, re-exported at the crate root `[AHEAD]` | `Tracker.ambiguousLen` | new | the one length at which a merkle path proves nothing |
| 2 | `State::tx_len(&self) -> Option<u64>` `[AHEAD]` | `State.txLen : Option Nat` (ruled) | new | the measured length in bytes; `None` where the host never handed the bytes |
| 3 | `State::new(txid)` | `State.init` | unchanged | a birth without bytes: unmeasured |
| 4 | `State::measured(tx_bytes: &[u8]) -> State` `[AHEAD]` | `State.initMeasured` | new | a birth from the bytes: the txid is their double SHA-256, reversed, as 64 lowercase hex digits; the length is their count; the word is `Unknown`; never fails |
| 5 | `State::measure(&mut self, tx_bytes: &[u8]) -> Result<(), CheckError>` `[AHEAD]` | `onMeasure` | new | the bytes handed after birth; its fault road is below |
| 6 | `Tracker::track_bytes(&mut self, tx_bytes: &[u8]) -> Result<&State, CheckError>` `[AHEAD]` | none of its own (`State.initMeasured` or `onMeasure`) | new | a txid not tracked is born measured; a tracked one is measured through the indexes |
| 7 | `Proof::new(tx_bytes: &[u8], path: MerklePath) -> Result<Proof, CheckError>` `[AHEAD]` | `Proof.len = some (.measured n)` | changed (a break: it took a txid) | the txid is the hash of the bytes; 64 bytes yield no proof |
| 8 | `Proof::with_stated_len(txid, stated_len: u64, path) -> Result<Proof, CheckError>` `[AHEAD]` | `Proof.len = some (.stated n)` | new | the road of a host with no bytes where it builds the proof; the length is the host's word; a stated 64 yields no proof |
| 9 | the crate-private `Proof::record(txid: &str, path)` `[AHEAD]` | `Proof.len = none` | new, not public | the proof a record keeps and a restore reads back: no length of its own |
| 10 | `State::step` on `Evidence::Proof` `[AHEAD]` | `onProof`, reading `txLen` and the proof's length | changed | the pairings below |
| 11 | `State::step` on `Evidence::Competitor` `[AHEAD]` | `onCompetitor` | changed | a proof built from the competitor's bytes, or `Unmeasured` |
| 12 | `Headers::check` (its default body) and `doubts::may_enter` `[AHEAD]` | `rootChecks`, `mayEnter` | changed | a door with no state takes a proof that carries a length and refuses a record's proof, `Unmeasured` |
| 13 | `CheckError::AmbiguousLength` `[AHEAD]` | none | new | exactly 64 bytes |
| 14 | `CheckError::LengthMismatch { measured: u64, offered: u64 }` `[AHEAD]` | none | new | two lengths for one transaction |
| 15 | `CheckError::Unmeasured` `[AHEAD]` | none | new | a door that needs a length was offered a proof with none it can read |
| 16 | `#[non_exhaustive]` on `CheckError` | none | changed | a later release adds a fault without a break |
| 17 | `State::to_compact`, `State::from_compact`: version 2's last field | none (the compact form is the crate's own) | changed | `0`, or `1` and a varint; a version 1 row reads unmeasured; 64 beside a stored proof is refused |
| 18 | `State`'s derived equality `[AHEAD]` | structural equality with `txLen` | changed | a measured state and an unmeasured one are not equal |
| 19 | `Tracker::restore(&mut self, state: State) -> Result<Option<State>, CheckError>` `[AHEAD]` | none (the tracker's registry is the crate's own) | changed (a break: it answered `Option<State>`) | a measure the tracker holds is carried across the swap; its two fault roads are below |

[D] A length is a `u64`, the Lean's `Nat`, never a `usize`: the stored form does not depend on the host's word size. `Proof`'s equality compares the txid, the height and the path, and never the length it was built on.

### The proof door

`State::step` on `Evidence::Proof` reads, in this order, the txid, the length, and the header check. A proof for another txid is `CheckError::TxidMismatch` with `Reask::ProofFailed`. Then:

| the state's `tx_len` | the proof | the answer | the state after |
|---|---|---|---|
| `Some(64)` | any | `Err(AmbiguousLength)` | whole: no word, record or re-ask is written, since a re-ask is an order to fetch and no fetch helps |
| `Some(n)` | built from bytes, or stated, at another length `m` | `Err(LengthMismatch { measured: n, offered: m })` | the word and the record kept, `Reask::ProofFailed` |
| `Some(n)` | built from bytes or stated at `n`, or a record's proof | the header check, on the state's measure | as the header check leaves it |
| `None` | built from bytes of `n` | `tx_len` becomes `Some(n)`, then the header check | measured, whatever the header check answers |
| `None` | stated at `n` | the header check, on the host's word | `tx_len` stays `None` |
| `None` | a record's proof | `Err(Unmeasured)` | the word and the record kept, `Reask::ProofFailed` |

No proof built from 64 bytes or on a stated 64 reaches the door: neither constructor yields one. A proof the door takes is kept in the record with no length: the state's measure, beside it, is the length. A row "built from bytes at another length" is reachable only by two byte strings of one hash; the unit test in `src/state.rs` reaches it.

The competitor door takes a proof built from the competitor's own bytes and refuses any other, `Err(Unmeasured)` with the word kept and `Reask::ProofFailed`. The competitor is judged by its own length, never by the tracked transaction's measure: a state measured at 64 still takes a competitor's proof. The hash of the competitor's bytes is the crate's check; that the competitor spends an input of the tracked transaction stays the host's to have shown. A proof offered as a competitor's for the tracked txid itself is refused, `Err(TxidMismatch)` with the word and the record kept and `Reask::ProofFailed` (for #47): the proof door is the one that takes it. A competitor's length is kept on the record of the conflict beside its proof (`Competitor::tx_len`) and never unsays the tracked transaction's word.

### The fault roads

A measure gained after a proof was taken is the one place the crate meets a length that contradicts a word it already wrote. It is reached only when a host's stated length was false, or by a row written before the crate measured a transaction. The Lean's machine has no such step: there a stated length is a hypothesis (the host's statement is true), and these roads are what the crate does when that hypothesis is found broken. They are faults, never transitions a host may lean on.

- **`State::measure` and `Tracker::track_bytes`.** When the measure taken is 64 bytes and the state held a proof of its own transaction (a record, or a `Mined` or `Stale` word), the call writes the length, drops the record, reads a `Mined` or `Stale` word as `Unknown` with the suspect mark and the re-ask cleared, keeps any other word and its re-ask, AND answers `Err(CheckError::AmbiguousLength)`. From these calls this fault means the state has moved; `Tracker::get` reads it. A competitor's proof is no proof of the tracked transaction, so a `Conflicted` word a competitor's proof wrote meets no fault.
- **`Tracker::restore`, its two error roads.** An `Err` from `restore` has two meanings, and each drops a value:
  - `Err(AmbiguousLength)`: the tracker moved. The tracker held the transaction measured at 64, the row restored carries no length and holds a proof. The row is taken in, measured at 64 and unsaid as `State::measure`'s fault road unsays it, and the indexes follow it. The state it replaced is dropped: it held no proof, but it may have held hints, a hand-over, a re-ask, or a word another input wrote.
  - `Err(LengthMismatch { measured, offered })`: nothing moved. The row carries another measure than the one the tracker holds; the tracker is as it was, and the row passed in is dropped.

  A host that wants either value clones it before the call.

**Why one road drops the replaced state and the other moves nothing.** Each keeps the invariant the source holds there. A row that carries no length does not contradict the tracker's measure: it only lacks it. So `restore` takes the row, as it takes any row that agrees with the measure, and carries the held measure across the swap, because a measure once held is never lost (the proposed theorem `txLen_once`). With the measure carried, the row is a transaction measured at 64 beside a proof, which no state may be (`ambiguous_never_mined`), so the row's proof is unsaid and the fault is answered, exactly as `State::measure` answers when it takes a measure of 64 beside a proof (the keeper's ruling that such a call returns the fault as well as moving the word). The state replaced by the row held no proof (it was measured at 64, and such a state takes none); the row now stands in its place, and an `Err` carries a `CheckError` alone, so it has no place to hand that state back. A row that carries another measure does contradict the tracker's: one of the two lengths is false and the crate cannot tell which, so the row is refused whole and the tracker keeps the measure and the state it held. `restore_carries_the_held_measure` in `tests/proof_length.rs` pins each road, and `restore_leaves_the_index_describing_the_held_state` in `tests/length_properties.rs` pins the indexes after each.

### What the length rule does not close

The rule is about one length. This crate builds no proof from 64 bytes or from a stated length of 64, and a state it measured at 64 bytes takes no proof at all. A rule about one transaction's length does not settle every question of whether a path is a transaction's path, and this page does not claim that it does. Two things this crate does not hold would carry the rest. One is a header source that says how many transactions its block holds, so that the height of a path could be checked: the `Headers` trait carries a root and a tip, and no count. The other is BRC-237's second condition for an anchor, about the steps of a transaction's own path, which this crate does not run. And one limit is of trust, not of the rule: on the stated road the crate takes the host's word for the length, so a host that states a length it did not read from the transaction's bytes has closed nothing.
