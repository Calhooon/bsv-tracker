//! The age clock, the pending re-ask's slot and the doors that clear it: what
//! `lean/Tracker.lean` does at the pin `docs/SPEC.md` names, one test an
//! arm, then three witness scenarios a host meets in one pass. The rows of
//! record replay the model's own `#guard` lines over the same arms
//! (`tests/tracker_rows.rs`, group `clock`); the replacement's guard and the
//! un-saying of a `seen` are in `tests/replacement.rs`.
// The lint bar binds the library; a test may unwrap, and its fixtures fail loudly
// (bsv-stack-lean #134).
#![allow(
    clippy::pedantic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic
)]
mod common;
use bsv_tracker::*;
use common::*;

fn host(action: HostAction) -> Input {
    Input::Host(action)
}
fn tick(now: u64) -> Input {
    host(HostAction::Tick(now))
}
fn hand(instance: &str, at: u64) -> Input {
    host(HostAction::HandOver {
        instance: instance.into(),
        at,
    })
}
fn discharge(instance: &str) -> Input {
    host(HostAction::Discharge {
        instance: instance.into(),
    })
}
fn says(source: &str, status: HintStatus, at: u64) -> Input {
    Input::Hint(Hint::new(source, status, at))
}
fn double_spend(rival: &str, at: u64) -> Input {
    says(
        "arc",
        HintStatus::DoubleSpend {
            competitors: vec![rival.into()],
        },
        at,
    )
}
fn verdict(v: NodeVerdict) -> Input {
    Input::Evidence(Evidence::Verdict(v))
}
fn rejected() -> NodeVerdict {
    NodeVerdict::Rejected { reason: "r".into() }
}
fn named(rival: &str) -> NodeVerdict {
    NodeVerdict::Conflicted {
        competitors: vec![rival.into()],
    }
}

/// `built`, then `announced` by an acceptance at `at`.
fn announced(at: u64) -> State {
    let h = TestHeaders::default();
    let mut s = State::new(hash(1));
    step(&mut s, &h, host(HostAction::Build));
    step(&mut s, &h, says("arc", HintStatus::Accepted, at));
    assert_eq!(s.word(), &Word::Announced);
    s
}

/// The competitor's proof at 100, and headers that carry its root.
fn rival_mined() -> (Proof, TestHeaders) {
    let p = competitor(2, 100, 3);
    let mut h = TestHeaders::default();
    h.insert(&p, 100);
    (p, h)
}

/// `Announced` at 1, `Conflicted` by a checked competitor, and that
/// competitor's block reorganised away under the doors.
fn returned() -> (State, TestHeaders, String) {
    let (p, mut h) = rival_mined();
    let rival = p.txid().to_owned();
    let mut s = announced(1);
    step(&mut s, &h, Input::Evidence(Evidence::Competitor(p)));
    h.move_root(100, 101);
    s.step(
        &params().with_doors(true),
        &h,
        Input::Evidence(Evidence::Chain(reorg(100))),
    )
    .unwrap();
    assert_eq!(s.word(), &Word::Announced);
    (s, h, rival)
}

/// `Tracker.onHint`, `NoUnmovingHintsDelay`: the clock is the time of the
/// hint that moved the word, and no hint that leaves the word where it was
/// restarts it, whatever it says and whenever it was heard.
#[test]
fn a_hint_that_moves_nothing_restarts_nothing() {
    let h = TestHeaders::default();
    let unmoving = [
        HintStatus::Accepted,
        HintStatus::MempoolPresent {
            source: "courier".into(),
        },
        HintStatus::Mined { height: 9 },
        HintStatus::StaleBlock,
        HintStatus::Rejected { reason: "r".into() },
        HintStatus::DoubleSpend {
            competitors: vec![hash(7)],
        },
        HintStatus::OrphanMempool,
        HintStatus::Unknown,
    ];
    let mut s = announced(10);
    for (n, status) in unmoving.into_iter().enumerate() {
        step(&mut s, &h, says("arc", status.clone(), 60 + n as u64));
        assert_eq!(s.word(), &Word::Announced, "{status:?}");
        assert_eq!(s.last_hint_at(), Some(10), "{status:?}");
    }
    assert_eq!(s.hints().len(), 9);
    step(&mut s, &h, tick(69));
    assert_ne!(s.reask(), Some(&Reask::Age));
    step(&mut s, &h, tick(70));
    assert_eq!(s.reask(), Some(&Reask::Age));
}

/// A sighting moves `announced` to `seen`, and the clock starts at it; a
/// repeated sighting restarts nothing.
#[test]
fn a_hint_that_moves_the_word_starts_the_clock() {
    let h = TestHeaders::default();
    let mut s = announced(10);
    step(&mut s, &h, says("arc", HintStatus::Seen, 40));
    assert_eq!(s.word(), &Word::Seen);
    assert_eq!(s.last_hint_at(), Some(40));
    step(&mut s, &h, says("arc", HintStatus::Seen, 90));
    assert_eq!(s.last_hint_at(), Some(40));
    step(&mut s, &h, tick(99));
    assert_eq!(s.reask(), None);
    step(&mut s, &h, tick(100));
    assert_eq!(s.reask(), Some(&Reask::Age));
}

/// A hint on a word nobody took, and on a word of the chain tier, moves no
/// word and so starts no clock.
#[test]
fn a_hint_on_a_word_it_does_not_move_starts_no_clock() {
    let h = TestHeaders::default();
    let mut s = State::new(hash(1));
    step(&mut s, &h, says("arc", HintStatus::Accepted, 5));
    assert_eq!(s.word(), &Word::Unknown);
    assert_eq!(s.last_hint_at(), None);
    step(&mut s, &h, verdict(rejected()));
    step(&mut s, &h, says("arc", HintStatus::Seen, 6));
    assert_eq!(s.last_hint_at(), None);
}

/// `Tracker.onTick`: an `announced` word with no clock takes the tick's time
/// and no re-ask; the pending one stands; a set clock never moves; then `Age`
/// one threshold on.
#[test]
fn a_tick_starts_an_empty_clock_and_schedules_nothing_then() {
    let (mut s, h, rival) = returned();
    let gone = Reask::CompetitorGone {
        competitors: vec![rival],
    };
    assert_eq!(s.last_hint_at(), None);
    step(&mut s, &h, tick(1_000));
    assert_eq!(s.last_hint_at(), Some(1_000));
    assert_eq!(s.reask(), Some(&gone));
    step(&mut s, &h, tick(1_059));
    assert_eq!(s.last_hint_at(), Some(1_000));
    assert_eq!(s.reask(), Some(&gone));
    step(&mut s, &h, tick(1_060));
    assert_eq!(s.last_hint_at(), Some(1_000));
    assert_eq!(s.reask(), Some(&Reask::Age));
    // No clock is started on a word nobody took.
    let mut built = State::new(hash(1));
    step(&mut built, &h, host(HostAction::Build));
    let before = built.clone();
    step(&mut built, &h, tick(1_000));
    assert_eq!(built, before);
}

/// `clearAge` and `clearReannounce` at `onCompetitor` and `onVerdict`: the
/// word leaves, and the act that posts goes with it. Every other pending
/// re-ask stays.
#[test]
fn evidence_that_ends_a_payment_clears_the_reasks_that_post() {
    let (p, h) = rival_mined();
    let evidence = [
        Input::Evidence(Evidence::Competitor(p)),
        verdict(rejected()),
        verdict(named(&hash(7))),
    ];
    let mut aged = announced(1);
    step(&mut aged, &h, tick(61));
    assert_eq!(aged.reask(), Some(&Reask::Age));
    let mut handed = State::new(hash(1));
    step(&mut handed, &h, hand("arc", 1));
    step(&mut handed, &h, tick(61));
    assert_eq!(handed.reask(), Some(&Reask::Reannounce));
    let mut hinted = announced(1);
    step(&mut hinted, &h, double_spend(&hash(7), 5));
    let kept = hinted.reask().cloned();
    assert!(matches!(kept, Some(Reask::Hint(_))));
    for input in evidence {
        for before in [&aged, &handed] {
            let mut s = before.clone();
            step(&mut s, &h, input.clone());
            assert!(s.word().chain().is_some());
            assert_eq!(s.reask(), None, "{input:?}");
            step(&mut s, &h, tick(9_000));
            assert_eq!(s.reask(), None, "{input:?}");
        }
        let mut s = hinted.clone();
        step(&mut s, &h, input.clone());
        assert_eq!(s.reask(), kept.as_ref(), "{input:?}");
    }
}

/// A take of a `handed` word and the discharge of the last instance clear a
/// pending `Reannounce`; a refusal and the discharge of one of two do not.
#[test]
fn a_take_and_the_last_discharge_clear_a_reannounce() {
    let h = TestHeaders::default();
    let mut pending = State::new(hash(1));
    step(&mut pending, &h, hand("arc", 1));
    step(&mut pending, &h, hand("taal", 2));
    step(&mut pending, &h, tick(61));
    assert_eq!(pending.reask(), Some(&Reask::Reannounce));
    for status in [
        HintStatus::Accepted,
        HintStatus::Seen,
        HintStatus::MempoolPresent {
            source: "courier".into(),
        },
    ] {
        let mut s = pending.clone();
        step(&mut s, &h, says("arc", status.clone(), 62));
        assert_ne!(s.word(), &Word::Handed);
        assert_eq!(s.reask(), None, "{status:?}");
    }
    let mut s = pending.clone();
    step(&mut s, &h, discharge("arc"));
    assert_eq!(s.word(), &Word::Handed);
    assert_eq!(s.reask(), Some(&Reask::Reannounce));
    step(&mut s, &h, discharge("taal"));
    assert_eq!(s.word(), &Word::Built);
    assert_eq!(s.reask(), None);
}

/// `Tracker.onSpendAttempt`: `Spend` on `mined` and on `conflicted`; on every
/// other word the state is as it was.
#[test]
fn a_spend_attempt_writes_spend_on_mined_and_conflicted_alone() {
    let (p, mut h) = rival_mined();
    let own = proof(&hash(1), 101, 4);
    h.insert(&own, 101);
    let born = State::new(hash(1));
    let after = |s: &State, input: Input| {
        let mut s = s.clone();
        step(&mut s, &h, input);
        s
    };
    let built = after(&born, host(HostAction::Build));
    let mined = after(&announced(1), Input::Evidence(Evidence::Proof(own)));
    let conflicted = after(&announced(1), Input::Evidence(Evidence::Competitor(p)));
    for s in [&mined, &conflicted] {
        let asked = after(s, host(HostAction::SpendAttempt));
        assert_eq!(asked.reask(), Some(&Reask::Spend));
        assert_eq!(asked.word(), s.word());
    }
    let mut moved = h.clone();
    moved.move_root(101, 102);
    let mut stale = mined.clone();
    step(&mut stale, &moved, Input::Evidence(Evidence::Recheck));
    assert_eq!(stale.word(), &Word::Stale);
    for s in [
        &born,
        &built,
        &after(&built, hand("arc", 1)),
        &announced(1),
        &after(&announced(1), says("arc", HintStatus::Seen, 2)),
        &stale,
        &after(&built, verdict(rejected())),
        &after(&built, host(HostAction::Abandon)),
    ] {
        assert_eq!(&after(s, host(HostAction::SpendAttempt)), s);
    }
}

/// The re-asks a host carries out in one pass: it feeds the inputs in order
/// and acts on each re-ask as it is written, ahead of the next input.
fn acts(s: &mut State, p: &Params, h: &TestHeaders, inputs: &[Input]) -> Vec<Reask> {
    let mut acts = vec![];
    for input in inputs {
        let before = s.reask().cloned();
        s.step(p, h, input.clone()).unwrap();
        if s.reask() != before.as_ref() {
            acts.extend(s.reask().cloned());
        }
    }
    acts
}

/// Witness 1: a word `announced` past the threshold, and a broadcaster's word
/// that names a competitor. In the one pass both are owed: the competitor's
/// read and the age ask.
#[test]
fn witness_1_a_named_competitor_and_the_age_ask_are_both_owed() {
    for p in [params(), params().with_doors(true)] {
        let h = TestHeaders::default();
        let mut s = announced(1);
        let named = Hint::new(
            "arc",
            HintStatus::DoubleSpend {
                competitors: vec![hash(7)],
            },
            500,
        );
        let owed = acts(&mut s, &p, &h, &[Input::Hint(named.clone()), tick(500)]);
        assert_eq!(owed, [Reask::Hint(named), Reask::Age]);
        assert_eq!(s.word(), &Word::Announced);
    }
}

/// Witness 2: a return from a conflict long after the take. The pass asks our
/// proof and the competitor's again (`CompetitorGone`) and nothing else: the
/// clock is empty, so the age act, which posts, is not owed until one
/// threshold after the tick that starts it. That the replacement is shut at
/// this pass too is `tests/replacement.rs`,
/// `a_return_from_a_conflict_is_no_reason_to_replace`.
#[test]
fn witness_2_a_return_from_a_conflict_asks_again_and_posts_nothing() {
    let (p, mut h) = rival_mined();
    let gone = Reask::CompetitorGone {
        competitors: vec![p.txid().to_owned()],
    };
    let doors = params().with_doors(true);
    let mut s = announced(1);
    step(&mut s, &h, Input::Evidence(Evidence::Competitor(p)));
    h.move_root(100, 101);
    let pass = [Input::Evidence(Evidence::Chain(reorg(100))), tick(5_000)];
    let first = acts(&mut s, &doors, &h, &pass[..1]);
    assert_eq!(first, std::slice::from_ref(&gone));
    assert_eq!(s.word(), &Word::Announced);
    assert_eq!(s.last_hint_at(), None);
    assert_eq!(acts(&mut s, &doors, &h, &pass[1..]), []);
    assert_eq!(s.reask(), Some(&gone));
    assert_eq!(acts(&mut s, &doors, &h, &[tick(5_059)]), []);
    assert_eq!(acts(&mut s, &doors, &h, &[tick(5_060)]), [Reask::Age]);
}

/// Witness 3: `announced`, a word that names a competitor, then a spend
/// attempt. The pending re-ask stands, and so does the whole state.
#[test]
fn witness_3_a_spend_attempt_leaves_the_pending_reask() {
    let h = TestHeaders::default();
    let mut s = announced(1);
    step(&mut s, &h, double_spend(&hash(7), 5));
    let before = s.clone();
    assert!(matches!(before.reask(), Some(Reask::Hint(_))));
    step(&mut s, &h, host(HostAction::SpendAttempt));
    assert_eq!(s, before);
}
