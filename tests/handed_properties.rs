//! The word `handed`'s theorems as randomized statements, each test named
//! for the Lean theorem it mirrors: `lean/Tracker.lean` of bsv-stack-lean at
//! `66c54151`, the section "The word `handed`" and the statements it names,
//! as they stand there (`docs/VERIFICATION.md`, "The word `handed`'s tests of
//! record", is the table). 256 reproducible cases per test, using an explicit
//! ChaCha seed and no failure persistence, network, clock or storage, as
//! `tests/properties.rs`. No case is a journal row.
//!
//! Every state is reached by a random trace from the tracked transaction's
//! birth (`Subject`: a txid alone, or bytes of 63, 64, 65 or 191, born
//! measured or from its txid) over the machine without the recheck of
//! `conflicted` (the Lean's `step`, `State::step`): the three acts of the
//! hand-over (to three instances, a discharge of one of them or of one never
//! handed to, the end of a hold) at the trace's clock, every other host act,
//! every hint status, the subject's own proof by either constructor with and
//! without its header, a competitor's proof from its bytes, both node
//! verdicts, chain events, a recheck and the measure. A statement of one act
//! (the Lean's `onHost` and `onHint`) is asked of that act played on a copy
//! of every state of the trace; a statement of one step is asked of every
//! step of it; an invariant of every state of it.
//!
//! The Lean's `buildWord`, `abandonWord`, `handWord`, `endHoldWord`,
//! `oldestHandOver` and `Word.chainClaim` are not items of the crate; each is
//! mirrored here as a local function under its name.
// The lint bar binds the library; a test may unwrap, and its fixtures fail loudly
// (bsv-stack-lean #134). A test carries its Lean theorem's name, case and all.
#![allow(
    non_snake_case,
    clippy::pedantic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic
)]
mod common;
use bsv_tracker::*;
use common::*;
use proptest::prelude::*;
use proptest::test_runner::{Config, RngAlgorithm, TestCaseError, TestRng, TestRunner};
use std::cell::Cell;

fn runner() -> TestRunner {
    TestRunner::new_with_rng(
        Config {
            cases: 256,
            failure_persistence: None,
            ..Config::default()
        },
        TestRng::deterministic_rng(RngAlgorithm::ChaCha),
    )
}

/// The age threshold of the draw: short, so the trace's clock reaches it.
const AGE: u64 = 10;

fn params() -> Params {
    Params::new(AGE, 1)
}

// ---------------------------------------------------------------------------
// The Lean's word functions, mirrored
// ---------------------------------------------------------------------------

fn buildWord(w: &Word) -> Word {
    match w {
        Word::Unknown => Word::Built,
        w => w.clone(),
    }
}

fn abandonWord(w: &Word) -> Word {
    match w {
        Word::Unknown | Word::Built => Word::Abandoned,
        w => w.clone(),
    }
}

fn handWord(w: &Word) -> Word {
    match w {
        Word::Unknown | Word::Built => Word::Handed,
        w => w.clone(),
    }
}

fn endHoldWord(w: &Word) -> Word {
    match w {
        Word::Unknown | Word::Built | Word::Handed => Word::Abandoned,
        w => w.clone(),
    }
}

fn oldestHandOver(s: &State) -> Option<u64> {
    s.handed_to().iter().map(|h| h.at).min()
}

fn chainClaim(w: &Word) -> bool {
    w.chain().is_some()
}

// ---------------------------------------------------------------------------
// The draw
// ---------------------------------------------------------------------------

/// A subject's kind, and per step: the act's code, two draws and the clock's
/// advance.
type Trace = (u8, Vec<(u8, u8, u8, u8)>);

fn trace() -> impl Strategy<Value = Trace> {
    (
        any::<u8>(),
        prop::collection::vec((0u8..30, any::<u8>(), any::<u8>(), 0u8..8), 1..80),
    )
}

/// Every hint status, by `code % 10`, from `source` at `observed`.
fn hint_of(code: u8, source: &str, height: u32, observed: u64) -> Hint {
    let status = match code % 10 {
        0 => HintStatus::Accepted,
        1 => HintStatus::Seen,
        2 => HintStatus::Mined { height },
        3 => HintStatus::StaleBlock,
        4 => HintStatus::Rejected {
            reason: "476".into(),
        },
        5 => HintStatus::DoubleSpend {
            competitors: vec![competitor(2, height, 30).txid().to_owned()],
        },
        6 => HintStatus::OrphanMempool,
        7 => HintStatus::MempoolPresent {
            source: source.to_owned(),
        },
        8 => HintStatus::Unknown,
        _ => HintStatus::Accepted,
    };
    Hint::new(source, status, observed)
}

/// The world of one trace: the subject, its state, the headers and the clock.
struct World {
    subject: Subject,
    s: State,
    h: TestHeaders,
    clock: u64,
}

/// One act of the trace, or (`None`) the measure act, which is a method of
/// the state and no input. Host acts and the hand-over's acts are drawn
/// often, so the trace reaches `handed` and leaves it every way.
fn input(w: &mut World, code: u8, a: u8, b: u8) -> Option<Input> {
    w.h.fault = false;
    let height = u32::from(b % 12) + 1;
    let sibling = u64::from(a % 4) + 20;
    let at = w.clock;
    let own = w.subject.own(height, sibling, a);
    let other = competitor(2, height, sibling);
    Some(match code {
        0 => Input::Host(HostAction::Build),
        1 => Input::Host(HostAction::Abandon),
        2 => Input::Host(HostAction::SpendAttempt),
        3 => Input::Host(HostAction::Tick(at)),
        4..=9 => Input::Host(hand_act(a, at)),
        10..=13 => Input::Hint(hint_of(a, INSTANCES[usize::from(b) % 3], height, at)),
        14 => {
            w.h.insert(&own, u64::from(height));
            Input::Evidence(Evidence::Proof(own))
        }
        15 => Input::Evidence(Evidence::Proof(own)),
        16 => {
            w.h.insert(&other, u64::from(height));
            Input::Evidence(Evidence::Competitor(other))
        }
        17 => Input::Evidence(Evidence::Verdict(NodeVerdict::Rejected {
            reason: format!("node-{a}"),
        })),
        18 => Input::Evidence(Evidence::Verdict(NodeVerdict::Conflicted {
            competitors: vec![hash(50 + u64::from(a % 3))],
        })),
        19 => Input::Evidence(Evidence::Chain(reorg(height))),
        20 => Input::Evidence(Evidence::Chain(fork(height))),
        21 => Input::Evidence(Evidence::Chain(tip(height, 90))),
        22 => {
            w.h.move_root(height, u64::from(height) + 500);
            Input::Evidence(Evidence::Recheck)
        }
        23 => {
            w.h.fault = true;
            Input::Evidence(Evidence::Recheck)
        }
        // A tick at which the oldest hand-over is due, drawn often so that a
        // pending `reannounce` meets every later act.
        24..=28 => Input::Host(HostAction::Tick(at + AGE)),
        _ => return None,
    })
}

/// One step of a trace: the state on both sides of it and what was played.
struct Step<'a> {
    before: &'a State,
    input: &'a Option<Input>,
    after: &'a State,
    h: &'a TestHeaders,
    clock: u64,
    a: u8,
    b: u8,
    /// The trace's opening step, whose `before` is the birth.
    opening: bool,
}

/// Run 256 traces and hand every step to `check`.
fn each_step(check: impl Fn(&Step<'_>) -> Result<(), TestCaseError>) {
    runner()
        .run(&trace(), |(kind, trace)| {
            let subject = Subject::of(kind);
            let s = subject.state();
            let mut w = World {
                subject,
                s,
                h: TestHeaders::default(),
                clock: 0,
            };
            for (n, (code, a, b, dt)) in trace.into_iter().enumerate() {
                w.clock += u64::from(dt);
                let i = input(&mut w, code, a, b);
                let before = w.s.clone();
                let _ = match &i {
                    Some(i) => w.s.step(&params(), &w.h, i.clone()),
                    None => w.subject.measure(&mut w.s),
                };
                check(&Step {
                    before: &before,
                    input: &i,
                    after: &w.s,
                    h: &w.h,
                    clock: w.clock,
                    a,
                    b,
                    opening: n == 0,
                })?;
            }
            Ok(())
        })
        .unwrap();
}

/// Every state a trace reaches, the birth included, with the step's draws.
fn each_state(check: impl Fn(&Step<'_>) -> Result<(), TestCaseError>) {
    each_step(|e| {
        if e.opening {
            check(&Step {
                after: e.before,
                ..*e
            })?;
        }
        check(e)
    });
}

/// `act` played on a copy of `s` under the draw's parameters.
fn play(s: &State, h: &TestHeaders, act: Input) -> State {
    let mut t = s.clone();
    let _ = t.step(&params(), h, act);
    t
}

fn hand_over(instance: &str, at: u64) -> Input {
    Input::Host(HostAction::HandOver {
        instance: instance.into(),
        at,
    })
}

fn discharge(instance: &str) -> Input {
    Input::Host(HostAction::Discharge {
        instance: instance.into(),
    })
}

/// The instance a statement hands over to: one of the three, by the draw.
fn instance(e: &Step<'_>) -> &'static str {
    INSTANCES[usize::from(e.a) % 3]
}

/// A statement's premise met at least once over the 256 traces.
fn reached(what: &str, n: &Cell<u32>) {
    assert!(n.get() > 0, "{what}: the premise is never met");
}

// ---------------------------------------------------------------------------
// The hand-over
// ---------------------------------------------------------------------------

/// Statement 7: a hand-over from `unknown` or `built` writes `handed` and
/// names the instance with its time.
#[test]
fn handOver_writes_handed() {
    let n = Cell::new(0);
    each_state(|e| {
        if matches!(e.after.word(), Word::Unknown | Word::Built) {
            n.set(n.get() + 1);
            let t = play(e.after, e.h, hand_over(instance(e), e.clock));
            prop_assert_eq!(t.word(), &Word::Handed);
            prop_assert!(t.handed_to().contains(&HandedTo::new(instance(e), e.clock)));
        }
        Ok(())
    });
    reached("unknown or built", &n);
}

/// A hand-over on `handed` keeps the word and adds the instance or renews its
/// time.
#[test]
fn handOver_renews() {
    let (n, renewed) = (Cell::new(0), Cell::new(0));
    each_state(|e| {
        if e.after.word() == &Word::Handed {
            n.set(n.get() + 1);
            let i = instance(e);
            if e.after.handed_to().iter().any(|h| h.instance == i) {
                renewed.set(renewed.get() + 1);
            }
            let t = play(e.after, e.h, hand_over(i, e.clock + 1));
            prop_assert_eq!(t.word(), &Word::Handed);
            prop_assert!(t.handed_to().contains(&HandedTo::new(i, e.clock + 1)));
            // One entry per named instance.
            prop_assert_eq!(t.handed_to().iter().filter(|h| h.instance == i).count(), 1);
        }
        Ok(())
    });
    reached("handed", &n);
    reached("handed to the instance already", &renewed);
}

/// A hand-over writes no other word: from every word but `unknown` and
/// `built` the word is as it was.
#[test]
fn handOver_writes_no_other_word() {
    let n = Cell::new(0);
    each_state(|e| {
        if !matches!(e.after.word(), Word::Unknown | Word::Built) {
            n.set(n.get() + 1);
            let t = play(e.after, e.h, hand_over(instance(e), e.clock));
            prop_assert_eq!(t.word(), e.after.word());
        }
        Ok(())
    });
    reached("neither unknown nor built", &n);
}

/// A hand-over clears a pending `reannounce`, which stands beside `handed`
/// alone (`ReannounceOnlyWhereHanded`; `tests/recheck_properties.rs`,
/// `reannounceOnly_runRecheck`, asks it over both machines).
#[test]
fn handOver_clears_reannounce() {
    let n = Cell::new(0);
    each_state(|e| {
        if e.after.reask() == Some(&Reask::Reannounce) {
            n.set(n.get() + 1);
            prop_assert_eq!(e.after.word(), &Word::Handed);
            let t = play(e.after, e.h, hand_over(instance(e), e.clock));
            prop_assert_eq!(t.reask(), None);
        }
        Ok(())
    });
    reached("a pending reannounce", &n);
}

/// Statement 11: an abandoned template is never announced: the hand-over
/// leaves the state the same state.
#[test]
fn abandoned_never_handed() {
    let n = Cell::new(0);
    each_state(|e| {
        if e.after.word() == &Word::Abandoned {
            n.set(n.get() + 1);
            let t = play(e.after, e.h, hand_over(instance(e), e.clock));
            prop_assert_eq!(&t, e.after);
        }
        Ok(())
    });
    reached("abandoned", &n);
}

/// Statement 6: the abort is refused once the bytes were handed over.
#[test]
fn abandon_refused_once_handed() {
    let n = Cell::new(0);
    each_state(|e| {
        if e.after.word() == &Word::Handed {
            n.set(n.get() + 1);
            let t = play(e.after, e.h, Input::Host(HostAction::Abandon));
            prop_assert_eq!(t.word(), &Word::Handed);
        }
        Ok(())
    });
    reached("handed", &n);
}

// ---------------------------------------------------------------------------
// The discharge and the end of a hold
// ---------------------------------------------------------------------------

/// Statement 8: the discharge of the only instance held returns `handed` to
/// `built`.
#[test]
fn discharge_returns_built() {
    let n = Cell::new(0);
    each_state(|e| {
        if e.after.word() == &Word::Handed {
            let i = e.after.handed_to()[0].instance.clone();
            if e.after.handed_to().iter().all(|h| h.instance == i) {
                n.set(n.get() + 1);
                let t = play(e.after, e.h, discharge(&i));
                prop_assert_eq!(t.word(), &Word::Built);
            }
        }
        Ok(())
    });
    reached("handed to one instance", &n);
}

/// Statement 9: while another instance is held the word stays `handed`.
#[test]
fn discharge_keeps_while_held() {
    let n = Cell::new(0);
    each_state(|e| {
        let i = INSTANCES[usize::from(e.b) % 4];
        if e.after.word() == &Word::Handed && e.after.handed_to().iter().any(|h| h.instance != i) {
            n.set(n.get() + 1);
            let t = play(e.after, e.h, discharge(i));
            prop_assert_eq!(t.word(), &Word::Handed);
        }
        Ok(())
    });
    reached("another instance held", &n);
}

/// A discharge touches no word but `handed`: the state is the same state.
#[test]
fn discharge_spares_others() {
    let n = Cell::new(0);
    each_state(|e| {
        if e.after.word() != &Word::Handed {
            n.set(n.get() + 1);
            let t = play(e.after, e.h, discharge(INSTANCES[usize::from(e.b) % 4]));
            prop_assert_eq!(&t, e.after);
        }
        Ok(())
    });
    reached("not handed", &n);
}

/// The end of a hold writes `abandoned` from `unknown`, `built` and `handed`.
#[test]
fn endHold_ends() {
    let n = Cell::new(0);
    each_state(|e| {
        if matches!(e.after.word(), Word::Unknown | Word::Built | Word::Handed) {
            n.set(n.get() + 1);
            let t = play(e.after, e.h, Input::Host(HostAction::EndHold));
            prop_assert_eq!(t.word(), &Word::Abandoned);
        }
        Ok(())
    });
    reached("unknown, built or handed", &n);
}

/// The end of a hold is refused once an instance took the transaction or
/// evidence spoke: the state is the same state.
#[test]
fn endHold_refused_after_take() {
    let n = Cell::new(0);
    each_state(|e| {
        if !matches!(e.after.word(), Word::Unknown | Word::Built | Word::Handed) {
            n.set(n.get() + 1);
            let t = play(e.after, e.h, Input::Host(HostAction::EndHold));
            prop_assert_eq!(&t, e.after);
        }
        Ok(())
    });
    reached("taken or spoken for", &n);
}

// ---------------------------------------------------------------------------
// The clock
// ---------------------------------------------------------------------------

/// Statement 4 as corrected: on `handed` the re-ask is `reannounce`, due when
/// the oldest hand-over is one threshold old.
#[test]
fn handed_reannounces() {
    let n = Cell::new(0);
    each_state(|e| {
        if e.after.word() == &Word::Handed {
            n.set(n.get() + 1);
            let t0 = oldestHandOver(e.after).unwrap();
            let now = t0 + AGE + u64::from(e.a % 5);
            let t = play(e.after, e.h, Input::Host(HostAction::Tick(now)));
            prop_assert_eq!(t.reask(), Some(&Reask::Reannounce));
        }
        Ok(())
    });
    reached("handed", &n);
}

/// No re-ask is ever due on `built`, whatever the clock reads: the state is
/// the same state.
#[test]
fn built_never_ages() {
    let n = Cell::new(0);
    each_state(|e| {
        if e.after.word() == &Word::Built {
            n.set(n.get() + 1);
            for now in [e.clock, e.clock + AGE, e.clock + 1_000 * u64::from(e.a)] {
                let t = play(e.after, e.h, Input::Host(HostAction::Tick(now)));
                prop_assert_eq!(&t, e.after);
            }
        }
        Ok(())
    });
    reached("built", &n);
}

// ---------------------------------------------------------------------------
// The hints
// ---------------------------------------------------------------------------

/// Statement 3: from `handed` a courier's presence writes `announced`,
/// schedules no re-ask and clears a pending `reannounce`; any other pending
/// re-ask stays.
#[test]
fn presence_from_handed() {
    let (n, cleared) = (Cell::new(0), Cell::new(0));
    each_state(|e| {
        if e.after.word() == &Word::Handed {
            n.set(n.get() + 1);
            let k = hint_of(7, INSTANCES[usize::from(e.b) % 4], 1, e.clock);
            let t = play(e.after, e.h, Input::Hint(k));
            prop_assert_eq!(t.word(), &Word::Announced);
            let kept = e.after.reask().filter(|r| **r != Reask::Reannounce);
            if kept != e.after.reask() {
                cleared.set(cleared.get() + 1);
            }
            prop_assert_eq!(t.reask(), kept);
        }
        Ok(())
    });
    reached("handed", &n);
    reached("a pending reannounce", &cleared);
}

/// No hint lowers `handed`: after any hint the word is `handed`, `announced`
/// or `seen`.
#[test]
fn hint_never_lowers_handed() {
    let n = Cell::new(0);
    each_state(|e| {
        if e.after.word() == &Word::Handed {
            n.set(n.get() + 1);
            for code in 0..10 {
                let k = hint_of(code, INSTANCES[usize::from(e.b) % 4], 3, e.clock);
                let t = play(e.after, e.h, Input::Hint(k));
                prop_assert!(
                    matches!(t.word(), Word::Handed | Word::Announced | Word::Seen),
                    "{:?}",
                    t.word()
                );
            }
        }
        Ok(())
    });
    reached("handed", &n);
}

/// The hint tier is exactly what a hint may move: `built` or `handed` to
/// `announced`; `built`, `handed` or `announced` to `seen`; otherwise the word
/// is unchanged.
#[test]
fn hint_moves_only_hint_tier() {
    each_state(|e| {
        for code in 0..10 {
            let k = hint_of(code, INSTANCES[usize::from(e.b) % 4], 3, e.clock);
            let t = play(e.after, e.h, Input::Hint(k));
            let (w, v) = (e.after.word(), t.word());
            prop_assert!(
                v == w
                    || (matches!(w, Word::Built | Word::Handed) && v == &Word::Announced)
                    || (matches!(w, Word::Built | Word::Handed | Word::Announced)
                        && v == &Word::Seen),
                "{:?} to {:?}",
                w,
                v
            );
        }
        Ok(())
    });
}

// ---------------------------------------------------------------------------
// The steps
// ---------------------------------------------------------------------------

/// Statement 10 over `step`: a step that writes a fresh `handed` was the host
/// act `handOver`.
#[test]
fn handed_only_by_handOver() {
    let n = Cell::new(0);
    each_step(|e| {
        if e.before.word() != &Word::Handed && e.after.word() == &Word::Handed {
            n.set(n.get() + 1);
            prop_assert!(
                matches!(e.input, Some(Input::Host(HostAction::HandOver { .. }))),
                "{:?}",
                e.input
            );
        }
        Ok(())
    });
    reached("a fresh handed", &n);
}

/// The exits of `handed`, all of them: a broadcaster's take (to `announced`
/// or `seen`), the discharge of the last instance (to `built`), the end of a
/// hold (to `abandoned`), or evidence (to a chain word).
#[test]
fn handed_leaves() {
    let exits = [Cell::new(0), Cell::new(0), Cell::new(0), Cell::new(0)];
    each_step(|e| {
        if e.before.word() == &Word::Handed && e.after.word() != &Word::Handed {
            let w = e.after.word();
            let exit = match e.input {
                Some(Input::Hint(_)) if matches!(w, Word::Announced | Word::Seen) => 0,
                Some(Input::Host(HostAction::Discharge { .. })) if w == &Word::Built => 1,
                Some(Input::Host(HostAction::EndHold)) if w == &Word::Abandoned => 2,
                Some(Input::Evidence(_)) if chainClaim(w) => 3,
                other => {
                    prop_assert!(false, "handed left to {:?} by {:?}", w, other);
                    unreachable!()
                }
            };
            exits[exit].set(exits[exit].get() + 1);
        }
        Ok(())
    });
    for (what, n) in ["a take", "a discharge", "an end of hold", "evidence"]
        .iter()
        .zip(&exits)
    {
        reached(what, n);
    }
}

/// From `handed`, one step writes `abandoned` only through the end of a hold.
#[test]
fn handed_abandoned_only_by_endHold() {
    let n = Cell::new(0);
    each_step(|e| {
        if e.before.word() == &Word::Handed && e.after.word() == &Word::Abandoned {
            n.set(n.get() + 1);
            prop_assert_eq!(e.input, &Some(Input::Host(HostAction::EndHold)));
        }
        Ok(())
    });
    reached("handed to abandoned", &n);
}

/// The invariant along every run of `step`: a `handed` word names an
/// instance (`HandedNamed`).
#[test]
fn handedNamed_run() {
    let n = Cell::new(0);
    each_state(|e| {
        if e.after.word() == &Word::Handed {
            n.set(n.get() + 1);
            prop_assert!(!e.after.handed_to().is_empty());
        }
        Ok(())
    });
    reached("handed", &n);
}

/// What one host act does to the word: unchanged, or the word of `build`, of
/// `abandon`, of `handOver`, of `endHold`, or a `handed` word returned to
/// `built` by a discharge. Every host act is played on every state.
#[test]
fn onHost_word() {
    each_state(|e| {
        let acts = [
            HostAction::Build,
            HostAction::Abandon,
            HostAction::SpendAttempt,
            HostAction::Tick(e.clock + u64::from(e.a)),
            hand_act(e.a, e.clock),
            hand_act(e.b, e.clock),
            HostAction::HandOver {
                instance: instance(e).into(),
                at: e.clock,
            },
            HostAction::Discharge {
                instance: INSTANCES[usize::from(e.b) % 4].into(),
            },
            HostAction::EndHold,
        ];
        for act in acts {
            let w = e.after.word();
            let t = play(e.after, e.h, Input::Host(act.clone()));
            let v = t.word();
            prop_assert!(
                v == w
                    || *v == buildWord(w)
                    || *v == abandonWord(w)
                    || *v == handWord(w)
                    || *v == endHoldWord(w)
                    || (w == &Word::Handed && v == &Word::Built),
                "{:?} by {:?} to {:?}",
                w,
                act,
                v
            );
        }
        Ok(())
    });
}

/// What one evidence input does to the word, over `step`: the word as it was,
/// or a chain word.
#[test]
fn onEvidence_word() {
    let n = Cell::new(0);
    each_step(|e| {
        if let Some(Input::Evidence(_)) = e.input {
            if e.after.word() != e.before.word() {
                n.set(n.get() + 1);
                prop_assert!(chainClaim(e.after.word()), "{:?}", e.after.word());
            }
        }
        Ok(())
    });
    reached("evidence that moved the word", &n);
}

/// The crate's own statement, not a theorem of the Lean (the converse of
/// `HandedNamed` the decoder refuses, the plan's K3): along every run, a
/// state holds a list of instances only beside `handed`, or beside
/// `conflicted` whose conflict began from `handed` (its prior word, for
/// #47), which keeps the list for its return; and such a `conflicted` word
/// holds one. Over the machine without the recheck.
#[test]
fn handed_to_only_beside_handed() {
    let kept = Cell::new(0);
    each_state(|e| {
        let from_handed = matches!(e.after.word(), Word::Conflicted { .. })
            && e.after.prior() == Some(&Word::Handed);
        if !e.after.handed_to().is_empty() {
            prop_assert!(
                matches!(e.after.word(), Word::Handed) || from_handed,
                "{:?} (prior {:?}) holds {:?}",
                e.after.word(),
                e.after.prior(),
                e.after.handed_to()
            );
            if from_handed {
                kept.set(kept.get() + 1);
            }
        }
        if from_handed {
            prop_assert!(!e.after.handed_to().is_empty());
        }
        Ok(())
    });
    reached("conflicted keeping a list", &kept);
}
