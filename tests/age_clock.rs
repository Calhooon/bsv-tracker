//! The age clock, the pending re-ask's slot and the doors that clear it: what
//! `lean/Tracker.lean` does since the pin `docs/SPEC.md` names, one test an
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
fn says(source: &str, status: HintStatus, at: u64) -> Input {
    Input::Hint(Hint::new(source, status, at))
}
fn verdict(v: NodeVerdict) -> Input {
    Input::Evidence(Evidence::Verdict(v))
}
fn rejected() -> NodeVerdict {
    NodeVerdict::Rejected { reason: "r".into() }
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
