# bsv-tracker

**0.10.0-beta.1**, a transaction evidence state machine: a prerelease of the
`beta` line, on **bsv-rs 0.11.2** or later, below 0.13. The stable line is
`main`, whose release 0.9.0 is on bsv-rs 0.11.2 or later within 0.11.

A host that comes from 0.9.0 reads one list: "Hosts: what a host changes",
under 0.10.0-beta.1 at the top of `CHANGELOG.md`. A host that comes from 0.8.0
or from a 0.9.0 prerelease reads the list under 0.9.0 first.
`NORTH-STAR.md` says who the crate is for; `SECURITY.md` says how to report a
vulnerability.

The tracker owns re-asking: per transaction it keeps one of ten words, the
evidence behind it, the hints received and the next re-ask. Checked headers and proofs
establish mining and conflicts; broadcaster words only supply hints. A reorg
re-asks only the transactions whose proof's root left the active headers. Hosts provide headers, proofs, hints and time,
so wallet, overlay and application hosts can use the same transition logic
without giving this crate a network client or a periodic chain scan.

## Install

```toml
[dependencies]
bsv-tracker = "=0.10.0-beta.1"
```

From 0.10 the crate accepts bsv-rs 0.11.2 or later, below 0.13. It needs Rust
1.88 or newer with bsv-rs 0.11 (`rust-version` in `Cargo.toml`), and 1.89 or
newer where the build resolves bsv-rs 0.12. A build holds one bsv-rs, the
host's own (`cargo tree -d` shows a second). Enable
the `wasm` feature for a wasm host. `Cargo.toml` disables the SDK's default
features and enables transaction types; it adds no HTTP client or async
runtime.

## Evidence and host obligations

`Headers::check` constructs checked proof evidence by binding a merkle path
to a transaction and comparing its root with the active header snapshot.
`CheckedProof` has no other constructor and no deserializer, so stored proofs
must be checked again; deserializing bytes does not create a trusted mined
state. `State::to_compact` and `State::from_compact` (0.5.0) store and restore
one state as versioned bytes for a host that keeps no memory between requests;
a restored `Word::Mined` comes back suspect with `Reask::Recheck` due, and a
`Tracker` that holds it through `Tracker::restore` rechecks it on the next tip. Hosts only serve current inclusion evidence from a non-suspect
`Word::Mined` and calculate current depth from their current tip.

A transaction of exactly 64 bytes is never taken as proven by a merkle path
(BRC-237's condition for an anchor; bsv-rs enforces it in its own verifier,
its public advisories GHSA-jjhc-7hvh-c3hm and GHSA-3h6g-mj4h-rw57). The crate holds a txid and a path,
so the host tells it the length, and these are the host's duties:

- Build a proof from the transaction's serialized bytes, `Proof::new(&raw_tx,
  path)`: the crate hashes them to bind the txid and yields no proof for 64
  bytes (`CheckError::AmbiguousLength`). A host with no bytes where it builds
  the proof states the length, `Proof::with_stated_len(txid, len, path)`: the
  crate cannot check a statement, so state only a length read from the
  transaction's bytes; a host with no length has no proof.
- Hand the bytes where tracking begins (`Tracker::track_bytes` or
  `State::measured`), or later (`State::measure`). The state keeps the
  measure (`State::tx_len`), a later proof is checked against it, and a
  restore brings it back. A state measured at `AMBIGUOUS_TX_LEN` takes no
  proof, so ask none for it. A `mined` row of compact version 1 was written
  before the crate measured a transaction: it restores `mined` and
  unmeasured, and a host that holds its bytes hands them to `State::measure`
  before it serves the inclusion.
- Build a competitor's proof from the competitor's own bytes; any other is
  refused (`CheckError::Unmeasured`). The hash of those bytes is the crate's
  check; that they spend an input of the tracked transaction stays the
  host's to have shown. A proof for the tracked transaction itself is no
  competitor's and is refused (`CheckError::TxidMismatch`).
- Read every `Result` of a measure or a restore. `State::measure`,
  `Tracker::track_bytes` and `Tracker::restore` answer
  `CheckError::AmbiguousLength` when a measure of 64 bytes meets a proof the
  state held: the proof is unsaid and the state has moved. A bare
  `tracker.restore(state);` compiles, with a warning, and the host never sees
  that fault. `Tracker::restore`'s other fault, `CheckError::LengthMismatch`,
  moves nothing; each fault drops a value (the state replaced, or the row
  offered), so a host that wants it clones before the call.
- A host that overrides `Headers::check` takes over the refusal of a proof
  that carries no length, a proof taken out of a record: the default method
  refuses it (`CheckError::Unmeasured`), and the crate's own doors never ask a
  host's override for that.

`docs/SPEC.md`, "The length of a transaction", is the page: every item, the
proof door's pairings, the fault roads, and what the rule does not close.

```rust
use bsv_tracker::{CheckError, Params, State, Tracker, AMBIGUOUS_TX_LEN};

let mut tracker = Tracker::new(Params::new(3600, 1));
// The host holds the bytes when it begins to track: the crate measures them.
let raw_tx = [0x5a_u8; 64];
let state = tracker.track_bytes(&raw_tx).unwrap();
let txid = state.txid().to_owned();
assert_eq!(state.tx_len(), Some(AMBIGUOUS_TX_LEN)); // never `mined`: ask no proof

// A row the host stored before it held the bytes carries no length: the
// tracker carries its measure across the swap. The host reads each road.
let row = State::from_compact(&State::new(&txid).to_compact()).unwrap();
match tracker.restore(row) {
    Ok(replaced) => assert!(replaced.is_some()),
    // The row held a proof and is held unsaid: the tracker has moved.
    Err(CheckError::AmbiguousLength) => unreachable!("this row holds no proof"),
    // The row carries another measure: nothing moved.
    Err(CheckError::LengthMismatch { .. }) => unreachable!("this row carries none"),
    Err(fault) => panic!("{fault}"),
}
assert_eq!(tracker.get(&txid).unwrap().tx_len(), Some(64));
```

An unavailable header or failed check keeps the word and schedules a re-ask.
Broadcaster rejection and
mempool conflict do not by themselves write `Rejected` or `Conflicted`.
`NodeVerdict` is a separate host-supplied authority boundary; a host must not
relabel a broadcaster's refusal as a local node verdict. The crate checks that
a competitor's proof was built from bytes that hash to its txid; the host
supplies the fact that those bytes spend one of the tracked inputs.

The host supplies `Headers`, `ProofFetcher`, `HintSource` and `Clock`, executes
scheduled re-asks and reports decoding and check errors. After a chain event a
host fetches a proof only for a `Reask::Reorg`, the words whose root moved, a
few a pass; the pacing is the host's, and the recheck that decides which words
those are is the crate's. The tracker performs
pure transitions and indexed event handling. It does not fetch proofs, select
the active header chain or run a script evaluator on the host's behalf.

Eight more duties are the host's, on the spend guard, the hints, the re-asks
and the pace:

- Allow a received coin from `seen` on, and never below it. For `unknown`,
  `built`, `handed`, `announced`, `seen` and `abandoned` the spend guard
  (`doubts::spendable_eff`, `doubts::spendable_c`) answers what the host's own
  `AppRule` answers and reads no header. So for a coin of a payment the host
  received, its rule allows `seen`, a node's word (the earliest node's is
  enough), and none of the other five, by the host's default and by an
  action's own flag alike: a broadcaster's "accepted" is `announced`, and it
  is not a node's word. A received coin of a `stale` payment is read as one of
  a `seen` payment, by the next item. What the rule allows for the host's own
  change is the host's to choose.
- A host reads a `stale` creator as `seen` before it asks the guard: for a
  `stale` word it asks its own rule about `seen` and takes that answer, and
  with no rule it refuses; for every other word it asks the guard. A coin whose
  block was replaced is then spendable as an unconfirmed coin is, and the door
  closes only on `conflicted` or a node's verdict.
- Feed a broadcaster's body that names no txid only as the answer to the
  request the host made for that transaction. `Verdict::from_arc_body` refuses
  a body that names another txid (`VerdictError::TxidMismatch`) and reads one
  that names none as being about the txid the host passed.
- Feed a repeated hint once: an answer already fed and delivered again is not
  fed again. Every hint is kept, on `State::hints()` and in the stored row,
  and a hint fed again is entered again.
- Give a hint, as its time, the moment the host heard it (`Hint::observed`),
  never a time the instance states. The age clock and `State::unsaid_at` are
  read from that time and compared with the host's own ticks. Store the state
  after the tick that starts a clock, which changes the clock alone, and, where
  inputs are kept and replayed, keep that tick's time with them: otherwise the
  wait starts over at every load and the age never falls due.
- Lose no re-ask. A state holds one, the newest, and a step may replace it: a
  host that keeps `State::reask()` as its slot carries out a pending re-ask
  before it feeds the next input.
- Carry out `Reask::Age` as one act. Ask for the proof by the transaction's id.
  Then post the bytes once to each instance the host names, an instance named
  twice once, unless the ask brought a merkle path of this transaction that
  checks against the host's headers, or a `seen` from a source that looked at
  the network when it was asked. A status an instance reads back from its own
  store is not such a look, so a host that knows of no source that looks stops
  the post on a checked path alone. A claimed block with no path that checks still
  posts. Read every answer against the transaction's id: an answer about
  another transaction is no answer. For a transaction its user never told the
  wallet to send, the host names no instance, so the act only asks. Once due,
  `Reask::Age` is written again at every tick until the word moves, since an
  answer that moves nothing no longer restarts the clock: a host paces its own
  act and does not post at every tick.
- Count, in `offers_nobody_took` of `pace::Standing`, one for each re-offer
  that a broadcaster answered and did not take. The opening post is not
  counted; an error for the call, a timeout or silence is "could not look" and
  counts for nothing. A received payment's hold ends after eight such offers
  (`OfferPace::received_offers`, by default). One whose instances never answer
  is offered at the wait it has reached and has no end of its own: the host's
  retire is its end.

## Broadcaster hints

`Verdict::from_arc_body` reads an ARC body as metadata and never consults the
HTTP status. The `txStatus` word is trimmed and upper-cased before the
vocabulary check; `extraInfo` is text kept on `Verdict::reason` and never
moves the status. A word outside the vocabulary is
`VerdictError::UnknownStatus`. Every hint, `HintStatus::Mined` included, writes no chain
word. `HintStatus::MempoolPresent { source }` (0.5.0) records a courier's
mempool presence, a node the host did not broadcast through holding the bytes.
Since 0.7.0 it moves `built` to `announced`, as an acceptance does: someone
announced the transaction, and the same hint gives the same word whether or
not this host did. It writes no chain word.

## The hand-over and the door

A post that leaves the host and is never answered was invisible before the
tenth word. The host now says it: `HostAction::HandOver { instance, at }`,
fed and stored before the bytes leave, writes `Word::Handed` from `unknown`,
`built` or `handed`, with the instance on `State::handed_to()` (its time
renewed in its place when it is handed again). `HostAction::Discharge {
instance }` says that instance answered and keeps nothing: it leaves the
list, and the word returns to `built` when the list is empty. A tick one age
threshold after the oldest hand-over asks `Reask::Reannounce`: post the
bytes again to each instance on the list, never a proof request; the next
hand-over clears it. An acceptance or a courier's mempool presence raises
`handed` to `announced`, a sighting to `seen`, and either empties the list;
no hint lowers it, and `HostAction::Abandon` is refused once the bytes were
handed. `HostAction::EndHold` is a received payment's
act: it ends the hold on `unknown`, `built` or `handed` as `abandoned`. The
crate cannot see where a transaction came from, so a host never feeds it
for a transaction of its own. A host stores the list by `HandedTo`'s serde
form, `{"instance":"arcade","at":1700000000}`.

A checked competitor's proof writes `conflicted`, puts the competitor on the
record of the conflict (`State::rivals()`, with its proof and its own
length) and keeps the word held when the conflict began (`State::prior()`);
a node's `conflicted` verdict puts its competitors on the record with no
proof. With `Params::doors` off, the default, `conflicted` is a
latch: it leaves only by the transaction's own checked proof or a node's
`rejected`. With it on (`Params::new(..).with_doors(true)`), a
reorg at or below a standing competitor's height, an invalidation of the
header one was checked against, a tip or a resolved split once a fork or a
split marked the word, and an executed `Evidence::Recheck` read the host's
header at each standing competitor's height; when every competitor's root is gone the word returns to the prior
word (`seen` as `announced`) with `Reask::CompetitorGone`, which asks the
host to fetch the transaction's proof and the named competitors' again. A
competitor a node named has no root to lose and never leaves this way.

The same switch opens a second door. A payment the host ended
(`abandoned`), presented again and taken by a broadcaster (`Accepted`,
`Seen`, a courier's `MempoolPresent`), is `announced` or `seen` again, and
`State::retaken()` says so from then on. No other hint and no hand-over
brings it back. The changelog's Hosts list says what a host owes before it
turns the doors on: above all, it locks again, in the same write, the coins it
released while the payment read `conflicted` or `abandoned`. The same list
says what a host does with an ended transaction, and what a store that several
users share owes each of them, doors on or off.

`pace::next_act` answers when a host offers an unsettled payment again,
reads its status, re-asks or ends its hold, and after what wait: one function
that reads no clock and keeps no count. The counts are the host's.

```rust
use std::collections::BTreeMap;
use bsv_rs::transaction::{MerklePath, MerklePathLeaf};
use bsv_tracker::{Evidence, HandedTo, Header, HeaderError, Headers, Height, Hint, HintStatus};
use bsv_tracker::{HostAction, Input, Params, Proof, Reask, State, Word};

// The host's own verified headers, by height.
struct Verified(BTreeMap<Height, Header>);
impl Headers for Verified {
    fn header_at(&self, height: Height) -> Result<Option<Header>, HeaderError> {
        Ok(self.0.get(&height).cloned())
    }
    fn tip_height(&self) -> Result<Height, HeaderError> {
        Ok(self.0.keys().next_back().copied().unwrap_or(0))
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let latch = Params::new(60, 1);
    let door = Params::new(60, 1).with_doors(true);
    let mut headers = Verified(BTreeMap::new());
    let hand = |instance: &str, at| Input::Host(HostAction::HandOver { instance: instance.into(), at });

    // The payment is built, then handed to two instances before each post leaves.
    let mut payment = State::measured(&[0x5a_u8; 191]);
    payment.step(&latch, &headers, Input::Host(HostAction::Build))?;
    payment.step(&latch, &headers, hand("arcade", 1_000))?;
    payment.step(&latch, &headers, hand("taal", 1_005))?;
    assert_eq!(payment.word(), &Word::Handed);

    // One answered and keeps nothing; the other never answers.
    let taal = Input::Host(HostAction::Discharge { instance: "taal".into() });
    payment.step(&latch, &headers, taal)?;
    assert_eq!(payment.handed_to(), [HandedTo::new("arcade", 1_000)]);
    payment.step(&latch, &headers, Input::Host(HostAction::Tick(1_060)))?;
    assert_eq!(payment.reask(), Some(&Reask::Reannounce)); // post again, fetch nothing
    payment.step(&latch, &headers, hand("arcade", 1_061))?;
    assert_eq!(payment.reask(), None);

    // The instance takes it: the word is `announced` and the list is empty.
    let accepted = Hint::new("arcade", HintStatus::Accepted, 1_062);
    payment.step(&latch, &headers, Input::Hint(accepted))?;
    assert_eq!(payment.word(), &Word::Announced);
    assert!(payment.handed_to().is_empty());

    // A competitor spends one of its inputs and is mined at 100. The host has
    // shown that these bytes spend our input; the crate checks their hash.
    let rival_tx = [0x6b_u8; 191];
    let rival = State::measured(&rival_tx).txid().to_owned();
    let leaves = vec![MerklePathLeaf::new_txid(0, rival.parse()?), MerklePathLeaf::new(1, "bb".repeat(32).parse()?)];
    let proof = Proof::new(&rival_tx, MerklePath::new(100, vec![leaves])?)?;
    headers.0.insert(100, Header { hash: "cc".repeat(32), merkle_root: proof.root()? });
    payment.step(&latch, &headers, Input::Evidence(Evidence::Competitor(proof)))?;
    assert_eq!(payment.word(), &Word::Conflicted { competitors: vec![rival.clone()] });
    assert_eq!(payment.prior(), Some(&Word::Announced));

    // The competitor's block leaves the active chain.
    headers.0.insert(100, Header { hash: "dd".repeat(32), merkle_root: "ee".repeat(32) });
    let mut latched = payment.clone();
    latched.step(&latch, &headers, Input::Evidence(Evidence::Recheck))?;
    assert_eq!(latched, payment); // the latch: `conflicted` stands
    payment.step(&door, &headers, Input::Evidence(Evidence::Recheck))?;
    assert_eq!(payment.word(), &Word::Announced); // the door: the word held before
    assert_eq!(payment.reask(), Some(&Reask::CompetitorGone { competitors: vec![rival] }));
    assert!(payment.rivals()[0].gone()); // the record is kept, marked
    Ok(())
}
```

## Kinds a later release adds

`Word` is not `#[non_exhaustive]`: a new word is a decision for every host, so
it breaks each exhaustive match until the host names it. The tenth,
`Word::Handed`, is written only by the host's `HostAction::HandOver`, so a host
that feeds no hand-over never sees it. `HostAction`, `Reask`, `HintStatus`,
`VerdictError`, `CheckError` and `Verdict` are `#[non_exhaustive]`: a later minor may add a kind, an error or a field, so a
host's match on one of the five enums carries a wildcard arm, and a host
builds a `Verdict` with `Verdict::new` and assigns its fields after it. That
arm keeps and surfaces what the host does not name. A re-ask of a kind the
host does not name is kept and surfaced by `Reask::label`, never dropped by a
wildcard arm. A hint status is stored by its serde form
(`{"status":"mined","height":900}`) and read back by it, never mapped by hand,
and a status the reader refuses is surfaced, never read as
`HintStatus::Unknown`. Each kind's word (`label`, and `LABELS` for every word
in declaration order, the compact form's tag order) never changes and is
never reused; a later minor only appends.

## The doubts

`bsv_tracker::doubts` holds what a host's header feed has shown it and not
yet settled: the rival branches of its forks and reorgs, its open splits and
its tip. A host folds each feed row into them with `doubts::step`, beside the
tracker's own step, and reads the depth it may trust while they stand with
`doubts::eff_depth`; `doubts::spendable_eff` is the spend guard on that depth.
The fold reads no header, clock or network, and nothing a host already calls
changes its answer. `docs/DOUBTS.md` is the page: every public item beside the
Lean name it mirrors, the stored form, the printed line, the feed's named
number and the snapshot.

```rust
use bsv_rs::transaction::{MerklePath, MerklePathLeaf};
use bsv_tracker::doubts::{self, Bounds, Doubts};
use bsv_tracker::{decode_envelope, Evidence, Header, HeaderError, Headers, Height};
use bsv_tracker::{Input, Params, Proof, State};

// The host's own verified headers: the block at 100, the tip at 105.
struct Verified(Header);
impl Headers for Verified {
    fn header_at(&self, height: Height) -> Result<Option<Header>, HeaderError> {
        Ok((height == 100).then(|| self.0.clone()))
    }
    fn tip_height(&self) -> Result<Height, HeaderError> {
        Ok(105)
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // A coin of a transaction mined at 100, its proof checked against them.
    // The host holds the transaction's bytes: the crate hashes and measures them.
    let raw_tx = [0x5a_u8; 191];
    let mut coin = State::measured(&raw_tx);
    let txid = coin.txid().to_owned();
    let leaves = vec![MerklePathLeaf::new_txid(0, txid.parse()?), MerklePathLeaf::new(1, "bb".repeat(32).parse()?)];
    let proof = Proof::new(&raw_tx, MerklePath::new(100, vec![leaves])?)?;
    let headers = Verified(Header { hash: "cc".repeat(32), merkle_root: proof.root()? });
    let params = Params::new(3600, 3); // the age threshold in seconds, the spend depth
    coin.step(&params, &headers, Input::Evidence(Evidence::Proof(proof)))?;

    // The feed splits at 100: two branches past it, each with its witness tip at 101.
    let key = format!("split:{}", "dd".repeat(32));
    let tip = |hash: &str, rung: &str| {
        format!(r#"{{"hash":"{}","height":101,"chainWork":"{}","rungs":["{rung}"]}}"#, hash.repeat(32), "0e".repeat(32))
    };
    let split = format!(
        r#"{{"v":2,"kind":"split","key":"{key}","forkHeight":100,"tips":[{},{}]}}"#,
        tip("e1", "a"),
        tip("e2", "b")
    );
    let resolved = format!(r#"{{"v":2,"kind":"splitResolved","key":"{key}","forkHeight":100}}"#);

    let mut ds = Doubts::cold(105);
    ds = doubts::step(&Bounds::B400, &decode_envelope(split.as_bytes())?, &ds);
    // An open split at or below the coin's height: nothing there is deep.
    assert_eq!(doubts::eff_depth(&headers, &ds, 100)?, 0);
    assert!(!doubts::spendable_eff(&params, &headers, &ds, None, &coin)?);

    ds = doubts::step(&Bounds::B400, &decode_envelope(resolved.as_bytes())?, &ds);
    // Resolved: the rival branch's tip at 101 stays a doubt, four blocks behind.
    assert_eq!(ds.to_string(), "tip=105 splits=[] rivals=[100:101] summary=-");
    assert_eq!(doubts::eff_depth(&headers, &ds, 100)?, 4);
    assert!(doubts::spendable_eff(&params, &headers, &ds, None, &coin)?);
    Ok(())
}
```

## Events and records

`docs/SPEC.md` records the specification relationship and
`docs/CHAIN-EVENTS.md` defines the event envelope. `ChainEvent` carries the
six kinds of envelope version 1 (tip, fork, reorg, invalidated, frozen, tip
age) and the two kinds of version 2 (`split`, `splitResolved`); each kind
selects its version. The reorg rule is by the root (0.7.0): a `mined` word is
`stale` when, and only when, its stored proof's root is not the active
header's root at its height in the host's headers. A reorg selects the mined
words at or above its fork height and an invalidation the words checked
against its block; each selected word is rechecked against the host's headers,
a header read and never a fetch. The same root, the word stands and its marks
clear; a moved root, `Word::Stale` with `Reask::Reorg` at the height the word
was mined at; no header, the word stands suspect with `Reask::Recheck`. A split marks the mined words at or above its fork height
suspect and writes no word; a resolved split rechecks them against the host's
headers. `decode_envelope` returns `UnknownVersion`, `UnknownKind` or
`UnknownShape` for an envelope it does not know, never a silent tracker input.
`docs/VERIFICATION.md` records scoped witnesses; `tests` contains chain-event
and ARC vectors, the Arcade bodies, and transition, split and property tests.
Host integration and live transport behavior require their own evidence.

## Build and gate

```sh
cargo test --locked
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
RUSTDOCFLAGS=-Dwarnings cargo doc --locked --no-deps
cargo build --locked --target wasm32-unknown-unknown --features wasm
```

`.github/workflows/ci.yml` runs `test`, `fmt`, `clippy`, `vectors`, `wasm32`
and `locks`, the six checks each line requires, on every PR and push to `main`
and `beta`, with `msrv`, `bsv-rs-0-11` (the suite and the wasm32 build with
bsv-rs 0.11.2, the low end of the range; `beta` requires it), `machete`
(non-blocking), `secrets` and `actionlint` beside them; `.github/workflows/lines.yml` runs the direction rule's check of
each line, `main-in-beta` on `beta` and `beta-born` on `main` (every change is
born on `beta`, `RELEASING.md`). The
`vectors` job runs by name the eight chain-event envelope vectors, the ARC
status vector, the BRC-237 vector of 64 bytes and the rows of record of the
tracker and of the doubts, and fails unless each one executes. Dependabot moves the
stack's crates daily at 18:00Z under `.github/dependabot.yml`. `RELEASING.md`
defines tag-based crates.io trusted publishing; `CHANGELOG.md` records
changes. This is a published library, with host adoption controlled
separately.

Licensed under MIT OR Apache-2.0, as declared in `Cargo.toml`.
