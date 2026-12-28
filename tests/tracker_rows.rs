//! The tracker machine's rows of record: `tests/vectors/tracker/rows_of_record.json`,
//! each row one `#guard` of bsv-stack-lean's `lean/Tracker.lean` (the file's
//! `source` names the commit and the namespaces), replayed through the crate's
//! public items. No row is a journal row.
//!
//! A row names its group (the word `handed`, the age clock and the re-asks
//! beside it, the record and the conflict's door, the leaf rows, the crate's
//! own, the take's door, or the verdict that names its subject), the machine it runs under (`step`, the
//! latch, or `recheck`, the machine with the doors), a start, a trace of
//! inputs each under named headers and through a named machine, and what the
//! `#guard` asserts of the state after the last input. The tracked
//! transaction is a txid nobody has bytes for, so its own proof is stated
//! (`common::proof`); a competitor's proof is built from the competitor's own
//! bytes, and its id is the hash of those bytes. A root named in the headers
//! is the root of the file's proof that names it.
//!
//! The Lean's machine answers no error: a step's error is the crate's word
//! beside the state, and the row judges the state. A row of the word names
//! none, so there an error is a divergence.
//!
//! A row the crate's public items cannot spell is listed by name with its
//! reason in `UNSPELLABLE` and printed.
// The lint bar binds the library; a test may unwrap, and its fixtures fail loudly
// (bsv-stack-lean #134).
#![allow(
    clippy::pedantic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic
)]
mod common;
use bsv_rs::transaction::{MerklePath, MerklePathLeaf};
use bsv_tracker::doubts::{self, AppRule, Doubts};
use bsv_tracker::*;
use common::*;
use serde_json::Value;
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};

const ROWS_OF_RECORD: &str = include_str!("vectors/tracker/rows_of_record.json");
/// The file's sha256: its own counts cannot tell a row deleted with its count
/// lowered. A change of the file moves this line.
const SHA256: &str = "d855977022c78f3c73490d0139bd5603b2af09b92c1e135457ff6a793f3e88aa";

/// The file, held to its sha256 at every reading.
fn rows_file() -> Value {
    let digest = bsv_rs::primitives::hash::sha256(ROWS_OF_RECORD.as_bytes());
    let digest: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(digest, SHA256, "the rows file moved");
    serde_json::from_str(ROWS_OF_RECORD).unwrap()
}

/// The rows the crate's public items cannot spell, by name, with the reason.
const UNSPELLABLE: [(&str, &str); 1] = [(
    "leaf.4",
    "a competitor named C offered X's proof: the crate names a competitor by its proof's own txid \
     (Evidence::Competitor(Proof)), so a proof of another leaf cannot be offered for C",
)];

/// The rows of the latch `stepRecheck_eq_step` does not cover, by name: a
/// conflict that meets a reorg, and the two takes on an `abandoned` word.
const UNCOVERED: [&str; 3] = [
    "w4_abort_during_a_post.3",
    "returned.5",
    "endedThenPresentedAgain.11",
];

/// The sibling every proof of the file is built with, but the two of a root
/// two leaves share: one level, so a proof's root is fixed by its txid and
/// its height.
const SIBLING: u64 = 1_000;

/// A machine of the file under its parameters: the source's `P`
/// (`ageThreshold := 10, spendDepth := 1`) or `LeafRows`' `⟨0, 1⟩`.
fn machine(name: &str, params: &str) -> Params {
    let p = match params {
        "P" => Params::new(10, 1),
        "P0" => Params::new(0, 1),
        other => panic!("parameters this test does not know: {other}"),
    };
    match name {
        "step" => p,
        "recheck" => p.with_doors(true),
        other => panic!("a machine this test does not know: {other}"),
    }
}

fn num(value: &Value) -> u64 {
    value.as_u64().expect("a number")
}

fn height(value: &Value) -> u32 {
    u32::try_from(num(value)).expect("a height fits u32")
}

fn text(value: &Value) -> &str {
    value.as_str().expect("a string")
}

/// A block's hash: `hash(n)`, `n` its name's bytes read big-endian.
fn block_hash(name: &str) -> String {
    assert!(
        name.len() <= 8,
        "{name}: a block name of at most eight bytes"
    );
    hash(name.bytes().fold(0u64, |n, b| (n << 8) | u64::from(b)))
}

/// The file's names: the tracked transaction and the competitors, and the
/// roots two leaves share (`root-B`: T at offset 0, X at 1).
struct Names {
    tracked: String,
    shared: BTreeMap<String, [String; 2]>,
}

impl Names {
    /// A name's id: the tracked transaction's txid, or a competitor's hash.
    fn id(&self, name: &str) -> String {
        match name {
            "T" => self.tracked.clone(),
            _ => txid_of(&tx_bytes(competitor_n(name), 191)),
        }
    }

    /// The proof of `leaf` at `height` under the root named `root`: the
    /// tracked transaction's stated, a competitor's built from its bytes.
    fn proof(&self, leaf: &str, height: u32, root: &str) -> Proof {
        let id = self.id(leaf);
        let path = match self.shared.get(root) {
            Some(pair) => {
                let at = pair
                    .iter()
                    .position(|n| n == leaf)
                    .expect("a leaf of the root") as u64;
                let other = self.id(&pair[1 - at as usize]);
                MerklePath::new(
                    height,
                    vec![vec![
                        MerklePathLeaf::new_txid(at, id.parse().unwrap()),
                        MerklePathLeaf::new(1 - at, other.parse().unwrap()),
                    ]],
                )
                .unwrap()
            }
            None => path_of(&id, height, SIBLING),
        };
        match leaf {
            "T" => Proof::with_stated_len(&id, STATED_LEN, path).unwrap(),
            c => Proof::new(&tx_bytes(competitor_n(c), 191), path).unwrap(),
        }
    }
}

/// A competitor's bytes are `tx_bytes(n, 191)`, `n` by its name.
fn competitor_n(name: &str) -> u64 {
    match name {
        "X" => 2,
        "Z" => 3,
        "V" => 4,
        "C" => 5,
        "R" => 6,
        other => panic!("a competitor this test does not know: {other}"),
    }
}

/// Every input of every trace of the file, the rows' and those they compare
/// with.
fn every_input(file: &Value) -> Vec<Value> {
    fn trace(t: &Value, out: &mut Vec<Value>) {
        for step in t.as_array().unwrap() {
            out.push(step[1].clone());
        }
    }
    let mut out = vec![];
    for row in file["rows"].as_array().unwrap() {
        trace(&row["trace"], &mut out);
        for (k, v) in row["expect"].as_object().unwrap() {
            match k.as_str() {
                "state_equals" | "evidence_equals" | "view_equals" | "view_differs" => {
                    trace(v, &mut out);
                }
                "state_with_reask" => trace(&v["trace"], &mut out),
                _ => {}
            }
        }
    }
    out
}

/// The proofs the file names, `(leaf, height, root)`.
fn named_proofs(file: &Value) -> Vec<(String, u32, String)> {
    every_input(file)
        .iter()
        .filter_map(|input| {
            let a = input.as_array().unwrap();
            match text(&a[0]) {
                "proof" => Some((
                    text(&a[3]).to_owned(),
                    height(&a[1]),
                    text(&a[2]).to_owned(),
                )),
                "competitor" => Some((
                    text(&a[4]).to_owned(),
                    height(&a[2]),
                    text(&a[3]).to_owned(),
                )),
                _ => None,
            }
        })
        .collect()
}

fn names(file: &Value) -> Names {
    let mut leaves: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (leaf, _, root) in named_proofs(file) {
        leaves.entry(root).or_default().insert(leaf);
    }
    let shared = leaves
        .into_iter()
        .filter(|(_, l)| l.len() == 2)
        .map(|(root, l)| {
            let mut it = l.into_iter();
            (root, [it.next().unwrap(), it.next().unwrap()])
        })
        .collect();
    Names {
        tracked: hash(1),
        shared,
    }
}

/// Every named root: the root of the file's proof that names it, else (a
/// root no proof reduces to) a value no proof of the file computes.
fn roots(file: &Value, names: &Names) -> BTreeMap<String, String> {
    let mut roots: BTreeMap<String, String> = BTreeMap::new();
    for (leaf, h, root) in named_proofs(file) {
        let computed = names.proof(&leaf, h, &root).root().unwrap();
        let held = roots.entry(root.clone()).or_insert(computed.clone());
        assert_eq!(held, &computed, "{root}: one name, two roots");
    }
    for (n, name) in file["roots"].as_object().unwrap().keys().enumerate() {
        roots
            .entry(name.clone())
            .or_insert_with(|| hash(5_000 + n as u64));
    }
    roots
}

/// The named headers: each height's block (its name's hash) and its root.
fn headers(file: &Value, roots: &BTreeMap<String, String>) -> BTreeMap<String, TestHeaders> {
    let mut out = BTreeMap::new();
    for (name, spec) in file["headers"].as_object().unwrap() {
        let mut h = TestHeaders {
            tip: height(&spec["tip"]),
            ..TestHeaders::default()
        };
        for entry in spec["at"].as_array().unwrap() {
            h.headers.insert(
                height(&entry[0]),
                Header {
                    hash: block_hash(text(&entry[1])),
                    merkle_root: roots[text(&entry[2])].clone(),
                },
            );
        }
        out.insert(name.clone(), h);
    }
    out
}

fn status(names: &Names, value: &Value, source: &str) -> HintStatus {
    if let Some(name) = value.as_str() {
        return match name {
            "accepted" => HintStatus::Accepted,
            "seen" => HintStatus::Seen,
            "staleBlock" => HintStatus::StaleBlock,
            "orphanMempool" => HintStatus::OrphanMempool,
            "unknown" => HintStatus::Unknown,
            "mempoolPresent" => HintStatus::MempoolPresent {
                source: source.to_owned(),
            },
            other => panic!("a hint status this test does not know: {other}"),
        };
    }
    let (kind, payload) = value.as_object().unwrap().iter().next().unwrap();
    match kind.as_str() {
        "rejected" => HintStatus::Rejected {
            reason: text(payload).to_owned(),
        },
        "mined" => HintStatus::Mined {
            height: height(payload),
        },
        "doubleSpend" => HintStatus::DoubleSpend {
            competitors: ids(names, payload),
        },
        other => panic!("a hint status this test does not know: {other}"),
    }
}

fn ids(names: &Names, value: &Value) -> Vec<TxId> {
    value
        .as_array()
        .unwrap()
        .iter()
        .map(|c| names.id(text(c)))
        .collect()
}

fn hint_of(names: &Names, value: &[Value]) -> Hint {
    let source = text(&value[0]);
    Hint::new(source, status(names, &value[1], source), num(&value[2]))
}

/// A chain event's header of a named block at `height`.
fn block_at(name: &str, height: u32) -> EventHeader {
    EventHeader {
        hash: block_hash(name),
        ..event_header(height, 0)
    }
}

/// One input of a row, or `Err` naming why the crate cannot spell it.
fn input(names: &Names, value: &Value) -> Result<Input, String> {
    let a = value.as_array().expect("an input is an array");
    let host = |action| Ok(Input::Host(action));
    let chain = |event| Ok(Input::Evidence(Evidence::Chain(event)));
    match text(&a[0]) {
        "build" => host(HostAction::Build),
        "abandon" => host(HostAction::Abandon),
        "endHold" => host(HostAction::EndHold),
        "spendAttempt" => host(HostAction::SpendAttempt),
        "tick" => host(HostAction::Tick(num(&a[1]))),
        "hand" => host(HostAction::HandOver {
            instance: text(&a[1]).to_owned(),
            at: num(&a[2]),
        }),
        "discharge" => host(HostAction::Discharge {
            instance: text(&a[1]).to_owned(),
        }),
        "hint" => Ok(Input::Hint(hint_of(names, &a[1..]))),
        "proof" => Ok(Input::Evidence(Evidence::Proof(names.proof(
            text(&a[3]),
            height(&a[1]),
            text(&a[2]),
        )))),
        "competitor" if text(&a[1]) != text(&a[4]) => Err(format!(
            "a competitor named with another leaf's proof: the crate names a competitor by its proof's own txid: {value}"
        )),
        "competitor" => Ok(Input::Evidence(Evidence::Competitor(names.proof(
            text(&a[4]),
            height(&a[2]),
            text(&a[3]),
        )))),
        "verdict" => {
            let (kind, payload) = a[1].as_object().unwrap().iter().next().unwrap();
            Ok(Input::Evidence(Evidence::Verdict(match kind.as_str() {
                "rejected" => NodeVerdict::Rejected {
                    reason: text(payload).to_owned(),
                },
                "conflicted" => NodeVerdict::Conflicted {
                    competitors: ids(names, payload),
                },
                other => panic!("a verdict this test does not know: {other}"),
            })))
        }
        "reorg" => {
            let fh = height(&a[1]);
            chain(ChainEvent::Reorg {
                fork_height: fh,
                depth: u32::try_from(num(&a[2])).unwrap(),
                deactivated_headers: a[3]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|b| block_at(text(b), fh))
                    .collect(),
                new_tip: block_at(text(&a[4]), fh + 1),
            })
        }
        "tip" => {
            let h = height(&a[1]);
            let header = block_at(text(&a[2]), h);
            chain(ChainEvent::Tip {
                height: h,
                hash: header.hash.clone(),
                time: header.time,
                header,
            })
        }
        "fork" => {
            let h = height(&a[1]);
            let tips = a[2].as_array().unwrap();
            chain(ChainEvent::Fork {
                height: h,
                competing_tips: [block_at(text(&tips[0]), h), block_at(text(&tips[1]), h)],
                depth: u32::try_from(num(&a[3])).unwrap(),
            })
        }
        "invalidated" => chain(ChainEvent::Invalidated {
            block_hash: block_hash(text(&a[1])),
        }),
        "recheck" => Ok(Input::Evidence(Evidence::Recheck)),
        other => panic!("an input this test does not know: {other}"),
    }
}

fn word(names: &Names, value: &Value) -> Word {
    if let Some(name) = value.as_str() {
        return match name {
            "unknown" => Word::Unknown,
            "built" => Word::Built,
            "handed" => Word::Handed,
            "announced" => Word::Announced,
            "seen" => Word::Seen,
            "stale" => Word::Stale,
            "abandoned" => Word::Abandoned,
            other => panic!("a word this test does not know: {other}"),
        };
    }
    let (kind, payload) = value.as_object().unwrap().iter().next().unwrap();
    match kind.as_str() {
        "rejected" => Word::Rejected {
            reason: text(payload).to_owned(),
        },
        "conflicted" => Word::Conflicted {
            competitors: ids(names, payload),
        },
        other => panic!("a word this test does not know: {other}"),
    }
}

/// A word of the file against the state's: `{"mined": h}` is any `Mined`
/// word at `h`, the proof's own readers judged by the rows that name it.
fn word_is(names: &Names, w: &Word, want: &Value) -> bool {
    match want.get("mined") {
        Some(h) => matches!(w, Word::Mined(m) if m.height() == height(h)),
        None => *w == word(names, want),
    }
}

fn reask(names: &Names, value: &Value) -> Option<Reask> {
    match value {
        Value::Null => None,
        Value::String(name) => Some(match name.as_str() {
            "reannounce" => Reask::Reannounce,
            "recheck" => Reask::Recheck,
            "age" => Reask::Age,
            "spend" => Reask::Spend,
            other => panic!("a re-ask this test does not know: {other}"),
        }),
        Value::Object(o) => match o.iter().next().unwrap() {
            (k, payload) if k == "hint" => {
                Some(Reask::Hint(hint_of(names, payload.as_array().unwrap())))
            }
            (k, payload) if k == "competitorGone" => Some(Reask::CompetitorGone {
                competitors: ids(names, payload),
            }),
            (k, payload) if k == "fork" => Some(Reask::Fork {
                height: height(payload),
            }),
            (k, payload) if k == "reorg" => Some(Reask::Reorg {
                fork_height: height(payload),
            }),
            (k, payload) if k == "proofFailed" => Some(Reask::ProofFailed {
                height: height(payload),
            }),
            (k, _) => panic!("a re-ask this test does not know: {k}"),
        },
        other => panic!("a re-ask this test does not know: {other}"),
    }
}

fn allows_built(w: &Word) -> bool {
    *w == Word::Built
}

fn allows_handed(w: &Word) -> bool {
    *w == Word::Handed
}

/// A rule that allows the one word it names (the source's
/// `fun w => w == .<word>`).
fn rule(value: &Value) -> Option<AppRule> {
    if value.is_null() {
        return None;
    }
    let allows: fn(&Word) -> bool = match text(&value["allows"]) {
        "built" => allows_built,
        "handed" => allows_handed,
        other => panic!("a rule this test does not know: {other}"),
    };
    Some(AppRule::new(text(&value["name"]), allows))
}

/// Headers that count the reads asked of them.
struct Counting<'a> {
    inner: &'a TestHeaders,
    reads: Cell<u32>,
}

impl Headers for Counting<'_> {
    fn header_at(&self, height: u32) -> Result<Option<Header>, HeaderError> {
        self.reads.set(self.reads.get() + 1);
        self.inner.header_at(height)
    }
    fn tip_height(&self) -> Result<u32, HeaderError> {
        self.inner.tip_height()
    }
}

/// How a replay runs a row: each input through the machine the file names,
/// or every input through the doors (`Door`), where the Lean's
/// `stepRecheck_eq_step` states the two machines agree.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    AsWritten,
    Door,
}

/// What the replay of one trace gives.
enum Ran {
    /// The state, and the crate's errors along the trace.
    State(Box<State>, Vec<String>),
    /// Under `Mode::Door`, a step outside `stepRecheck_eq_step`'s premise:
    /// a `conflicted` word met a chain event or a recheck, or an `abandoned`
    /// one a take.
    Uncovered(String),
}

/// A row's start: `init`, the tracked transaction's birth, or `merged.<word>`,
/// the row a store's merge writes, that word and nothing else. No public item
/// writes a word alone, so the second is read from its compact bytes.
fn start(name: &str, tracked: &str) -> State {
    let s = State::new(tracked);
    let (tag, word) = match name {
        "init" => return s,
        "merged.built" => (1, Word::Built),
        "merged.announced" => (2, Word::Announced),
        "merged.seen" => (3, Word::Seen),
        "merged.abandoned" => (8, Word::Abandoned),
        other => panic!("a start this test does not know: {other}"),
    };
    // The version, the txid's 33 bytes, then the word's tag.
    let mut bytes = s.to_compact();
    bytes[34] = tag;
    let s = State::from_compact(&bytes).unwrap();
    assert_eq!((s.word(), s.last_hint_at()), (&word, None));
    s
}

/// The context of a replay.
struct Ctx<'a> {
    names: &'a Names,
    headers: &'a BTreeMap<String, TestHeaders>,
    roots: &'a BTreeMap<String, String>,
    start: &'a str,
    params: &'a str,
    machine: &'a str,
    mode: Mode,
}

impl Ctx<'_> {
    /// The run of a trace from the row's start.
    fn run(&self, trace: &Value) -> Result<Ran, String> {
        let mut s = start(self.start, &self.names.tracked);
        let mut errors = vec![];
        for step in trace.as_array().unwrap() {
            let h = &self.headers[text(&step[0])];
            let i = input(self.names, &step[1])?;
            let m = step.get(2).map_or(self.machine, text);
            let params = match self.mode {
                Mode::AsWritten => machine(m, self.params),
                Mode::Door => {
                    let door_takes =
                        matches!(i, Input::Evidence(Evidence::Chain(_) | Evidence::Recheck));
                    let take = matches!(
                        &i,
                        Input::Hint(Hint {
                            status: HintStatus::Accepted
                                | HintStatus::Seen
                                | HintStatus::MempoolPresent { .. },
                            ..
                        })
                    );
                    let met = match s.word() {
                        Word::Conflicted { .. } if door_takes => Some("a conflicted"),
                        Word::Abandoned if take => Some("an abandoned"),
                        _ => None,
                    };
                    if let Some(met) = met {
                        return Ok(Ran::Uncovered(format!("{met} word meets {}", step[1])));
                    }
                    machine("recheck", self.params)
                }
            };
            if let Err(e) = s.step(&params, h, i.clone()) {
                errors.push(format!("the step {} answered {e:?}", step[1]));
            }
        }
        Ok(Ran::State(Box::new(s), errors))
    }

    /// What a row expects, against the state after its trace: `Ok(false)`
    /// when a compared trace is uncovered, `Err` the divergence.
    fn judge(&self, s: &State, expect: &Value) -> Result<bool, String> {
        let names = self.names;
        let expect = expect.as_object().unwrap();
        assert_eq!(expect.len(), 1, "a row asserts one thing");
        let (what, want) = expect.iter().next().unwrap();
        let other = |trace: &Value| -> Result<Option<State>, String> {
            match self.run(trace)? {
                Ran::State(t, _) => Ok(Some(*t)),
                Ran::Uncovered(_) => Ok(None),
            }
        };
        let view = |s: &State| {
            (
                s.word().chain().cloned(),
                s.evidence().cloned(),
                s.suspect(),
            )
        };
        let ok = match what.as_str() {
            "word" => word_is(names, s.word(), want),
            "handed_to" => {
                let list: Vec<HandedTo> = want
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|p| HandedTo::new(text(&p[0]), num(&p[1])))
                    .collect();
                s.handed_to() == list.as_slice()
            }
            "reask" => s.reask() == reask(names, want).as_ref(),
            "prior" => match want {
                Value::Null => s.prior().is_none(),
                w => s.prior() == Some(&word(names, w)),
            },
            "suspect" => s.suspect() == want.as_bool().unwrap(),
            "retaken" => s.retaken() == want.as_bool().unwrap(),
            "last_hint_at" => s.last_hint_at() == want.as_u64(),
            "unsaid_at" => s.unsaid_at() == want.as_u64(),
            "hints" => {
                let list: Vec<Hint> = want
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|h| hint_of(names, h.as_array().unwrap()))
                    .collect();
                s.hints() == list.as_slice()
            }
            "rivals_gone" => {
                let marks: Vec<bool> = s.rivals().iter().map(Competitor::gone).collect();
                let want: Vec<bool> = want
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|b| b.as_bool().unwrap())
                    .collect();
                marks == want
            }
            "rivals" => {
                let want = want.as_array().unwrap();
                s.rivals().len() == want.len()
                    && s.rivals().iter().zip(want).all(|(r, w)| {
                        let checked = match (&w[1], r.checked()) {
                            (Value::Null, None) => true,
                            (p, Some(c)) if !p.is_null() => {
                                let roots = |n: &Value| self.root(text(n));
                                c.height() == height(&p["height"])
                                    && c.root() == roots(&p["root"])
                                    && c.proof().txid() == names.id(text(&p["leaf"]))
                                    && c.header().hash == block_hash(text(&p["block"]))
                                    && c.header().merkle_root == roots(&p["header_root"])
                            }
                            _ => false,
                        };
                        r.txid() == names.id(text(&w[0])) && checked && r.gone() == w[2]
                    })
            }
            "state_equals" => match other(want)? {
                Some(t) => *s == t,
                None => return Ok(false),
            },
            "evidence_equals" => match other(want)? {
                Some(t) => s.evidence() == t.evidence(),
                None => return Ok(false),
            },
            "view_equals" | "view_differs" => match other(want)? {
                Some(t) => (view(s) == view(&t)) == (what == "view_equals"),
                None => return Ok(false),
            },
            "state_with_reask" => match other(&want["trace"])? {
                Some(t) => {
                    s.reask() == reask(names, &want["reask"]).as_ref()
                        && s.txid() == t.txid()
                        && s.word() == t.word()
                        && s.evidence() == t.evidence()
                        && s.suspect() == t.suspect()
                        && s.hints() == t.hints()
                        && s.last_hint_at() == t.last_hint_at()
                        && s.handed_to() == t.handed_to()
                        && s.rivals() == t.rivals()
                        && s.prior() == t.prior()
                        && s.tx_len() == t.tx_len()
                        && s.retaken() == t.retaken()
                        && s.unsaid_at() == t.unsaid_at()
                }
                None => return Ok(false),
            },
            "conflict_reads" => {
                let h = Counting {
                    inner: &self.headers["h0"],
                    reads: Cell::new(0),
                };
                let mut t = s.clone();
                let _ = t.step(
                    &machine("recheck", self.params),
                    &h,
                    Input::Evidence(Evidence::Recheck),
                );
                u64::from(h.reads.get()) == num(want)
            }
            "spendable" => {
                let h = &self.headers[text(&want["headers"])];
                let ds = Doubts::cold(h.tip);
                let rule = rule(&want["rule"]);
                let params = machine(self.machine, self.params);
                let answer = doubts::spendable_eff(&params, h, &ds, rule.as_ref(), s);
                answer == Ok(want["answer"].as_bool().unwrap())
            }
            other => panic!("an assertion this test does not know: {other}"),
        };
        if ok {
            Ok(true)
        } else {
            Err(format!("{what}: expected {want}, the state {s:?}"))
        }
    }

    fn root(&self, name: &str) -> String {
        self.roots[name].clone()
    }
}

/// The tally of one replay.
#[derive(Default)]
struct Tally {
    /// Rows run, by machine.
    ran: BTreeMap<String, usize>,
    divergences: Vec<String>,
    unspellable: Vec<String>,
    /// Under `Mode::Door`, the rows `stepRecheck_eq_step` does not cover.
    uncovered: Vec<String>,
    /// The crate's errors along the rows, by row.
    errors: Vec<String>,
}

/// Every row of `groups` the file runs, each under its own machine (or,
/// under `Mode::Door`, the rows of the latch through the door).
fn replay(groups: &[&str], mode: Mode) -> Tally {
    let file = rows_file();
    assert_eq!(file["schema"], "bsv-tracker-rows/1");
    let names = names(&file);
    let roots = roots(&file, &names);
    let headers = headers(&file, &roots);
    let listed: BTreeMap<&str, &str> = UNSPELLABLE.into_iter().collect();
    let mut seen = BTreeSet::new();
    let mut tally = Tally::default();
    for row in file["rows"].as_array().unwrap() {
        let name = text(&row["name"]);
        assert!(seen.insert(name), "{name}: named twice");
        assert!(row["lean"].as_str().is_some_and(|l| !l.is_empty()));
        let group = text(&row["group"]);
        if !groups.contains(&group) {
            continue;
        }
        let m = text(&row["machine"]);
        if mode == Mode::Door && m != "step" {
            continue;
        }
        *tally.ran.entry(m.to_owned()).or_default() += 1;
        if let Some(why) = listed.get(name) {
            tally.unspellable.push(format!("{name}: {why}"));
            continue;
        }
        let ctx = Ctx {
            names: &names,
            headers: &headers,
            roots: &roots,
            start: text(&row["start"]),
            params: row.get("params").map_or("P", text),
            machine: m,
            mode,
        };
        let verdict = ctx.run(&row["trace"]).and_then(|ran| match ran {
            Ran::Uncovered(why) => Ok(Some(why)),
            Ran::State(s, errors) => {
                if !errors.is_empty() {
                    if group == "handed" {
                        return Err(errors.join("; "));
                    }
                    tally.errors.push(format!("{name}: {}", errors.join("; ")));
                }
                ctx.judge(&s, &row["expect"])
                    .map(|covered| (!covered).then(|| "a compared trace is uncovered".to_owned()))
            }
        });
        match verdict {
            Ok(None) => {}
            Ok(Some(why)) => tally.uncovered.push(format!("{name}: {why}")),
            Err(why) => tally
                .divergences
                .push(format!("{name} ({}): {why}", text(&row["lean"]))),
        }
    }
    // The rows that ran, against the file's own counts, group by group and in
    // sum; through the door, the latch's alone.
    let mut stated: BTreeMap<String, usize> = BTreeMap::new();
    for group in groups {
        let want: BTreeMap<String, usize> =
            serde_json::from_value(file["counts"][group].clone()).unwrap();
        let mut got = BTreeMap::new();
        for row in file["rows"].as_array().unwrap() {
            if row["group"] == *group {
                *got.entry(text(&row["machine"]).to_owned()).or_default() += 1;
            }
        }
        assert_eq!(got, want, "the file's counts of {group}");
        for (m, n) in want {
            *stated.entry(m).or_default() += n;
        }
    }
    if mode == Mode::Door {
        stated.retain(|m, _| m == "step");
    }
    assert_eq!(tally.ran, stated, "the rows run");
    tally
}

/// The names a list of `name: why` lines opens with.
fn named(lines: &[String]) -> Vec<&str> {
    lines
        .iter()
        .map(|l| l.split(": ").next().unwrap())
        .collect()
}

fn print(tally: &Tally) {
    for line in &tally.unspellable {
        println!("not spelled: {line}");
    }
    for line in &tally.errors {
        println!("the crate's error beside the state: {line}");
    }
    for line in &tally.uncovered {
        println!("not covered by stepRecheck_eq_step: {line}");
    }
    for line in &tally.divergences {
        println!("divergence: {line}");
    }
}

/// The rows of the word `handed`, under the machine without the recheck.
#[test]
fn rows_of_record_handed() {
    let tally = replay(&["handed"], Mode::AsWritten);
    print(&tally);
    let ran = tally.ran.get("step").copied().unwrap_or(0);
    println!(
        "rows_of_record_handed: {ran} rows under step, {} divergences, {} not spelled",
        tally.divergences.len(),
        tally.unspellable.len()
    );
    assert_eq!(tally.ran.len(), 1);
    assert!(tally.divergences.is_empty(), "{:#?}", tally.divergences);
    assert!(tally.unspellable.is_empty());
}

/// Every group but the word's, each row under its own machine; then every row
/// of the latch in the file (the word's among them) a second time through the
/// doors, where the Lean's `stepRecheck_eq_step` states the two machines
/// agree: no step of the row's trace, nor of a trace it compares with, is a
/// chain event or a recheck on a `conflicted` word or a take on an
/// `abandoned` one. The rows it does not cover are `UNCOVERED`.
///
/// No row of the file starts from a state stored before the record existed
/// (each starts at `State.init "T"` or at a word with no conflict), so no row is one the crate answers
/// ahead of the Lean (its named join, `docs/VERIFICATION.md`): the count of
/// such rows is printed, and is 0.
#[test]
fn rows_of_record_recheck() {
    let groups = [
        "handed", "recheck", "leaf", "crate", "take", "subject", "clock",
    ];
    let file = rows_file();
    let counted: BTreeSet<&str> = file["counts"]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(counted, BTreeSet::from(groups), "a group nobody replays");
    let tally = replay(&groups[1..], Mode::AsWritten);
    print(&tally);
    let under = |m: &str| tally.ran.get(m).copied().unwrap_or(0);
    let ran: usize = tally.ran.values().sum();
    println!(
        "rows_of_record_recheck: {ran} rows, {} under recheck and {} under step, {} divergences, {} not spelled, 0 ahead of the Lean",
        under("recheck"),
        under("step"),
        tally.divergences.len(),
        tally.unspellable.len()
    );
    assert!(tally.divergences.is_empty(), "{:#?}", tally.divergences);
    let unspellable = UNSPELLABLE.map(|(name, _)| name);
    assert_eq!(named(&tally.unspellable), unspellable);

    let door = replay(&groups, Mode::Door);
    print(&door);
    let ran = door.ran.get("step").copied().unwrap_or(0);
    let spelled = ran - door.unspellable.len();
    println!(
        "rows_of_record_latch_through_the_door: {} of {ran} rows of the latch covered by stepRecheck_eq_step and replayed under recheck, {} not covered, {} divergences, {} not spelled",
        spelled - door.uncovered.len(),
        door.uncovered.len(),
        door.divergences.len(),
        door.unspellable.len()
    );
    assert_eq!(named(&door.uncovered), UNCOVERED);
    assert!(door.divergences.is_empty(), "{:#?}", door.divergences);
}
