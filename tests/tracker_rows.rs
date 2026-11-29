//! The tracker machine's rows of record: `tests/vectors/tracker/rows_of_record.json`,
//! each row one `#guard` of bsv-stack-lean's `lean/Tracker.lean` (the file's
//! `source` names the commit and the namespace), replayed through the crate's
//! public items. No row is a journal row.
//!
//! A row names the machine it runs under, a start, a trace of inputs each
//! under named headers, and what the `#guard` asserts of the state after the
//! last input: its word, its list of instances, its re-ask, its equality with
//! another trace's state, or the spend guard's answer. The tracked
//! transaction is a txid nobody has bytes for, so its own proof is stated
//! (`common::proof`); a competitor's proof is built from the competitor's own
//! bytes (`common::competitor`), and its id is the hash of those bytes. A
//! root named in the headers is the root of the file's proof that names it.
//!
//! A row the crate's public items cannot spell is listed by name with its
//! reason in `UNSPELLABLE` and printed; none of the rows of the word is.
// The lint bar binds the library; a test may unwrap, and its fixtures fail loudly
// (bsv-stack-lean #134).
#![allow(
    clippy::pedantic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic
)]
mod common;
use bsv_tracker::doubts::{self, AppRule, Doubts};
use bsv_tracker::*;
use common::*;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

const ROWS_OF_RECORD: &str = include_str!("vectors/tracker/rows_of_record.json");

/// The rows the crate's public items cannot spell, by name, with the reason.
/// The rows of the word hold none.
const UNSPELLABLE: [(&str, &str); 0] = [];

/// The sibling every proof of the file is built with: one level, so a proof's
/// root is fixed by its txid and its height.
const SIBLING: u64 = 1_000;

/// The source's `P`: `ageThreshold := 10, spendDepth := 1`.
fn machine(name: &str) -> Params {
    match name {
        "step" => Params::new(10, 1),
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

/// The file's names: the tracked transaction and the competitors.
struct Names {
    tracked: String,
}

impl Names {
    /// A name's id: the tracked transaction's txid, or a competitor's hash.
    fn id(&self, name: &str) -> String {
        match name {
            "T" => self.tracked.clone(),
            _ => txid_of(&tx_bytes(competitor_n(name), 191)),
        }
    }
}

/// A competitor's bytes are `tx_bytes(n, 191)`, `n` by its name.
fn competitor_n(name: &str) -> u64 {
    match name {
        "X" => 2,
        "Z" => 3,
        other => panic!("a competitor this test does not know: {other}"),
    }
}

/// The proof a row's input names, through the tests' shared helpers: the
/// tracked transaction's own proof stated, a competitor's from its bytes.
/// `None` when its leaf is not the name it is offered for.
fn proof_of_name(names: &Names, name: &str, height: u32, leaf: &str) -> Option<Proof> {
    if leaf != name {
        return None;
    }
    Some(match name {
        "T" => proof(&names.tracked, height, SIBLING),
        c => competitor(competitor_n(c), height, SIBLING),
    })
}

/// Every named root: the root of the file's proof that names it, else (a
/// root no proof reduces to) a value no proof of the file computes.
fn roots(file: &Value, names: &Names) -> BTreeMap<String, String> {
    let mut roots: BTreeMap<String, String> = BTreeMap::new();
    for row in file["rows"].as_array().unwrap() {
        for step in row["trace"].as_array().unwrap() {
            let input = step[1].as_array().unwrap();
            let (name, h, root, leaf) = match text(&input[0]) {
                "proof" => ("T", &input[1], &input[2], &input[3]),
                "competitor" => (text(&input[1]), &input[2], &input[3], &input[4]),
                _ => continue,
            };
            let Some(p) = proof_of_name(names, name, height(h), text(leaf)) else {
                continue;
            };
            let computed = p.root().unwrap();
            let held = roots
                .entry(text(root).to_owned())
                .or_insert(computed.clone());
            assert_eq!(held, &computed, "{}: one name, two roots", text(root));
        }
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
    let mut blocks: BTreeMap<String, u64> = BTreeMap::new();
    let mut out = BTreeMap::new();
    for (name, spec) in file["headers"].as_object().unwrap() {
        let mut h = TestHeaders {
            tip: height(&spec["tip"]),
            ..TestHeaders::default()
        };
        for entry in spec["at"].as_array().unwrap() {
            let next = 7_000 + blocks.len() as u64;
            let block = *blocks.entry(text(&entry[1]).to_owned()).or_insert(next);
            h.headers.insert(
                height(&entry[0]),
                Header {
                    hash: hash(block),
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
            competitors: payload
                .as_array()
                .unwrap()
                .iter()
                .map(|c| names.id(text(c)))
                .collect(),
        },
        other => panic!("a hint status this test does not know: {other}"),
    }
}

fn hint_of(names: &Names, value: &[Value]) -> Hint {
    let source = text(&value[0]);
    Hint::new(source, status(names, &value[1], source), num(&value[2]))
}

/// One input of a row, or `Err` naming why the crate cannot spell it.
fn input(names: &Names, value: &Value) -> Result<Input, String> {
    let a = value.as_array().expect("an input is an array");
    let host = |action| Ok(Input::Host(action));
    match text(&a[0]) {
        "build" => host(HostAction::Build),
        "abandon" => host(HostAction::Abandon),
        "endHold" => host(HostAction::EndHold),
        "tick" => host(HostAction::Tick(num(&a[1]))),
        "hand" => host(HostAction::HandOver {
            instance: text(&a[1]).to_owned(),
            at: num(&a[2]),
        }),
        "discharge" => host(HostAction::Discharge {
            instance: text(&a[1]).to_owned(),
        }),
        "hint" => Ok(Input::Hint(hint_of(names, &a[1..]))),
        "proof" => proof_of_name(names, "T", height(&a[1]), text(&a[3]))
            .map(|p| Input::Evidence(Evidence::Proof(p)))
            .ok_or_else(|| format!("a proof of another leaf than the tracked: {value}")),
        "competitor" => proof_of_name(names, text(&a[1]), height(&a[2]), text(&a[4]))
            .map(|p| Input::Evidence(Evidence::Competitor(p)))
            .ok_or_else(|| {
                format!("a competitor named with another leaf's proof: the crate names a competitor by its proof's own txid: {value}")
            }),
        "verdict" => {
            let (kind, payload) = a[1].as_object().unwrap().iter().next().unwrap();
            Ok(Input::Evidence(Evidence::Verdict(match kind.as_str() {
                "rejected" => NodeVerdict::Rejected {
                    reason: text(payload).to_owned(),
                },
                "conflicted" => NodeVerdict::Conflicted {
                    competitors: payload
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|c| names.id(text(c)))
                        .collect(),
                },
                other => panic!("a verdict this test does not know: {other}"),
            })))
        }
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
            competitors: payload
                .as_array()
                .unwrap()
                .iter()
                .map(|c| names.id(text(c)))
                .collect(),
        },
        other => panic!("a word this test does not know: {other}"),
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

/// The run of a trace from the tracked transaction's birth. A step's error
/// is a divergence: no row of the word answers one.
fn run(
    names: &Names,
    headers: &BTreeMap<String, TestHeaders>,
    params: &Params,
    trace: &Value,
) -> Result<State, String> {
    let mut s = State::new(&names.tracked);
    for step in trace.as_array().unwrap() {
        let h = &headers[text(&step[0])];
        let i = input(names, &step[1])?;
        s.step(params, h, i.clone())
            .map_err(|e| format!("the step {i:?} answered {e:?}"))?;
    }
    Ok(s)
}

/// What a row expects, against the state after its trace: `Err` names the
/// divergence.
fn judge(
    names: &Names,
    headers: &BTreeMap<String, TestHeaders>,
    params: &Params,
    s: &State,
    expect: &Value,
) -> Result<(), String> {
    let expect = expect.as_object().unwrap();
    assert_eq!(expect.len(), 1, "a row asserts one thing");
    let (what, want) = expect.iter().next().unwrap();
    let ok = match what.as_str() {
        "word" => *s.word() == word(names, want),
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
        "state_equals" => *s == run(names, headers, params, want)?,
        "spendable" => {
            let h = &headers[text(&want["headers"])];
            let ds = Doubts::cold(h.tip);
            let rule = rule(&want["rule"]);
            let answer = doubts::spendable_eff(params, h, &ds, rule.as_ref(), s);
            answer == Ok(want["answer"].as_bool().unwrap())
        }
        other => panic!("an assertion this test does not know: {other}"),
    };
    if ok {
        Ok(())
    } else {
        Err(format!("{what}: expected {want}, the state {s:?}"))
    }
}

/// Every row the file runs under `machine`: `(rows, divergences, unspellable)`.
fn replay(machine_name: &str) -> (usize, Vec<String>, Vec<String>) {
    let file: Value = serde_json::from_str(ROWS_OF_RECORD).unwrap();
    assert_eq!(file["schema"], "bsv-tracker-rows/1");
    let names = Names { tracked: hash(1) };
    let roots = roots(&file, &names);
    let headers = headers(&file, &roots);
    let params = machine(machine_name);
    let listed: BTreeMap<&str, &str> = UNSPELLABLE.into_iter().collect();
    let mut seen = BTreeSet::new();
    let (mut ran, mut divergences, mut unspellable) = (0, vec![], vec![]);
    for row in file["rows"].as_array().unwrap() {
        let name = text(&row["name"]);
        assert!(seen.insert(name), "{name}: named twice");
        assert_eq!(
            row["start"], "init",
            "{name}: a start this test does not know"
        );
        assert!(row["lean"].as_str().is_some_and(|l| !l.is_empty()));
        if row["machine"] != machine_name {
            continue;
        }
        ran += 1;
        if let Some(why) = listed.get(name) {
            unspellable.push(format!("{name}: {why}"));
            continue;
        }
        let verdict = run(&names, &headers, &params, &row["trace"])
            .and_then(|s| judge(&names, &headers, &params, &s, &row["expect"]));
        if let Err(why) = verdict {
            divergences.push(format!("{name} ({}): {why}", text(&row["lean"])));
        }
    }
    assert_eq!(
        Some(ran as u64),
        file["counts"][machine_name].as_u64(),
        "the file's count under {machine_name}"
    );
    (ran, divergences, unspellable)
}

/// The rows of the word `handed`, under the machine without the recheck.
#[test]
fn rows_of_record_handed() {
    let (ran, divergences, unspellable) = replay("step");
    for line in &unspellable {
        println!("not spelled: {line}");
    }
    for line in &divergences {
        println!("divergence: {line}");
    }
    println!(
        "rows_of_record_handed: {ran} rows under step, {} divergences, {} not spelled",
        divergences.len(),
        unspellable.len()
    );
    assert_eq!(ran, 46, "the rows of the word hold 46 rows");
    assert!(divergences.is_empty(), "{divergences:#?}");
    assert!(unspellable.is_empty());
}
