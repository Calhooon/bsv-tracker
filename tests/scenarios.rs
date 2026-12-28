//! Local tracker projections of the seven corpus witnesses at stack pin f95520f.
//! Actual wallet calls, caches and feed delivery are integration lane work.
//! The three scenarios of `lean/Tracker/Scenarios.lean` (the latch, the
//! production proofs, the reorg nobody hears) run under both machines (for
//! #47) and give the same states.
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

/// A step of a scenario under the machine `p`, its state kept in the trail.
fn go(p: &Params, trail: &mut Vec<State>, s: &mut State, h: &TestHeaders, i: Input) {
    s.step(p, h, i).unwrap();
    trail.push(s.clone());
}

/// The scenario under the latch and under the machine with the door
/// (`Params::doors`, for #47): no step of it meets a
/// `conflicted` word, so the Lean's `stepRecheck_eq_step` says the two give
/// the same states, step by step.
fn both_machines(scenario: fn(&Params, &mut Vec<State>)) {
    let (mut latch, mut door) = (vec![], vec![]);
    scenario(&params(), &mut latch);
    scenario(&params().with_doors(true), &mut door);
    assert!(!latch.is_empty());
    assert!(latch
        .iter()
        .all(|s| !matches!(s.word(), Word::Conflicted { .. })));
    assert_eq!(latch, door);
}

fn mined_orphaned_remined_broadcaster_latch_under(p: &Params, trail: &mut Vec<State>) {
    let txid = hash(1);
    let mut s = State::new(&txid);
    let mut h = TestHeaders::default();
    announce(&mut s, &h);
    trail.push(s.clone());
    let old = proof(&txid, 100, 2);
    h.insert(&old, 100);
    go(
        p,
        trail,
        &mut s,
        &h,
        hint(HintStatus::Mined { height: 100 }, 2),
    );
    assert_eq!(s.word(), &Word::Seen);
    assert!(matches!(s.reask(), Some(Reask::Hint(_))));
    go(
        p,
        trail,
        &mut s,
        &h,
        Input::Evidence(Evidence::Proof(old.clone())),
    );
    mined(&s, 100);
    assert_eq!(s.reask(), None);
    step(
        &mut s,
        &h,
        Input::Evidence(Evidence::Chain(ChainEvent::Fork {
            height: 100,
            competing_tips: [event_header(100, 100), event_header(100, 101)],
            depth: 1,
        })),
    );
    mined(&s, 100);
    assert!(s.suspect());
    assert_eq!(s.reask(), Some(&Reask::Fork { height: 100 }));
    h.insert(&proof(&hash(3), 100, 4), 101);
    go(
        p,
        trail,
        &mut s,
        &h,
        Input::Evidence(Evidence::Chain(reorg(100))),
    );
    assert_eq!(s.word(), &Word::Stale);
    assert!(!s.suspect());
    assert_eq!(s.reask(), Some(&Reask::Reorg { fork_height: 100 }));
    let retained = s.evidence().cloned();
    go(p, trail, &mut s, &h, hint(HintStatus::StaleBlock, 3));
    assert_eq!(s.word(), &Word::Stale);
    assert_eq!(s.evidence(), retained.as_ref());
    go(
        p,
        trail,
        &mut s,
        &h,
        hint(HintStatus::Mined { height: 100 }, 4),
    );
    assert_eq!(s.word(), &Word::Stale);
    assert!(matches!(
        s.step(p, &h, Input::Evidence(Evidence::Proof(old))),
        Err(CheckError::RootMismatch(100))
    ));
    assert_eq!(s.word(), &Word::Stale);
    assert_eq!(s.reask(), Some(&Reask::ProofFailed { height: 100 }));
    go(p, trail, &mut s, &h, hint(HintStatus::Seen, 5));
    assert_eq!(s.word(), &Word::Stale);
    go(p, trail, &mut s, &h, Input::Host(HostAction::Tick(1_000)));
    assert_eq!(s.word(), &Word::Stale);
    assert!(matches!(s.reask(), Some(Reask::Hint(_))));
    let new = proof(&txid, 102, 5);
    h.insert(&new, 102);
    go(p, trail, &mut s, &h, Input::Evidence(Evidence::Proof(new)));
    mined(&s, 102);
    assert_eq!(s.reask(), None);
    go(p, trail, &mut s, &h, hint(HintStatus::StaleBlock, 1_001));
    mined(&s, 102);
    go(p, trail, &mut s, &h, Input::Host(HostAction::SpendAttempt));
    mined(&s, 102);
    assert_eq!(s.reask(), Some(&Reask::Spend));
    go(p, trail, &mut s, &h, Input::Evidence(Evidence::Recheck));
    mined(&s, 102);
    // The landed Tracker.recheck clears the completed trigger (Lean line 340).
    assert_eq!(s.reask(), None);
}

#[test]
fn mined_orphaned_remined_broadcaster_latch() {
    both_machines(mined_orphaned_remined_broadcaster_latch_under);
}

fn reorg_announced_nobody_hears_go_server_ts_client_shape_under(
    p: &Params,
    trail: &mut Vec<State>,
) {
    let txid = hash(1);
    let mut s = State::new(&txid);
    let mut h = TestHeaders::default();
    announce(&mut s, &h);
    trail.push(s.clone());
    let old = proof(&txid, 100, 2);
    h.insert(&old, 100);
    go(p, trail, &mut s, &h, Input::Evidence(Evidence::Proof(old)));
    mined(&s, 100);
    h.insert(&proof(&hash(3), 100, 4), 101);
    mined(&s, 100);
    let mut no_feed = s.clone();
    let fault = decode_envelope(br#"{"v":1,"kind":"reorg","orphanedHashes":[],"commonAncestor":"x","newTip":"y","depth":1}"#);
    assert!(matches!(
        fault,
        Err(DecodeError::UnknownShape {
            version: Some(1),
            ..
        })
    ));
    mined(&s, 100);
    let wire = serde_json::to_vec(&ChainEnvelope::new(reorg(100))).unwrap();
    let event = decode_envelope(&wire).unwrap();
    go(
        p,
        trail,
        &mut s,
        &h,
        Input::Evidence(Evidence::Chain(event)),
    );
    assert_eq!(s.word(), &Word::Stale);
    go(
        p,
        trail,
        &mut no_feed,
        &h,
        Input::Evidence(Evidence::Recheck),
    );
    assert_eq!(no_feed.word(), &Word::Stale);
    go(p, trail, &mut s, &h, Input::Host(HostAction::Tick(1_000)));
    assert_eq!(s.word(), &Word::Stale);
    go(p, trail, &mut s, &h, hint(HintStatus::Seen, 1_001));
    assert_eq!(s.word(), &Word::Stale);
    // The scenario's rows 11 and 12: on a `stale` word a spend attempt and a
    // recheck leave the pending hint's re-ask.
    go(p, trail, &mut s, &h, Input::Host(HostAction::SpendAttempt));
    assert_eq!(s.word(), &Word::Stale);
    assert!(matches!(s.reask(), Some(Reask::Hint(_))));
    go(p, trail, &mut s, &h, Input::Evidence(Evidence::Recheck));
    assert_eq!(s.word(), &Word::Stale);
    assert!(matches!(s.reask(), Some(Reask::Hint(_))));
}

#[test]
fn reorg_announced_nobody_hears_go_server_ts_client_shape() {
    both_machines(reorg_announced_nobody_hears_go_server_ts_client_shape_under);
}

fn production_proofs_orphaned_healed_without_a_hand_under(p: &Params, trail: &mut Vec<State>) {
    let mut h = TestHeaders::default();
    for n in [1, 2] {
        let txid = hash(n);
        let mut s = State::new(&txid);
        let old = proof(&txid, 100, n + 10);
        h.insert(&old, 100);
        go(
            p,
            trail,
            &mut s,
            &h,
            Input::Evidence(Evidence::Proof(old.clone())),
        );
        mined(&s, 100);
        h.insert(&proof(&hash(3), 100, 20), 101);
        go(
            p,
            trail,
            &mut s,
            &h,
            Input::Evidence(Evidence::Chain(reorg(100))),
        );
        assert_eq!(s.word(), &Word::Stale);
        assert!(s
            .step(p, &h, Input::Evidence(Evidence::Proof(old)))
            .is_err());
        assert_eq!(s.word(), &Word::Stale);
        let new = proof(&txid, 102, n + 30);
        h.insert(&new, 102);
        go(p, trail, &mut s, &h, Input::Evidence(Evidence::Proof(new)));
        mined(&s, 102);
        go(p, trail, &mut s, &h, Input::Evidence(Evidence::Recheck));
        mined(&s, 102);
        assert_eq!(
            s.evidence().unwrap().header().merkle_root,
            h.headers[&102].merkle_root
        );
    }
}

#[test]
fn production_proofs_orphaned_healed_without_a_hand() {
    both_machines(production_proofs_orphaned_healed_without_a_hand_under);
}

#[test]
fn contract_1_versioned_envelope_fails_loud() {
    let txid = hash(1);
    let mut s = State::new(&txid);
    let mut h = TestHeaders::default();
    let p = proof(&txid, 100, 2);
    h.insert(&p, 100);
    step(&mut s, &h, Input::Evidence(Evidence::Proof(p)));
    mined(&s, 100);
    let wire = serde_json::to_vec(&ChainEnvelope::new(tip(101, 101))).unwrap();
    let tip = decode_envelope(&wire).unwrap();
    step(&mut s, &h, Input::Evidence(Evidence::Chain(tip)));
    mined(&s, 100);
    let mut faults = vec![];
    for body in [
        br#"{"kind":"future","v":3}"#.as_slice(),
        br#"{"v":1,"kind":"reorg","forkHeight":100,"depth":1,"orphanedHashes":[],"newTip":"b"}"#,
    ] {
        faults.push(decode_envelope(body).unwrap_err());
        mined(&s, 100);
    }
    assert_eq!(faults[0], DecodeError::UnknownVersion(3));
    assert!(matches!(
        faults[1],
        DecodeError::UnknownShape {
            version: Some(1),
            ..
        }
    ));
    // The ruling (5) of 2026-10-20 19:4xZ (bsv-stack-lean docs/RULINGS-2026-10-12.md):
    // a `mined` word is `stale` when, and only when, its stored proof's root is
    // not the active header's root at its height; the new branch moves it.
    h.move_root(100, 101);
    step(&mut s, &h, Input::Evidence(Evidence::Chain(reorg(100))));
    assert_eq!(s.word(), &Word::Stale);
}

#[test]
fn contract_2_pending_wallet_call_tracker_projection() {
    // The approval machine owns deadline enforcement. Only its successful
    // T1 enters the tracker; the other calls produce no tracker input.
    let h = TestHeaders::default();
    let mut tracked = Tracker::new(params());
    tracked
        .apply(&hash(1), &h, Input::Host(HostAction::Build))
        .unwrap();
    assert_eq!(tracked.get(&hash(1)).unwrap().word(), &Word::Built);
    tracked
        .apply(&hash(1), &h, hint(HintStatus::Accepted, 5))
        .unwrap();
    assert_eq!(tracked.get(&hash(1)).unwrap().word(), &Word::Announced);
    for now in [60, 40, 90] {
        tracked
            .apply(&hash(1), &h, Input::Host(HostAction::Tick(now)))
            .unwrap();
        assert_eq!(tracked.get(&hash(1)).unwrap().word(), &Word::Announced);
        assert_eq!(tracked.len(), 1);
        for txid in 2..=4 {
            assert!(tracked.get(&hash(txid)).is_none());
        }
    }
    // If a wallet broadcasts anyway, the lost call cannot hide its hints.
    tracked
        .apply(&hash(3), &h, Input::Host(HostAction::Build))
        .unwrap();
    assert_eq!(tracked.get(&hash(3)).unwrap().word(), &Word::Built);
    tracked
        .apply(&hash(3), &h, hint(HintStatus::Accepted, 90))
        .unwrap();
    assert_eq!(tracked.get(&hash(3)).unwrap().word(), &Word::Announced);
    assert_eq!(tracked.len(), 2);
}

#[test]
fn contract_3_tracker_word_only_chain_word() {
    let txid = hash(1);
    let mut s = State::new(&txid);
    let mut h = TestHeaders::default();
    step(&mut s, &h, Input::Host(HostAction::Build));
    assert_eq!(s.word(), &Word::Built);
    step(&mut s, &h, hint(HintStatus::Accepted, 1));
    assert_eq!(s.word(), &Word::Announced);
    step(
        &mut s,
        &h,
        hint(
            HintStatus::Rejected {
                reason: "fee".into(),
            },
            2,
        ),
    );
    assert_eq!(s.word(), &Word::Announced);
    step(&mut s, &h, hint(HintStatus::Seen, 3));
    assert_eq!(s.word(), &Word::Seen);
    let p = proof(&txid, 100, 2);
    h.insert(&p, 100);
    step(&mut s, &h, hint(HintStatus::Mined { height: 100 }, 4));
    assert_eq!(s.word(), &Word::Seen);
    step(&mut s, &h, Input::Evidence(Evidence::Proof(p)));
    mined(&s, 100);
    // The ruling (5) of 2026-10-20 19:4xZ (bsv-stack-lean docs/RULINGS-2026-10-12.md):
    // a `mined` word is `stale` when, and only when, its stored proof's root is
    // not the active header's root at its height; the new branch moves it.
    h.move_root(100, 101);
    step(&mut s, &h, Input::Evidence(Evidence::Chain(reorg(100))));
    assert_eq!(s.word(), &Word::Stale);
    step(&mut s, &h, hint(HintStatus::Mined { height: 100 }, 5));
    assert_eq!(s.word(), &Word::Stale);
    step(&mut s, &h, hint(HintStatus::OrphanMempool, 6));
    assert_eq!(s.word(), &Word::Stale);
    let new = proof(&txid, 102, 5);
    h.insert(&new, 102);
    step(&mut s, &h, Input::Evidence(Evidence::Proof(new)));
    mined(&s, 102);
    assert_eq!(s.hints().len(), 6);
}

#[test]
fn contract_4_served_proof_tracker_projection() {
    // Only the tracker's evidence and word are replayed. The app's cache,
    // count attestation, TTL and ETag remain integration obligations.
    let txid = hash(1);
    let mut s = State::new(&txid);
    let mut h = TestHeaders::default();
    let old = proof(&txid, 100, 2);
    h.insert(&old, 100);
    step(&mut s, &h, Input::Evidence(Evidence::Proof(old)));
    mined(&s, 100);
    let old_header = s.evidence().unwrap().header().clone();
    // The ruling (5) of 2026-10-20 19:4xZ (bsv-stack-lean docs/RULINGS-2026-10-12.md):
    // a `mined` word is `stale` when, and only when, its stored proof's root is
    // not the active header's root at its height; the new branch moves it.
    h.move_root(100, 101);
    step(&mut s, &h, Input::Evidence(Evidence::Chain(reorg(100))));
    assert_eq!(s.word(), &Word::Stale);
    assert_eq!(s.evidence().unwrap().header(), &old_header);
    assert_eq!(s.word().height(), None);
    let new = proof(&txid, 102, 5);
    h.insert(&new, 102);
    step(&mut s, &h, Input::Evidence(Evidence::Proof(new)));
    mined(&s, 102);
    assert_ne!(s.evidence().unwrap().header(), &old_header);
    step(&mut s, &h, Input::Host(HostAction::Tick(1_000)));
    mined(&s, 102);
}

/// W4 of bsv-stack-lean's `docs/p0/tracker-handed-proof-2026-11-27.md`, the
/// abort during a post in flight (the rows `W4` of `lean/Tracker.lean`'s
/// `HandedRows`; for #56). The hand-over is written before the bytes leave,
/// so the abort that races the post is refused and the take that answers it
/// reads `announced`. Without the hand-over (the machine before #56) the same
/// abort and take ended `abandoned` for good:
/// `build`, `abandon`, a take: `abandoned`. With the doors on, that late take
/// is heard: `announced`, and the state says it was retaken.
#[test]
fn abort_during_a_post_in_flight_is_refused() {
    let h = TestHeaders::default();
    let mut s = State::new(hash(1));
    step(&mut s, &h, Input::Host(HostAction::Build));
    step(
        &mut s,
        &h,
        Input::Host(HostAction::HandOver {
            instance: "arc".into(),
            at: 1,
        }),
    );
    step(&mut s, &h, Input::Host(HostAction::Abandon));
    assert_eq!(s.word(), &Word::Handed);
    assert_eq!(s.handed_to(), &[HandedTo::new("arc", 1)]);
    step(
        &mut s,
        &h,
        Input::Hint(Hint::new("arc", HintStatus::Accepted, 3)),
    );
    assert_eq!(s.word(), &Word::Announced);
    assert!(s.handed_to().is_empty());

    // The trace before the hand-over: the abort wins and the take is late.
    let mut old = State::new(hash(1));
    step(&mut old, &h, Input::Host(HostAction::Build));
    step(&mut old, &h, Input::Host(HostAction::Abandon));
    let mut door = old.clone();
    let late = Input::Hint(Hint::new("arc", HintStatus::Accepted, 3));
    step(&mut old, &h, late.clone());
    assert_eq!(old.word(), &Word::Abandoned);
    assert!(!old.retaken());
    door.step(&params().with_doors(true), &h, late).unwrap();
    assert_eq!(door.word(), &Word::Announced);
    assert!(door.retaken());
}
