//! The recheck of `conflicted`'s theorems as randomized statements, each test
//! named for the Lean theorem it mirrors: `lean/Tracker.lean` of
//! bsv-stack-lean at `66c54151`, the section "The recheck of `conflicted`"
//! and the statements it names, those of the age clock and of the re-asks
//! beside it among them, as they stand there (`docs/VERIFICATION.md`,
//! "The recheck of `conflicted`'s tests of record", is the table). 256
//! reproducible cases per test, using an explicit ChaCha seed and no failure
//! persistence, network, clock or storage, as `tests/properties.rs`. No case
//! is a journal row.
//!
//! Every state is reached by a random trace from the tracked transaction's
//! birth (`Subject`: a txid alone, or bytes of 63, 64, 65 or 191, born
//! measured or from its txid), each trace run under both machines: the
//! latch (`Params::doors` off, the Lean's `step`) and the
//! machine with the door (on, `stepRecheck`). The draw: every host act and
//! the three of the hand-over, every hint status, the subject's own proof by
//! either constructor with and without its header, the proofs of two
//! competitors built from their bytes (`tx_bytes(2, 191)` and
//! `tx_bytes(3, 191)`) with and without their header, both node verdicts (a
//! `conflicted` one naming a competitor no proof is offered for, one of the
//! two, the subject itself in either case, or the subject and another), the competitors' roots moved, dropped and put back in the
//! headers, reorgs, forks, tips, splits, resolved splits, invalidations, a
//! recheck under headers that answer, that have no header and that fault,
//! and the measure. A statement of one step is asked of every step; a
//! statement of one act on a state, of that act played on a copy of every
//! state; an invariant, of every state. Each statement's premise is met in
//! some case (checked).
//!
//! The Lean's `rootGone`, `unanswered`, `rivalAtOrAbove` and `leaveWord` are
//! not public items of the crate; each is mirrored here as a local function
//! under its name.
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

/// The age threshold of the draw.
const AGE: u64 = 10;

fn latch() -> Params {
    Params::new(AGE, 1)
}

fn door() -> Params {
    latch().with_doors(true)
}

/// The two competitors' numbers: their bytes are `tx_bytes(n, 191)`.
const COMPETITORS: [u64; 2] = [2, 3];

// ---------------------------------------------------------------------------
// The Lean's functions, mirrored
// ---------------------------------------------------------------------------

/// `Tracker.rootGone`: a header at the competitor's height whose root is not
/// the competitor's stored root. No header, a headers fault and a competitor
/// with no proof are not gone.
fn rootGone(h: &TestHeaders, r: &Competitor) -> bool {
    r.checked().is_some_and(
        |c| matches!(h.header_at(c.height()), Ok(Some(header)) if header.merkle_root != c.root()),
    )
}

/// `Tracker.unanswered`: a standing competitor with a proof whose height has
/// no header. The crate fails closed on a headers fault too.
fn unanswered(h: &TestHeaders, r: &Competitor) -> bool {
    r.standing()
        && r.checked()
            .is_some_and(|c| !matches!(h.header_at(c.height()), Ok(Some(_))))
}

/// `Tracker.rivalAtOrAbove`.
fn rivalAtOrAbove(fh: u32, s: &State) -> bool {
    s.rivals()
        .iter()
        .any(|r| r.standing() && r.checked().is_some_and(|c| fh <= c.height()))
}

/// `Tracker.leaveWord`.
fn leaveWord(prior: Option<&Word>) -> Word {
    match prior {
        Some(Word::Seen) => Word::Announced,
        Some(Word::Mined(_) | Word::Conflicted { .. }) | None => Word::Unknown,
        Some(w) => w.clone(),
    }
}

/// Every record's competitor gone or its root gone: the condition of the
/// return (`recheckConflict_leaves_iff`'s right side, non-empty).
fn all_gone(h: &TestHeaders, s: &State) -> bool {
    !s.rivals().is_empty() && s.rivals().iter().all(|r| r.gone() || rootGone(h, r))
}

fn conflicted(s: &State) -> Option<&Vec<TxId>> {
    match s.word() {
        Word::Conflicted { competitors } => Some(competitors),
        _ => None,
    }
}

/// An input the door takes from a `conflicted` word: a chain event or a
/// recheck.
fn door_takes(i: &Input) -> bool {
    matches!(i, Input::Evidence(Evidence::Chain(_) | Evidence::Recheck))
}

/// Two states equal in every reader but the re-ask.
fn same_but_reask(a: &State, b: &State) -> bool {
    a.txid() == b.txid()
        && a.word() == b.word()
        && a.evidence() == b.evidence()
        && a.suspect() == b.suspect()
        && a.hints() == b.hints()
        && a.last_hint_at() == b.last_hint_at()
        && a.handed_to() == b.handed_to()
        && a.rivals() == b.rivals()
        && a.prior() == b.prior()
        && a.tx_len() == b.tx_len()
        && a.retaken() == b.retaken()
        && a.unsaid_at() == b.unsaid_at()
}

/// `Tracker.HintStatus.isTake`.
fn isTake(status: &HintStatus) -> bool {
    matches!(
        status,
        HintStatus::Accepted | HintStatus::Seen | HintStatus::MempoolPresent { .. }
    )
}

/// `Tracker.takeOnAbandoned`: the take's door takes this input.
fn takeOnAbandoned(s: &State, i: &Input) -> bool {
    s.word() == &Word::Abandoned && matches!(i, Input::Hint(k) if isTake(&k.status))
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
        prop::collection::vec((0u8..36, any::<u8>(), any::<u8>(), 0u8..4), 1..60),
    )
}

/// Every hint status, by `code % 10`.
fn hint_of(code: u8, height: u32, observed: u64) -> Hint {
    let source = INSTANCES[usize::from(code / 10) % 3];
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
        _ => HintStatus::Seen,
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

/// The block a competitor's header is written as at `height`.
fn block(height: u32) -> u64 {
    u64::from(height)
}

/// One act of the trace, or (`None`) the measure act. Competitors' proofs
/// and the moves of their roots are drawn often, so the trace reaches
/// `conflicted` with a record and leaves it every way.
fn input(w: &mut World, code: u8, a: u8, b: u8) -> Option<Input> {
    w.h.fault = false;
    let height = u32::from(b % 6) + 1;
    let sibling = u64::from(a % 3) + 20;
    let at = w.clock;
    let own = w.subject.own(height, sibling, a);
    let rival = competitor(COMPETITORS[usize::from(a) % 2], height, sibling);
    Some(match code {
        0 => Input::Host(HostAction::Build),
        1 => Input::Host(HostAction::Abandon),
        2 => Input::Host(HostAction::SpendAttempt),
        3 => Input::Host(HostAction::Tick(at + AGE * u64::from(a % 2))),
        4..=6 => Input::Host(hand_act(a, at)),
        7..=9 => Input::Hint(hint_of(a, height, at)),
        10 | 11 => {
            w.h.insert(&own, block(height));
            Input::Evidence(Evidence::Proof(own))
        }
        12 => Input::Evidence(Evidence::Proof(own)),
        13..=16 => {
            w.h.insert(&rival, block(height));
            Input::Evidence(Evidence::Competitor(rival))
        }
        17 => Input::Evidence(Evidence::Competitor(rival)),
        18 => Input::Evidence(Evidence::Verdict(NodeVerdict::Rejected {
            reason: format!("node-{a}"),
        })),
        19 => Input::Evidence(Evidence::Verdict(NodeVerdict::Conflicted {
            competitors: match a % 6 {
                0 => vec![hash(50)],
                1 => vec![w.subject.txid.clone()],
                2 => vec![w.subject.txid.to_ascii_uppercase(), hash(50)],
                3 => vec![rival.txid().to_owned(), w.subject.txid.clone()],
                _ => vec![rival.txid().to_owned()],
            },
        })),
        20 | 21 => {
            w.h.move_root(height, block(height) + 500);
            Input::Evidence(Evidence::Chain(reorg(height)))
        }
        22 => Input::Evidence(Evidence::Chain(reorg(height))),
        23 => Input::Evidence(Evidence::Chain(fork(height))),
        24 => Input::Evidence(Evidence::Chain(tip(height + 6, 90))),
        25 => {
            w.h.move_root(height, block(height) + 500);
            Input::Evidence(Evidence::Chain(ChainEvent::Invalidated {
                block_hash: hash(block(height)),
            }))
        }
        26 => {
            w.h.move_root(height, block(height) + 500);
            Input::Evidence(Evidence::Recheck)
        }
        27 => Input::Evidence(Evidence::Recheck),
        28 => {
            w.h.headers.remove(&height);
            Input::Evidence(Evidence::Recheck)
        }
        29 => {
            w.h.fault = true;
            Input::Evidence(Evidence::Recheck)
        }
        30 => Input::Evidence(Evidence::Chain(split(height))),
        31 => Input::Evidence(Evidence::Chain(split_resolved(height))),
        32 => {
            w.h.headers.remove(&height);
            Input::Evidence(Evidence::Chain(reorg(height)))
        }
        // The competitor's root put back: its header at its height again.
        33 => {
            w.h.insert(&rival, block(height));
            Input::Evidence(Evidence::Chain(tip(height + 6, 91)))
        }
        34 => Input::Host(HostAction::HandOver {
            instance: INSTANCES[usize::from(a) % 3].into(),
            at,
        }),
        _ => return None,
    })
}

/// One step of a trace: the state on both sides of it and what was played.
struct Step<'a> {
    before: &'a State,
    input: &'a Option<Input>,
    result: &'a Result<(), CheckError>,
    after: &'a State,
    h: &'a TestHeaders,
    p: &'a Params,
    subject: &'a Subject,
    a: u8,
    b: u8,
    opening: bool,
}

/// Run 256 traces, each under both machines, and hand every step to `check`.
fn each_step(check: impl Fn(&Step<'_>) -> Result<(), TestCaseError>) {
    runner()
        .run(&trace(), |(kind, trace)| {
            for p in [latch(), door()] {
                let subject = Subject::of(kind);
                let s = subject.state();
                let mut w = World {
                    subject,
                    s,
                    h: TestHeaders::default(),
                    clock: 0,
                };
                for (n, &(code, a, b, dt)) in trace.iter().enumerate() {
                    w.clock += u64::from(dt);
                    let i = input(&mut w, code, a, b);
                    let before = w.s.clone();
                    let result = match &i {
                        Some(i) => w.s.step(&p, &w.h, i.clone()),
                        None => w.subject.measure(&mut w.s),
                    };
                    check(&Step {
                        before: &before,
                        input: &i,
                        result: &result,
                        after: &w.s,
                        h: &w.h,
                        p: &p,
                        subject: &w.subject,
                        a,
                        b,
                        opening: n == 0,
                    })?;
                }
            }
            Ok(())
        })
        .unwrap();
}

/// Every state a trace reaches, the birth included.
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

/// Every state the door reaches.
fn each_door_state(check: impl Fn(&Step<'_>) -> Result<(), TestCaseError>) {
    each_state(|e| {
        if e.p.doors {
            check(e)?;
        }
        Ok(())
    });
}

/// `act` played on a copy of `s`.
fn play(s: &State, p: &Params, h: &impl Headers, act: Input) -> (State, Result<(), CheckError>) {
    let mut t = s.clone();
    let r = t.step(p, h, act);
    (t, r)
}

/// The chain events a statement plays at `height`.
fn chain_rows(height: u32) -> Vec<ChainEvent> {
    vec![
        reorg(height),
        fork(height),
        tip(height, 90),
        split(height),
        split_resolved(height),
        ChainEvent::Invalidated {
            block_hash: hash(block(height)),
        },
    ]
}

/// The headers a statement plays under: the trace's, those with every
/// competitor's root moved, and those that answer nothing.
fn headers_of(e: &Step<'_>) -> [TestHeaders; 3] {
    let mut moved = e.h.clone();
    moved.fault = false;
    for height in 1..=6 {
        moved.move_root(height, block(height) + 700);
    }
    [e.h.clone(), moved, TestHeaders::default()]
}

/// A statement's premise met at least once over the 256 traces.
fn reached(what: &str, n: &Cell<u32>) {
    assert!(n.get() > 0, "{what}: the premise is never met");
}

fn hit(n: &Cell<u32>) {
    n.set(n.get() + 1);
}

// ---------------------------------------------------------------------------
// The two machines
// ---------------------------------------------------------------------------

/// Over the latch, a `conflicted` word stays as it is under every chain event
/// and every recheck.
#[test]
fn step_conflicted_latched() {
    let n = Cell::new(0);
    each_state(|e| {
        if e.p.doors || conflicted(e.after).is_none() {
            return Ok(());
        }
        hit(&n);
        for h in headers_of(e) {
            for ev in chain_rows(u32::from(e.b % 6) + 1) {
                let (t, _) = play(e.after, e.p, &h, Input::Evidence(Evidence::Chain(ev)));
                prop_assert_eq!(&t, e.after);
            }
            let (t, _) = play(e.after, e.p, &h, Input::Evidence(Evidence::Recheck));
            prop_assert_eq!(&t, e.after);
        }
        Ok(())
    });
    reached("a conflicted word under the latch", &n);
}

/// The two machines agree on every input but a chain event or a recheck
/// that meets a `conflicted` word and a take that meets an `abandoned` one:
/// the state and the answer.
#[test]
fn stepRecheck_eq_step() {
    let (n, m) = (Cell::new(0), Cell::new(0));
    each_step(|e| {
        let Some(i) = e.input else { return Ok(()) };
        if (conflicted(e.before).is_some() && door_takes(i)) || takeOnAbandoned(e.before, i) {
            return Ok(());
        }
        if conflicted(e.before).is_some() {
            hit(&m);
        }
        hit(&n);
        let (a, ra) = play(e.before, &latch(), e.h, i.clone());
        let (b, rb) = play(e.before, &door(), e.h, i.clone());
        prop_assert_eq!(a, b);
        prop_assert_eq!(ra, rb);
        Ok(())
    });
    reached("a step the two machines agree on", &n);
    reached("a conflicted word meeting another input", &m);
}

/// Off `conflicted`, the door's recheck and chain rows are the latch's: the
/// crate's road to `recheckConflict_spares_others` (the recheck of the
/// conflict reads no other word).
#[test]
fn recheckConflict_spares_others() {
    let n = Cell::new(0);
    each_door_state(|e| {
        if conflicted(e.after).is_some() {
            return Ok(());
        }
        hit(&n);
        for h in headers_of(e) {
            let mut rows: Vec<Input> = chain_rows(u32::from(e.b % 6) + 1)
                .into_iter()
                .map(|ev| Input::Evidence(Evidence::Chain(ev)))
                .collect();
            rows.push(Input::Evidence(Evidence::Recheck));
            for i in rows {
                prop_assert_eq!(
                    play(e.after, &door(), &h, i.clone()),
                    play(e.after, &latch(), &h, i)
                );
            }
        }
        Ok(())
    });
    reached("a word that is not conflicted", &n);
}

// ---------------------------------------------------------------------------
// The recheck of the conflict
// ---------------------------------------------------------------------------

/// A recheck leaves `conflicted` exactly when the record is not empty and
/// every competitor on it is gone or has lost its root.
#[test]
fn recheckConflict_leaves_iff() {
    let (left, stayed) = (Cell::new(0), Cell::new(0));
    each_door_state(|e| {
        if conflicted(e.after).is_none() {
            return Ok(());
        }
        for h in headers_of(e) {
            let (t, _) = play(e.after, e.p, &h, Input::Evidence(Evidence::Recheck));
            let leaves = conflicted(&t).is_none();
            hit(if leaves { &left } else { &stayed });
            prop_assert_eq!(leaves, all_gone(&h, e.after));
        }
        Ok(())
    });
    reached("a recheck that returns", &left);
    reached("a recheck that keeps conflicted", &stayed);
}

/// A return writes the word held before (`leaveWord prior`), re-asks the
/// competitors of the word, clears the mark and keeps the evidence.
#[test]
fn conflict_leaves_to_prior() {
    let n = Cell::new(0);
    each_door_state(|e| {
        let Some(cs) = conflicted(e.after) else {
            return Ok(());
        };
        for h in headers_of(e) {
            let (t, r) = play(e.after, e.p, &h, Input::Evidence(Evidence::Recheck));
            if conflicted(&t).is_some() {
                continue;
            }
            hit(&n);
            prop_assert_eq!(r, Ok(()));
            prop_assert_eq!(t.word(), &leaveWord(e.after.prior()));
            let gone = Reask::CompetitorGone {
                competitors: cs.clone(),
            };
            prop_assert_eq!(t.reask(), Some(&gone));
            prop_assert!(!t.suspect());
            prop_assert_eq!(t.evidence(), e.after.evidence());
            prop_assert_eq!(t.rivals().len(), e.after.rivals().len());
        }
        Ok(())
    });
    reached("a return", &n);
}

/// A standing competitor whose height has no header keeps the word
/// `conflicted`, schedules a re-read and leaves the mark as it was.
#[test]
fn conflict_no_header_fails_closed() {
    let n = Cell::new(0);
    each_door_state(|e| {
        if conflicted(e.after).is_none() {
            return Ok(());
        }
        for h in headers_of(e) {
            if !e.after.rivals().iter().any(|r| unanswered(&h, r)) {
                continue;
            }
            hit(&n);
            let (t, r) = play(e.after, e.p, &h, Input::Evidence(Evidence::Recheck));
            prop_assert!(conflicted(&t).is_some());
            prop_assert_eq!(t.reask(), Some(&Reask::Recheck));
            prop_assert_eq!(t.suspect(), e.after.suspect());
            prop_assert!(matches!(
                r,
                Err(CheckError::Unavailable(_) | CheckError::Headers(_))
            ));
        }
        Ok(())
    });
    reached("an unanswered competitor", &n);
}

/// A competitor a node's verdict named, standing on the record, keeps the
/// word `conflicted` under every recheck.
#[test]
fn verdict_named_never_leaves() {
    let n = Cell::new(0);
    each_door_state(|e| {
        if conflicted(e.after).is_none()
            || !e
                .after
                .rivals()
                .iter()
                .any(|r| r.checked().is_none() && r.standing())
        {
            return Ok(());
        }
        hit(&n);
        for h in headers_of(e) {
            let (t, _) = play(e.after, e.p, &h, Input::Evidence(Evidence::Recheck));
            prop_assert!(conflicted(&t).is_some());
            for ev in chain_rows(u32::from(e.b % 6) + 1) {
                let (t, _) = play(e.after, e.p, &h, Input::Evidence(Evidence::Chain(ev)));
                prop_assert!(conflicted(&t).is_some());
            }
        }
        Ok(())
    });
    reached("a named competitor standing", &n);
}

/// A recheck marks a competitor gone exactly when it was gone or a header is
/// at its height with another root than its proof's; the record keeps its
/// order and its length.
#[test]
fn rootGone_iff() {
    let n = Cell::new(0);
    each_door_state(|e| {
        if conflicted(e.after).is_none() || e.after.rivals().is_empty() {
            return Ok(());
        }
        for h in headers_of(e) {
            let (t, _) = play(e.after, e.p, &h, Input::Evidence(Evidence::Recheck));
            prop_assert_eq!(t.rivals().len(), e.after.rivals().len());
            for (was, now) in e.after.rivals().iter().zip(t.rivals()) {
                prop_assert_eq!(was.txid(), now.txid());
                prop_assert_eq!(was.checked(), now.checked());
                prop_assert_eq!(now.gone(), was.gone() || rootGone(&h, was));
                if !was.gone() && now.gone() {
                    hit(&n);
                }
            }
        }
        Ok(())
    });
    reached("a competitor marked gone", &n);
}

/// The competitor's own state, `mined` on the proof the record keeps, reads
/// `stale` at a recheck exactly when ours marks that competitor gone.
#[test]
fn rootGone_iff_competitor_stale() {
    let (stale, standing) = (Cell::new(0), Cell::new(0));
    each_door_state(|e| {
        if conflicted(e.after).is_none() {
            return Ok(());
        }
        for h in headers_of(e) {
            let (t, _) = play(e.after, e.p, &h, Input::Evidence(Evidence::Recheck));
            for (k, r) in e.after.rivals().iter().enumerate() {
                let Some(c) = r.checked().filter(|_| r.standing()) else {
                    continue;
                };
                let n = COMPETITORS
                    .into_iter()
                    .find(|&n| txid_of(&tx_bytes(n, 191)) == r.txid())
                    .unwrap();
                let mut sx = State::measured(&tx_bytes(n, 191));
                let mut then = TestHeaders {
                    tip: c.height(),
                    ..TestHeaders::default()
                };
                then.headers.insert(c.height(), c.header().clone());
                sx.step(
                    &latch(),
                    &then,
                    Input::Evidence(Evidence::Proof(c.proof().clone())),
                )
                .unwrap();
                prop_assert!(matches!(sx.word(), Word::Mined(_)));
                let _ = sx.step(&latch(), &h, Input::Evidence(Evidence::Recheck));
                let is_stale = sx.word() == &Word::Stale;
                hit(if is_stale { &stale } else { &standing });
                prop_assert_eq!(is_stale, rootGone(&h, r));
                prop_assert_eq!(is_stale, t.rivals()[k].gone());
            }
        }
        Ok(())
    });
    reached("a competitor's own word stale", &stale);
    reached("a competitor's own word standing", &standing);
}

// ---------------------------------------------------------------------------
// The feed on a conflicted word
// ---------------------------------------------------------------------------

/// A reorg leaves `conflicted` exactly when a standing competitor with a
/// proof is at or above its fork height and every competitor is gone or has
/// lost its root.
#[test]
fn conflict_reorg_exact() {
    let (left, stayed) = (Cell::new(0), Cell::new(0));
    each_door_state(|e| {
        if conflicted(e.after).is_none() {
            return Ok(());
        }
        for h in headers_of(e) {
            for fh in 0..=7 {
                let (t, _) = play(
                    e.after,
                    e.p,
                    &h,
                    Input::Evidence(Evidence::Chain(reorg(fh))),
                );
                let leaves = conflicted(&t).is_none();
                hit(if leaves { &left } else { &stayed });
                prop_assert_eq!(leaves, rivalAtOrAbove(fh, e.after) && all_gone(&h, e.after));
            }
        }
        Ok(())
    });
    reached("a reorg that returns", &left);
    reached("a reorg that keeps conflicted", &stayed);
}

/// A reorg above every standing competitor with a proof leaves the state as
/// it is.
#[test]
fn conflict_reorg_spares_below() {
    let n = Cell::new(0);
    each_door_state(|e| {
        if conflicted(e.after).is_none() {
            return Ok(());
        }
        for h in headers_of(e) {
            for fh in 0..=7 {
                if rivalAtOrAbove(fh, e.after) {
                    continue;
                }
                hit(&n);
                let (t, r) = play(
                    e.after,
                    e.p,
                    &h,
                    Input::Evidence(Evidence::Chain(reorg(fh))),
                );
                prop_assert_eq!(&t, e.after);
                prop_assert_eq!(r, Ok(()));
            }
        }
        Ok(())
    });
    reached("a reorg above the record", &n);
}

/// A tip on an unmarked `conflicted` word leaves the state as it is.
#[test]
fn conflict_tip_unmarked() {
    let n = Cell::new(0);
    each_door_state(|e| {
        if conflicted(e.after).is_none() || e.after.suspect() {
            return Ok(());
        }
        hit(&n);
        for h in headers_of(e) {
            let (t, _) = play(
                e.after,
                e.p,
                &h,
                Input::Evidence(Evidence::Chain(tip(u32::from(e.b), 90))),
            );
            prop_assert_eq!(&t, e.after);
        }
        Ok(())
    });
    reached("an unmarked conflicted word", &n);
}

/// The feed on a `conflicted` word keeps the evidence and the txid (and the
/// tracked transaction's measure).
#[test]
fn onChainConflict_keeps() {
    let n = Cell::new(0);
    each_door_state(|e| {
        if conflicted(e.after).is_none() {
            return Ok(());
        }
        hit(&n);
        for h in headers_of(e) {
            for ev in chain_rows(u32::from(e.b % 6) + 1) {
                let (t, _) = play(e.after, e.p, &h, Input::Evidence(Evidence::Chain(ev)));
                prop_assert_eq!(t.evidence(), e.after.evidence());
                prop_assert_eq!(t.txid(), e.after.txid());
                prop_assert_eq!(t.tx_len(), e.after.tx_len());
            }
        }
        Ok(())
    });
    reached("a conflicted word", &n);
}

// ---------------------------------------------------------------------------
// The words a conflict leaves to, and the words it is written from
// ---------------------------------------------------------------------------

/// A step of the door that leaves `conflicted` is the transaction's own
/// proof (to `mined` at its height), a node's `rejected` (to `rejected`), or
/// a chain event or a recheck that returns (to `leaveWord prior`, every
/// competitor gone or its root gone).
#[test]
fn conflicted_exits() {
    let (proof, rejected, returned) = (Cell::new(0), Cell::new(0), Cell::new(0));
    each_step(|e| {
        if !e.p.doors || conflicted(e.before).is_none() || conflicted(e.after).is_some() {
            return Ok(());
        }
        match e.input {
            Some(Input::Evidence(Evidence::Proof(p))) => {
                hit(&proof);
                prop_assert!(matches!(e.after.word(), Word::Mined(m) if m.height() == p.height()));
            }
            Some(Input::Evidence(Evidence::Verdict(NodeVerdict::Rejected { reason }))) => {
                hit(&rejected);
                let w = Word::Rejected {
                    reason: reason.clone(),
                };
                prop_assert_eq!(e.after.word(), &w);
            }
            Some(i) if door_takes(i) => {
                hit(&returned);
                prop_assert_eq!(e.after.word(), &leaveWord(e.before.prior()));
                prop_assert!(all_gone(e.h, e.before));
            }
            other => prop_assert!(false, "{:?} left conflicted", other),
        }
        Ok(())
    });
    reached("an exit by proof", &proof);
    reached("an exit by rejected", &rejected);
    reached("an exit by the door", &returned);
}

/// No hint moves a `conflicted` word.
#[test]
fn hint_never_moves_conflicted() {
    let n = Cell::new(0);
    each_door_state(|e| {
        if conflicted(e.after).is_none() {
            return Ok(());
        }
        hit(&n);
        for code in 0..10 {
            let (t, _) = play(
                e.after,
                e.p,
                e.h,
                Input::Hint(hint_of(code, u32::from(e.b % 6) + 1, 99)),
            );
            prop_assert_eq!(t.word(), e.after.word());
        }
        Ok(())
    });
    reached("a conflicted word", &n);
}

/// A step of the door writes a fresh `handed` only by a hand-over, or by a
/// return from a `conflicted` word whose prior word was `handed`.
#[test]
fn handed_written_cases() {
    let (by_hand, by_return) = (Cell::new(0), Cell::new(0));
    each_step(|e| {
        if !e.p.doors || e.before.word() == &Word::Handed || e.after.word() != &Word::Handed {
            return Ok(());
        }
        if matches!(e.input, Some(Input::Host(HostAction::HandOver { .. }))) {
            hit(&by_hand);
        } else {
            hit(&by_return);
            prop_assert!(conflicted(e.before).is_some());
            prop_assert_eq!(e.before.prior(), Some(&Word::Handed));
            prop_assert!(!e.after.handed_to().is_empty());
        }
        Ok(())
    });
    reached("handed by a hand-over", &by_hand);
    reached("handed by a return", &by_return);
}

// ---------------------------------------------------------------------------
// Evidence over the door
// ---------------------------------------------------------------------------

/// Along every run of the door, a `mined` word holds a checked proof at its
/// height whose header carries its root (`Evidenced`).
#[test]
fn evidenced_runRecheck() {
    let n = Cell::new(0);
    each_door_state(|e| {
        if let Word::Mined(m) = e.after.word() {
            hit(&n);
            let c = e.after.evidence().unwrap();
            prop_assert_eq!(c.height(), m.height());
            prop_assert_eq!(c.header().merkle_root.as_str(), c.root());
        }
        Ok(())
    });
    reached("a mined word", &n);
}

/// Along every run of the door from the birth, a `mined` word's evidence is
/// a proof of the tracked transaction's own txid.
#[test]
fn mined_rests_on_its_leaf() {
    let n = Cell::new(0);
    each_door_state(|e| {
        if let Word::Mined(m) = e.after.word() {
            hit(&n);
            let c = e.after.evidence().unwrap();
            prop_assert_eq!(c.proof().txid(), e.after.txid());
            prop_assert_eq!(c.proof().height(), m.height());
            prop_assert_eq!(
                c.proof()
                    .path()
                    .compute_root(Some(e.after.txid().parse().unwrap()))
                    .unwrap(),
                c.header().merkle_root.clone()
            );
        }
        Ok(())
    });
    reached("a mined word", &n);
}

/// A competitor's proof of the tracked txid itself is refused in either
/// machine: the state as it was, but the re-ask, which names the proof's
/// height.
#[test]
fn competitor_is_another() {
    let n = Cell::new(0);
    each_state(|e| {
        hit(&n);
        let height = u32::from(e.b % 6) + 1;
        let own = e.subject.own(height, 40, e.a);
        let mut h = e.h.clone();
        h.fault = false;
        h.insert(&own, block(height));
        let (t, r) = play(e.after, e.p, &h, Input::Evidence(Evidence::Competitor(own)));
        prop_assert_eq!(r, Err(CheckError::TxidMismatch));
        prop_assert!(same_but_reask(&t, e.after));
        let failed = Reask::ProofFailed { height };
        prop_assert_eq!(t.reask(), Some(&failed));
        Ok(())
    });
    reached("a state", &n);
}

/// From every state of the door, the transaction's own proof whose root our
/// header carries writes `mined` at its height. The crate's length rule
/// stands beside it: the subject is not of 64 bytes and the proof's length
/// agrees with it (the stated lie is left out).
#[test]
fn returned_then_mined() {
    let (n, from_conflicted) = (Cell::new(0), Cell::new(0));
    each_door_state(|e| {
        if e.subject.len() == AMBIGUOUS_TX_LEN || e.a % 3 == 2 {
            return Ok(());
        }
        hit(&n);
        if conflicted(e.after).is_some()
            || e.after
                .reask()
                .is_some_and(|r| matches!(r, Reask::CompetitorGone { .. }))
        {
            hit(&from_conflicted);
        }
        let height = u32::from(e.b % 6) + 1;
        let own = e.subject.own(height, 41, e.a);
        let mut h = e.h.clone();
        h.fault = false;
        h.insert(&own, block(height));
        let (t, r) = play(e.after, e.p, &h, Input::Evidence(Evidence::Proof(own)));
        prop_assert_eq!(r, Ok(()));
        prop_assert!(matches!(t.word(), Word::Mined(m) if m.height() == height));
        Ok(())
    });
    reached("a state the proof may mine", &n);
    reached("a conflicted or returned state", &from_conflicted);
}

// ---------------------------------------------------------------------------
// The take heard for an `abandoned` word
// ---------------------------------------------------------------------------

/// The hints of every status, the takes among them, at the step's clock.
fn every_hint(e: &Step<'_>) -> Vec<Hint> {
    let height = u32::from(e.b % 6) + 1;
    (0..9).map(|code| hint_of(code, height, 99)).collect()
}

/// A state after a competitor's checked proof was put on it and its root then
/// went: over the door the word is back, the conflict on the record.
fn returned(s: &State) -> State {
    let x = competitor(COMPETITORS[0], 3, 30);
    let (mut there, mut moved) = (TestHeaders::default(), TestHeaders::default());
    there.insert(&x, 1);
    moved.insert(&competitor(COMPETITORS[0], 3, 31), 2);
    let (t, r) = play(s, &door(), &there, Input::Evidence(Evidence::Competitor(x)));
    assert_eq!(r, Ok(()));
    let (t, r) = play(&t, &door(), &moved, Input::Evidence(Evidence::Recheck));
    assert_eq!(r, Ok(()));
    t
}

/// An `abandoned` state of a run, alone and with a conflict it came back
/// from: a random run seldom offers the second.
fn abandoned_states(e: &Step<'_>) -> Vec<State> {
    if e.after.word() != &Word::Abandoned {
        return vec![];
    }
    let back = returned(e.after);
    assert_eq!(back.word(), &Word::Abandoned);
    assert!(!back.rivals().is_empty() && back.prior() == Some(&Word::Abandoned));
    vec![e.after.clone(), back]
}

/// Statement 1. Over the door an acceptance or a courier's presence on an
/// `abandoned` word gives `announced` and a sighting `seen`. Every other hint
/// (a claimed block among them), and every hint over the latch, leaves it
/// `abandoned` and unmarked by the door.
#[test]
fn take_recovers_abandoned() {
    let n = Cell::new(0);
    each_state(|e| {
        for s in abandoned_states(e) {
            hit(&n);
            for k in every_hint(e) {
                let (t, r) = play(&s, &door(), e.h, Input::Hint(k.clone()));
                let (l, _) = play(&s, &latch(), e.h, Input::Hint(k.clone()));
                prop_assert_eq!(r, Ok(()));
                prop_assert_eq!(l.word(), &Word::Abandoned);
                prop_assert_eq!(l.retaken(), s.retaken());
                let want = match k.status {
                    HintStatus::Accepted | HintStatus::MempoolPresent { .. } => Word::Announced,
                    HintStatus::Seen => Word::Seen,
                    _ => {
                        prop_assert_eq!(&t, &l);
                        Word::Abandoned
                    }
                };
                prop_assert_eq!(t.word(), &want);
            }
        }
        Ok(())
    });
    reached("an abandoned word", &n);
}

/// The recovery's write, whole: the take is on the record with its time, a
/// pending re-ask is as it was, no instance is named, the mark is written,
/// and nothing else moves.
#[test]
fn take_records_as_a_hint() {
    let (n, pending) = (Cell::new(0), Cell::new(0));
    each_state(|e| {
        let takes: Vec<Hint> = every_hint(e)
            .into_iter()
            .filter(|k| isTake(&k.status))
            .collect();
        let states = abandoned_states(e);
        for (s, k) in states
            .iter()
            .flat_map(|s| takes.iter().map(move |k| (s, k)))
        {
            hit(&n);
            if s.reask().is_some() {
                hit(&pending);
            }
            let (t, _) = play(s, &door(), e.h, Input::Hint(k.clone()));
            prop_assert_eq!(&t.hints()[0], k);
            prop_assert_eq!(&t.hints()[1..], s.hints());
            prop_assert_eq!(t.last_hint_at(), Some(k.observed));
            prop_assert_eq!(t.reask(), s.reask());
            prop_assert!(t.handed_to().is_empty());
            prop_assert!(t.retaken());
            prop_assert_eq!(t.txid(), s.txid());
            prop_assert_eq!(t.evidence(), s.evidence());
            prop_assert_eq!(t.suspect(), s.suspect());
            prop_assert_eq!(t.rivals(), s.rivals());
            prop_assert_eq!(t.prior(), s.prior());
            prop_assert_eq!(t.tx_len(), s.tx_len());
        }
        Ok(())
    });
    reached("a take on an abandoned word", &n);
    reached("a re-ask pending beside it", &pending);
}

/// Statement 2. Over the door a take leaves a `rejected` and a `conflicted`
/// word as they are: the state is the latch's.
#[test]
fn take_recovers_no_other_dead_word() {
    let (rejected, conflict) = (Cell::new(0), Cell::new(0));
    each_state(|e| {
        match e.after.word() {
            Word::Rejected { .. } => hit(&rejected),
            Word::Conflicted { .. } => hit(&conflict),
            _ => return Ok(()),
        }
        for k in every_hint(e).into_iter().filter(|k| isTake(&k.status)) {
            let (t, _) = play(e.after, &door(), e.h, Input::Hint(k.clone()));
            prop_assert_eq!(t.word(), e.after.word());
            prop_assert_eq!(t.retaken(), e.after.retaken());
            prop_assert_eq!(&t, &play(e.after, &latch(), e.h, Input::Hint(k)).0);
        }
        Ok(())
    });
    reached("a rejected word", &rejected);
    reached("a conflicted word", &conflict);
}

/// Statement 3. Over the door a hand-over on an `abandoned` word is refused
/// whole: the same state. No other host act moves the word either.
#[test]
fn hand_over_never_recovers() {
    let n = Cell::new(0);
    each_state(|e| {
        if e.after.word() != &Word::Abandoned {
            return Ok(());
        }
        hit(&n);
        for act in host_acts() {
            let (t, _) = play(e.after, &door(), e.h, Input::Host(act.clone()));
            prop_assert_eq!(t.word(), &Word::Abandoned);
            if matches!(act, HostAction::HandOver { .. }) {
                prop_assert_eq!(&t, e.after);
            }
        }
        Ok(())
    });
    reached("an abandoned word", &n);
}

/// Every host act, at a time every age threshold has passed.
fn host_acts() -> Vec<HostAction> {
    vec![
        HostAction::Build,
        HostAction::Abandon,
        HostAction::SpendAttempt,
        HostAction::Tick(10_000),
        HostAction::HandOver {
            instance: INSTANCES[0].into(),
            at: 10_000,
        },
        HostAction::Discharge {
            instance: INSTANCES[0].into(),
        },
        HostAction::EndHold,
    ]
}

/// Statement 4. No host act takes an `announced` or a `seen` word anywhere,
/// so one abandonment is recovered at most once.
#[test]
fn take_recovers_once() {
    let (n, back) = (Cell::new(0), Cell::new(0));
    each_door_state(|e| {
        if !matches!(e.after.word(), Word::Announced | Word::Seen) {
            return Ok(());
        }
        hit(&n);
        if e.after.retaken() {
            hit(&back);
        }
        for act in host_acts() {
            let (t, _) = play(e.after, e.p, e.h, Input::Host(act));
            prop_assert_eq!(t.word(), e.after.word());
        }
        Ok(())
    });
    reached("a taken word", &n);
    reached("a word a take brought back", &back);
}

/// The mark is the take's door's and nobody else's: a step keeps it, or was
/// a take heard for an `abandoned` word with the doors on. Nothing clears it,
/// a verdict, a conflict and its return among them.
#[test]
fn retaken_only_by_the_door() {
    let (written, kept) = (Cell::new(0), Cell::new(0));
    each_step(|e| {
        let door_took = e.p.doors
            && e.input
                .as_ref()
                .is_some_and(|i| takeOnAbandoned(e.before, i));
        prop_assert_eq!(e.after.retaken(), e.before.retaken() || door_took);
        if door_took {
            hit(&written);
        } else if e.before.retaken() && e.after.word() != e.before.word() {
            hit(&kept);
        }
        if e.after.retaken() && matches!(e.after.word(), Word::Announced | Word::Seen) {
            prop_assert!(returned(e.after).retaken());
            let rejected = NodeVerdict::Rejected {
                reason: "465".into(),
            };
            for i in [
                says(vec![hash(50)]),
                Input::Evidence(Evidence::Verdict(rejected)),
            ] {
                prop_assert!(play(e.after, e.p, e.h, i).0.retaken());
            }
        }
        Ok(())
    });
    reached("the mark written", &written);
    reached("the mark kept as the word moved", &kept);
}

/// Some instance's newest word is `seen` (`Tracker.seenStands`), read here
/// from each source's own newest hint.
fn seenStands(s: &State) -> bool {
    s.hints().iter().any(|k| {
        let newest = s.hints().iter().find(|j| j.source == k.source);
        newest.is_some_and(|j| j.status == HintStatus::Seen)
    })
}

/// `unsaid_at` is as it was, or the input was a hint that un-said the last
/// standing `seen` and it reads that hint's time. No proof, no return from a
/// conflict and no act of the host writes it.
#[test]
fn unsaidAt_only_by_unsaying() {
    let (written, kept) = (Cell::new(0), Cell::new(0));
    each_step(|e| {
        match &e.input {
            Some(Input::Hint(k)) if seenStands(e.before) && !seenStands(e.after) => {
                hit(&written);
                prop_assert_eq!(e.after.unsaid_at(), Some(k.observed));
            }
            _ => {
                prop_assert_eq!(e.after.unsaid_at(), e.before.unsaid_at());
                if e.after.unsaid_at().is_some() && e.after.word() != e.before.word() {
                    hit(&kept);
                }
            }
        }
        Ok(())
    });
    reached("a hint that un-said the last seen", &written);
    reached("a word that moved and kept the time", &kept);
}

/// At every state, the replacement is refused while an instance's newest word
/// is `seen` (`Broadcaster.replacement_refused_while_seen`), on a `seen` word
/// nobody un-said (`replacement_refused_while_seen_unsaid_by_none`) and where
/// the age is not due (`replacement_waits_for_age`); and a hint that is no
/// `seen` and leaves the word where it was does not shut one that was allowed
/// (`UnmovingHintKeepsReplacement`).
#[test]
fn replacement_refused_and_kept() {
    let (open, shut) = (Cell::new(0), Cell::new(0));
    each_state(|e| {
        for now in [0, 40, 1_000, 90_000] {
            let allowed = e.after.replacement_allowed(e.p, now);
            let due =
                HintTier(e.after.word()) && e.after.last_hint_at().is_some_and(|t| t + AGE <= now);
            if !allowed {
                if due {
                    hit(&shut);
                }
                continue;
            }
            hit(&open);
            prop_assert!(due && !seenStands(e.after));
            prop_assert!(e.after.word() != &Word::Seen || e.after.unsaid_at().is_some());
            prop_assert!(e.after.unsaid_at().is_none_or(|t| t + AGE <= now));
            for k in every_hint(e) {
                let seen = k.status == HintStatus::Seen;
                let (t, _) = play(e.after, e.p, e.h, Input::Hint(k));
                if t.word() == e.after.word() {
                    prop_assert_eq!(t.replacement_allowed(e.p, now), !seen);
                }
            }
        }
        Ok(())
    });
    reached("a replacement allowed", &open);
    reached("a due age and the replacement refused", &shut);
}

// ---------------------------------------------------------------------------
// The age clock and the re-asks that post
// ---------------------------------------------------------------------------

/// `Tracker.HintTier`: a word a broadcaster's word wrote.
fn HintTier(w: &Word) -> bool {
    matches!(w, Word::Announced | Word::Seen)
}

/// Along every run of either machine a pending `age` stands only beside
/// `announced` or `seen` (`AgeOnlyWhereTaken`).
#[test]
fn ageOnly_runRecheck() {
    let (n, cleared) = (Cell::new(0), Cell::new(0));
    each_step(|e| {
        let pending = |s: &State| s.reask() == Some(&Reask::Age);
        if pending(e.after) {
            hit(&n);
            prop_assert!(HintTier(e.after.word()), "{:?}", e.after.word());
        }
        if pending(e.before) && !HintTier(e.after.word()) {
            hit(&cleared);
        }
        Ok(())
    });
    reached("a pending age", &n);
    reached("a word that left with an age pending", &cleared);
}

/// Along every run of either machine a pending `reannounce` stands only
/// beside `handed` (`ReannounceOnlyWhereHanded`). Each `handed` state is taken
/// to a pending one by a tick, and every way out of it is played.
#[test]
fn reannounceOnly_runRecheck() {
    let (n, cleared) = (Cell::new(0), Cell::new(0));
    let holds = |s: &State| s.reask() != Some(&Reask::Reannounce) || s.word() == &Word::Handed;
    each_state(|e| {
        prop_assert!(holds(e.after), "{:?}", e.after.word());
        if e.after.word() != &Word::Handed {
            return Ok(());
        }
        hit(&n);
        let (pending, _) = play(e.after, e.p, e.h, Input::Host(HostAction::Tick(90_000)));
        prop_assert_eq!(pending.reask(), Some(&Reask::Reannounce));
        let rival = competitor(COMPETITORS[0], 1, 20);
        let mut h = e.h.clone();
        h.fault = false;
        h.insert(&rival, block(1));
        let mut ways = vec![
            Input::Host(HostAction::EndHold),
            Input::Evidence(Evidence::Competitor(rival)),
            Input::Evidence(Evidence::Verdict(NodeVerdict::Rejected {
                reason: "465".into(),
            })),
            says(vec![hash(50)]),
        ];
        ways.extend(every_hint(e).into_iter().map(Input::Hint));
        ways.extend(pending.handed_to().iter().map(|held| {
            Input::Host(HostAction::Discharge {
                instance: held.instance.clone(),
            })
        }));
        for way in ways {
            let (t, _) = play(&pending, e.p, &h, way);
            prop_assert!(holds(&t), "{:?}", t.word());
            if t.word() != &Word::Handed {
                hit(&cleared);
                let later = Input::Host(HostAction::Tick(99_000));
                prop_assert!(holds(&play(&t, e.p, &h, later).0));
            }
        }
        Ok(())
    });
    reached("handed", &n);
    reached("a word that left with a reannounce pending", &cleared);
}

/// No input that is no evidence moves the clock of an `announced` or `seen`
/// word it leaves where it was, and the tick one threshold after that clock
/// schedules the age re-ask, whatever is pending; so an unmoved word falls due
/// whatever stood between.
#[test]
fn unmovedWordFallsDue() {
    let (kept, hints) = (Cell::new(0), Cell::new(0));
    each_step(|e| {
        let (Some(t), true) = (e.before.last_hint_at(), HintTier(e.before.word())) else {
            return Ok(());
        };
        let evidence = matches!(e.input, Some(Input::Evidence(_)));
        if !evidence && e.after.word() == e.before.word() {
            hit(&kept);
            if matches!(e.input, Some(Input::Hint(_))) {
                hit(&hints);
            }
            prop_assert_eq!(e.after.last_hint_at(), Some(t));
        }
        let due = Input::Host(HostAction::Tick(t + e.p.age_threshold));
        let (due, _) = play(e.before, e.p, e.h, due);
        prop_assert_eq!(due.reask(), Some(&Reask::Age));
        let early = Input::Host(HostAction::Tick(t + e.p.age_threshold - 1));
        let (early, _) = play(e.before, e.p, e.h, early);
        prop_assert_eq!(&early, e.before);
        Ok(())
    });
    reached("an unmoved word", &kept);
    reached("an unmoving hint", &hints);
}

/// Where a step takes a word of the chain tier back to `announced`, the clock
/// is empty; the tick that follows starts it at its own time, keeps the
/// pending re-ask, and nothing is due until one threshold after it.
#[test]
fn return_empties_clock() {
    let n = Cell::new(0);
    each_step(|e| {
        if e.before.word().chain().is_none() || !HintTier(e.after.word()) {
            return Ok(());
        }
        hit(&n);
        prop_assert_eq!(e.after.last_hint_at(), None);
        let tick = |s: &State, now| play(s, e.p, e.h, Input::Host(HostAction::Tick(now))).0;
        let started = tick(e.after, 90_000);
        prop_assert_eq!(started.last_hint_at(), Some(90_000));
        prop_assert_eq!(started.reask(), e.after.reask());
        let end = 90_000 + e.p.age_threshold;
        let early = tick(&started, end - 1);
        prop_assert_eq!(&early, &started);
        let due = tick(&started, end);
        prop_assert_eq!(due.reask(), Some(&Reask::Age));
        Ok(())
    });
    reached("a return to announced", &n);
}

// ---------------------------------------------------------------------------
// The tracked transaction is never its own competitor
// ---------------------------------------------------------------------------

/// Along every run of either machine, no competitor on the record and no id
/// of a `conflicted` word is the tracked transaction, in any case; so every
/// state's own bytes restore.
#[test]
fn never_its_own_competitor() {
    let named = Cell::new(0);
    each_state(|e| {
        if let Some(Input::Evidence(Evidence::Verdict(NodeVerdict::Conflicted { competitors }))) =
            e.input
        {
            if competitors
                .iter()
                .any(|id| id.eq_ignore_ascii_case(e.after.txid()))
            {
                hit(&named);
            }
        }
        let own = |id: &str| id.eq_ignore_ascii_case(e.after.txid());
        prop_assert!(!e.after.rivals().iter().any(|r| own(r.txid())));
        prop_assert!(!conflicted(e.after).is_some_and(|cs| cs.iter().any(|id| own(id))));
        prop_assert!(State::from_compact(&e.after.to_compact()).is_ok());
        Ok(())
    });
    reached("a verdict that names the subject", &named);
}

/// On a word that is not `mined`, a `conflicted` verdict writes `conflicted`
/// whatever its list holds; every name on the list but the subject's is on
/// the word and on the record, with no proof.
#[test]
fn conflict_verdict_still_writes() {
    let n = Cell::new(0);
    each_state(|e| {
        if matches!(e.after.word(), Word::Mined(_)) {
            return Ok(());
        }
        hit(&n);
        let own = e.after.txid().to_owned();
        let upper = own.to_ascii_uppercase();
        for list in [
            vec![],
            vec![own.clone()],
            vec![upper.clone()],
            vec![own, hash(50), upper, hash(51)],
        ] {
            let others: Vec<TxId> = list
                .iter()
                .filter(|id| !id.eq_ignore_ascii_case(e.after.txid()))
                .cloned()
                .collect();
            let (t, r) = play(e.after, e.p, e.h, says(list));
            prop_assert_eq!(r, Ok(()));
            let cs = conflicted(&t);
            prop_assert!(cs.is_some_and(|cs| cs.starts_with(&others)));
            for (id, rival) in others.iter().zip(t.rivals()) {
                prop_assert_eq!(id, rival.txid());
                prop_assert!(rival.checked().is_none() && rival.standing());
            }
            prop_assert!(t.rivals().len() >= others.len());
        }
        Ok(())
    });
    reached("a word that is not mined", &n);
}

/// A verdict that names the subject alone, in either case, is the verdict
/// that names nobody: the same state on every word.
#[test]
fn conflict_verdict_of_the_subject_alone() {
    let n = Cell::new(0);
    each_state(|e| {
        hit(&n);
        let nobody = play(e.after, e.p, e.h, says(vec![]));
        for own in [
            e.after.txid().to_owned(),
            e.after.txid().to_ascii_uppercase(),
        ] {
            prop_assert_eq!(&play(e.after, e.p, e.h, says(vec![own])), &nobody);
        }
        Ok(())
    });
    reached("a state", &n);
}

/// A node's `conflicted` verdict on `competitors`.
fn says(competitors: Vec<TxId>) -> Input {
    Input::Evidence(Evidence::Verdict(NodeVerdict::Conflicted { competitors }))
}

// ---------------------------------------------------------------------------
// The selection and the reads
// ---------------------------------------------------------------------------

/// A recheck of a `conflicted` word reads one header a standing competitor
/// with a proof, no more than the record holds; a tip on an unmarked word
/// reads none.
#[test]
fn conflictReads_le() {
    let n = Cell::new(0);
    each_door_state(|e| {
        if conflicted(e.after).is_none() {
            return Ok(());
        }
        hit(&n);
        let expected = e
            .after
            .rivals()
            .iter()
            .filter(|r| r.standing() && r.checked().is_some())
            .count();
        let counting = Counting {
            inner: e.h,
            reads: Cell::new(0),
        };
        let _ = play(e.after, e.p, &counting, Input::Evidence(Evidence::Recheck));
        prop_assert_eq!(counting.reads.get() as usize, expected);
        prop_assert!(expected <= e.after.rivals().len());
        if !e.after.suspect() {
            let counting = Counting {
                inner: e.h,
                reads: Cell::new(0),
            };
            let _ = play(
                e.after,
                e.p,
                &counting,
                Input::Evidence(Evidence::Chain(tip(99, 90))),
            );
            prop_assert_eq!(counting.reads.get(), 0);
        }
        Ok(())
    });
    reached("a conflicted word", &n);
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

/// Several tracked transactions, each driven by its own trace under the
/// door, and a reorg at `fh` over headers whose roots at or above it moved:
/// `(the states before, the tracker after, the updates)`.
type Reorged = (Vec<State>, Tracker, Vec<ChainUpdate>);

fn reorged(traces: &[Trace], fh: u32, moved: &[bool]) -> Reorged {
    let mut tracker = Tracker::new(door());
    let mut h = TestHeaders::default();
    let mut before = vec![];
    for (k, (kind, trace)) in traces.iter().enumerate() {
        let subject = Subject {
            txid: hash(200 + k as u64),
            ..Subject::of(*kind)
        };
        let subject = match subject.bytes {
            Some(_) => {
                let bytes = tx_bytes(200 + k as u64, 191);
                Subject {
                    txid: txid_of(&bytes),
                    bytes: Some(bytes),
                    born_measured: subject.born_measured,
                }
            }
            None => subject,
        };
        tracker.track(&subject.txid);
        let mut w = World {
            s: subject.state(),
            subject,
            h: h.clone(),
            clock: 0,
        };
        for &(code, a, b, dt) in trace {
            w.clock += u64::from(dt);
            w.h = h.clone();
            // The world's headers move only by proofs here, so every word
            // stands on one set of headers.
            let i = input(&mut w, code, a, b);
            if let Some(i) = i {
                if !door_takes(&i) {
                    h = w.h.clone();
                    let _ = tracker.apply(&w.subject.txid, &h, i);
                }
            }
        }
        before.push(tracker.get(&w.subject.txid).unwrap().clone());
    }
    for height in fh.max(1)..=6 {
        if moved[height as usize] {
            h.move_root(height, block(height) + 900);
        }
    }
    let updates = tracker.on_chain(&h, reorg(fh));
    (before, tracker, updates)
}

fn tracker_draw() -> impl Strategy<Value = (Vec<Trace>, u32, Vec<bool>)> {
    (
        prop::collection::vec(trace(), 1..8),
        0u32..8,
        prop::collection::vec(any::<bool>(), 8),
    )
}

/// `minedAtOrAbove` and `conflictedAtOrAbove`, the two selections of a
/// reorg at `fh`.
fn selected(fh: u32, s: &State) -> bool {
    s.word().height().is_some_and(|h| fh <= h) || (conflicted(s).is_some() && rivalAtOrAbove(fh, s))
}

/// Over `Tracker::on_chain` with the door: a reorg touches no state that
/// neither selection names.
#[test]
fn reorg_touches_only_the_recheck_sets() {
    let (spared, touched) = (Cell::new(0), Cell::new(0));
    runner()
        .run(&tracker_draw(), |(traces, fh, moved)| {
            let (before, tracker, _) = reorged(&traces, fh, &moved);
            for old in &before {
                let after = tracker.get(old.txid()).unwrap();
                if selected(fh, old) {
                    hit(&touched);
                } else {
                    hit(&spared);
                    prop_assert_eq!(after, old);
                }
            }
            Ok(())
        })
        .unwrap();
    reached("a state the reorg spares", &spared);
    reached("a state the reorg selects", &touched);
}

/// The selection of a reorg is exactly the `mined` words at or above its
/// fork height and the `conflicted` words with a standing competitor at or
/// above it (`conflictReask_only`), each once and no more than the host
/// tracks (`conflictReask_bounded`).
#[test]
fn conflictReask_only() {
    let n = Cell::new(0);
    runner()
        .run(&tracker_draw(), |(traces, fh, moved)| {
            let (before, _, updates) = reorged(&traces, fh, &moved);
            let want: std::collections::BTreeSet<&str> = before
                .iter()
                .filter(|s| selected(fh, s))
                .map(State::txid)
                .collect();
            let got: Vec<&str> = updates.iter().map(|u| u.txid.as_str()).collect();
            let unique: std::collections::BTreeSet<&str> = got.iter().copied().collect();
            prop_assert_eq!(unique.len(), got.len());
            prop_assert_eq!(&unique, &want);
            prop_assert!(got.len() <= before.len());
            if before
                .iter()
                .any(|s| conflicted(s).is_some() && rivalAtOrAbove(fh, s))
            {
                hit(&n);
            }
            Ok(())
        })
        .unwrap();
    reached("a conflicted word the reorg selects", &n);
}

// ---------------------------------------------------------------------------
// The crate's own
// ---------------------------------------------------------------------------

/// The crate's own (the length rule's K4 scope; ahead of the Lean, whose
/// competitor has no length): a competitor's proof is judged by the
/// competitor's own length and never moves the tracked transaction's
/// measure, whatever that measure is, 64 included; a checked competitor
/// goes on the record with its length.
#[test]
fn a_competitors_length_is_its_own() {
    let (n, at_64) = (Cell::new(0), Cell::new(0));
    each_step(|e| {
        let Some(Input::Evidence(Evidence::Competitor(p))) = e.input else {
            return Ok(());
        };
        prop_assert_eq!(e.after.tx_len(), e.before.tx_len());
        if e.result.is_ok() && !matches!(e.before.word(), Word::Mined(_)) {
            hit(&n);
            if e.before.tx_len() == Some(AMBIGUOUS_TX_LEN) {
                hit(&at_64);
            }
            prop_assert!(conflicted(e.after).is_some());
            let entry = &e.after.rivals()[0];
            prop_assert_eq!(entry.txid(), p.txid());
            prop_assert_eq!(entry.tx_len(), Some(191));
        }
        Ok(())
    });
    reached("a competitor on the record", &n);
    reached(
        "a competitor beside a tracked transaction measured at 64",
        &at_64,
    );
}

/// The crate's own (the decoder's third shape, which it leaves as it is): no
/// run from the birth lists an id on a `conflicted` word whose entries on the
/// record are all marked gone; every listed id stands on the record.
#[test]
fn no_run_lists_an_id_whose_only_entry_is_gone() {
    let n = Cell::new(0);
    each_state(|e| {
        let Some(cs) = conflicted(e.after) else {
            return Ok(());
        };
        hit(&n);
        // Only a conflict that names nobody holds no record.
        prop_assert_eq!(e.after.rivals().is_empty(), cs.is_empty());
        for id in cs {
            prop_assert!(e
                .after
                .rivals()
                .iter()
                .any(|r| r.txid() == id && r.standing()));
        }
        Ok(())
    });
    reached("a conflicted word", &n);
}

/// The crate's own (the decoder's refusal of `conflicted` from `handed` with
/// no instance): along every run of either machine, a `conflicted` word whose
/// prior word is `handed` keeps a non-empty list, so its return gives
/// `handed` with an instance.
#[test]
fn conflicted_from_handed_keeps_its_list() {
    let n = Cell::new(0);
    each_state(|e| {
        if conflicted(e.after).is_some() && e.after.prior() == Some(&Word::Handed) {
            hit(&n);
            prop_assert!(!e.after.handed_to().is_empty());
        }
        Ok(())
    });
    reached("conflicted from handed", &n);
}
