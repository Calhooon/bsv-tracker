//! When a host may open a replacement spend, and the time of the un-saying it
//! waits from: `State::replacement_allowed` mirrors
//! `Broadcaster.replacementAllowed`, and `State::unsaid_at` the field
//! `unsaidAt` of `lean/Tracker.lean`. The threshold is 10 throughout, as in
//! the model's own guards over the same rows.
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
use HintStatus::{Accepted, Seen, Unknown};

/// The age threshold.
const AGE: u64 = 10;

fn doors() -> Params {
    Params::new(AGE, 1).with_doors(true)
}
fn allowed(s: &State, now: u64) -> bool {
    s.replacement_allowed(&doors(), now)
}
fn act(s: &mut State, h: &TestHeaders, i: Input) {
    s.step(&doors(), h, i).unwrap();
}
fn tick(s: &mut State, now: u64) {
    act(
        s,
        &TestHeaders::default(),
        Input::Host(HostAction::Tick(now)),
    );
}
/// The words of `heard`, each a source, a status and a time, in order.
fn hear(s: &State, heard: &[(&str, HintStatus, u64)]) -> State {
    let mut s = s.clone();
    for (source, status, at) in heard {
        let hint = Hint::new(*source, status.clone(), *at);
        act(&mut s, &TestHeaders::default(), Input::Hint(hint));
    }
    s
}
/// A `built` transaction, then the words of `heard`.
fn built_then(heard: &[(&str, HintStatus, u64)]) -> State {
    let mut s = State::new(hash(1));
    act(
        &mut s,
        &TestHeaders::default(),
        Input::Host(HostAction::Build),
    );
    hear(&s, heard)
}
/// A row whose word a store's merge raised: the word alone, no clock, no
/// hint and no un-saying. `tag` is the word's in the compact form.
fn merged(tag: u8, word: &Word) -> State {
    let mut bytes = State::new(hash(1)).to_compact();
    bytes[34] = tag;
    let s = State::from_compact(&bytes).unwrap();
    assert_eq!(s.word(), word);
    assert_eq!((s.last_hint_at(), s.unsaid_at()), (None, None));
    assert!(s.hints().is_empty());
    s
}

#[test]
fn an_announced_word_is_open_one_threshold_after_it_moved() {
    let s = built_then(&[("a", Accepted, 1)]);
    assert!(!allowed(&s, 5));
    assert!(!allowed(&s, 10));
    assert!(allowed(&s, 11));
    // Words that leave the word at `announced` neither shut it nor delay it.
    let again = hear(&s, &[("a", Accepted, 6), ("b", Accepted, 9)]);
    assert!(!allowed(&again, 10));
    assert!(allowed(&again, 11));
    // It is asked of a state and moves nothing in it.
    let before = again.clone();
    let _ = allowed(&again, 11);
    assert_eq!(again, before);
}

/// `Broadcaster.replacement_refused_while_seen`.
#[test]
fn it_is_refused_while_any_instance_newest_word_is_seen() {
    let s = built_then(&[("a", Accepted, 1), ("b", Seen, 50)]);
    for now in [60, 100, u64::MAX] {
        assert!(!allowed(&s, now), "{now}");
    }
    // Another instance's word does not un-say it.
    let s = hear(&s, &[("a", Accepted, 70)]);
    assert_eq!(s.unsaid_at(), None);
    assert!(!allowed(&s, u64::MAX));
}

/// `Tracker.unsaysLastSeen`: the hint after which no instance's newest word
/// is `seen`, where one was, writes its time, and no other input does.
#[test]
fn the_hint_that_unsays_the_last_seen_writes_its_time() {
    for status in [
        Accepted,
        Unknown,
        HintStatus::StaleBlock,
        HintStatus::Mined { height: 9 },
        HintStatus::Rejected { reason: "r".into() },
        HintStatus::DoubleSpend {
            competitors: vec![hash(7)],
        },
    ] {
        let s = built_then(&[("a", Seen, 1), ("a", status.clone(), 100)]);
        assert_eq!(s.unsaid_at(), Some(100), "{status:?}");
        // The clock is the word's, which did not move.
        assert_eq!((s.word(), s.last_hint_at()), (&Word::Seen, Some(1)));
        // Later words that un-say nothing leave it.
        let later = hear(&s, &[("a", Accepted, 105), ("b", Accepted, 106)]);
        assert_eq!(later.unsaid_at(), Some(100), "{status:?}");
    }
    // Two instances say `seen`: the first un-saying leaves one standing.
    let two = built_then(&[("a", Seen, 1), ("b", Seen, 2), ("a", Accepted, 100)]);
    assert_eq!(two.unsaid_at(), None);
    let none = hear(&two, &[("b", Accepted, 101)]);
    assert_eq!(none.unsaid_at(), Some(101));
    // Said again and un-said again: the newest un-saying's time.
    let again = hear(&none, &[("b", Seen, 115), ("b", Accepted, 116)]);
    assert_eq!(again.unsaid_at(), Some(116));
    // Nobody said `seen`: nothing to un-say.
    let never = built_then(&[("a", Accepted, 1), ("a", Unknown, 2)]);
    assert_eq!(never.unsaid_at(), None);
}

/// `Broadcaster.UnsayingWaitsOneThreshold`.
#[test]
fn after_the_last_seen_is_unsaid_it_waits_one_threshold() {
    for unsaying in [Accepted, Unknown] {
        let s = built_then(&[("a", Seen, 1), ("a", unsaying, 100)]);
        assert!((100..110).all(|now| !allowed(&s, now)));
        assert!(allowed(&s, 110));
        // A further word that is no `seen` extends nothing, whoever says it.
        for source in ["a", "b"] {
            let more = hear(&s, &[(source, Accepted, 105)]);
            assert!(!allowed(&more, 109) && allowed(&more, 110), "{source}");
        }
        // A new `seen` shuts it.
        assert!(!allowed(&hear(&s, &[("b", Seen, 105)]), 1_000));
        // The age re-ask does not wait for it: due on the word's clock.
        let mut due = s.clone();
        tick(&mut due, 100);
        assert_eq!(due.reask(), Some(&Reask::Age));
    }
    // The un-saying is one threshold old and the age is not yet due.
    let s = built_then(&[("a", Seen, 50), ("a", Accepted, 45)]);
    assert!(!allowed(&s, 59));
    assert!(allowed(&s, 60));
}

/// `Broadcaster.replacement_refused_while_seen_unsaid_by_none`: a `seen` word
/// a merge wrote carries no hint, and is a `seen` that still stands.
#[test]
fn a_seen_word_nobody_unsaid_is_refused_at_every_moment() {
    let mut s = merged(3, &Word::Seen);
    tick(&mut s, 50);
    assert_eq!((s.last_hint_at(), s.unsaid_at()), (Some(50), None));
    let mut due = s.clone();
    tick(&mut due, 60);
    assert_eq!(due.reask(), Some(&Reask::Age));
    let told = hear(&s, &[("a", Accepted, 55)]);
    for now in (0..300).chain([u64::MAX]) {
        assert!(!allowed(&s, now) && !allowed(&told, now), "{now}");
    }
    // A `seen` heard and then un-said opens it one threshold later.
    let unsaid = hear(&s, &[("a", Seen, 65), ("a", Accepted, 70)]);
    assert!(!allowed(&unsaid, 79));
    assert!(allowed(&unsaid, 80));
}

/// `Broadcaster.replacement_shut_without_clock`.
#[test]
fn a_word_with_no_clock_is_shut_until_a_tick_and_one_threshold() {
    let s = merged(2, &Word::Announced);
    assert!(!allowed(&hear(&s, &[("a", Accepted, 10)]), 100_000));
    let mut ticked = s;
    tick(&mut ticked, 20);
    assert!(!allowed(&ticked, 29));
    assert!(allowed(&ticked, 30));
}

/// `Broadcaster.ReturnWaits`.
#[test]
fn a_return_from_a_conflict_is_no_reason_to_replace() {
    let rival = competitor(2, 100, 3);
    let mut h = TestHeaders::default();
    h.insert(&rival, 100);
    let mut s = built_then(&[("a", Accepted, 2), ("a", Accepted, 95)]);
    assert!(allowed(&s, 96));
    act(&mut s, &h, Input::Evidence(Evidence::Competitor(rival)));
    assert!(!allowed(&s, 100_000));
    h.move_root(100, 101);
    act(&mut s, &h, Input::Evidence(Evidence::Chain(reorg(100))));
    assert_eq!(s.word(), &Word::Announced);
    assert!(!allowed(&s, 96) && !allowed(&s, 100_000));
    tick(&mut s, 100);
    assert!(!allowed(&s, 109));
    assert!(allowed(&s, 110));
}

/// Only `announced` and `seen` are ever open.
#[test]
fn every_other_word_is_shut() {
    let shut = |s: &State| {
        for now in [0, 1_000, u64::MAX] {
            assert!(!allowed(s, now), "{:?} at {now}", s.word());
        }
    };
    let h = TestHeaders::default();
    let mut s = State::new(hash(1));
    shut(&s);
    act(&mut s, &h, Input::Host(HostAction::Build));
    shut(&s);
    let hand = HostAction::HandOver {
        instance: "a".into(),
        at: 1,
    };
    act(&mut s, &h, Input::Host(hand));
    shut(&s);
    let taken = built_then(&[("a", Accepted, 1)]);
    let mut rejected = taken.clone();
    let verdict = NodeVerdict::Rejected { reason: "r".into() };
    act(
        &mut rejected,
        &h,
        Input::Evidence(Evidence::Verdict(verdict)),
    );
    shut(&rejected);
    let (p, mut hp) = (proof(&hash(1), 10, 2), TestHeaders::default());
    hp.insert(&p, 10);
    let mut chain = taken;
    act(&mut chain, &hp, Input::Evidence(Evidence::Proof(p)));
    mined(&chain, 10);
    shut(&chain);
    hp.move_root(10, 77);
    act(&mut chain, &hp, Input::Evidence(Evidence::Recheck));
    assert_eq!(chain.word(), &Word::Stale);
    shut(&chain);
}
