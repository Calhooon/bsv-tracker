//! Four randomized statements named for the Lean theorems they exercise.
//! 256 reproducible traces per theorem, using an explicit ChaCha seed and no
//! failure persistence, network, clock or storage.
//!
//! The traces draw the tracked transaction (`Subject`: a txid alone, or bytes
//! of 63, 64, 65 or 191, born measured or from its txid), its own proofs by
//! either constructor at a length that agrees with it or not, and the measure
//! act at random places (GHSA-jjhc-7hvh-c3hm, BRC-237); the length rule's own
//! statements are `tests/length_properties.rs`. The host acts include the
//! three of the hand-over (for #56): a hand-over to one of three instances,
//! a discharge, the end of a hold; the word `handed`'s own statements are
//! `tests/handed_properties.rs`.
//!
//! Three of the four run each trace under both machines (for #47): the latch
//! (the Lean's `step`) and the machine with the door
//! (`Params::doors`, the Lean's `stepRecheck`), and a
//! competitor's proof is one of two competitors' (`tx_bytes(2, 191)` and
//! `tx_bytes(3, 191)`), built from its bytes. `same_evidence_same_word` runs
//! over the latch alone: theorem (iv) is a statement of `step`, and over the
//! door two hosts agree on the word only where they hold the same record of
//! the conflict (the Lean's `sameViewOtherRecord`); the recheck's own
//! statements are `tests/recheck_properties.rs`.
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
use proptest::prelude::*;
use proptest::test_runner::{Config, RngAlgorithm, TestRng, TestRunner};

/// The two machines: the latch, then the machine with the door.
const MODES: [bool; 2] = [false, true];

/// The tests' parameters under the machine `door` names.
fn machine(door: bool) -> Params {
    params().with_doors(door)
}

/// A hint or a host act, which answers no error, under `p`.
fn play(s: &mut State, p: &Params, h: &TestHeaders, i: Input) {
    s.step(p, h, i).unwrap();
}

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

/// A subject's kind and its acts: code, height, sibling and two noises.
type Trace = (u8, Vec<(u8, u32, u64, u8, u8)>);

fn trace() -> impl Strategy<Value = Trace> {
    (
        any::<u8>(),
        prop::collection::vec(
            (0u8..17, 1u32..12, 20u64..40, any::<u8>(), any::<u8>()),
            1..80,
        ),
    )
}

fn status(code: u8, height: u32, observed: u64) -> Input {
    hint(
        match code % 9 {
            0 => HintStatus::Accepted,
            1 => HintStatus::Seen,
            2 => HintStatus::Mined { height },
            3 => HintStatus::StaleBlock,
            4 => HintStatus::Rejected {
                reason: format!("reason-{code}"),
            },
            5 => HintStatus::DoubleSpend {
                competitors: vec![hash(2)],
            },
            6 => HintStatus::OrphanMempool,
            7 => HintStatus::MempoolPresent {
                source: format!("courier-{code}"),
            },
            _ => HintStatus::Unknown,
        },
        observed,
    )
}

/// Every host act: the four of before and the three of the hand-over (for
/// #56), to one of three instances, at the act's time.
fn host(code: u8, observed: u64) -> Input {
    Input::Host(match code % 7 {
        0 => HostAction::Build,
        1 => HostAction::Abandon,
        2 => HostAction::SpendAttempt,
        3 => HostAction::Tick(observed),
        k => hand_act(k - 4 + 3 * (code / 7), observed),
    })
}

/// An input of the machine, or (`None`) the measure act, which is a method
/// of the state and no input (the plan's K12).
fn act(
    s: &mut State,
    p: &Params,
    subject: &Subject,
    h: &TestHeaders,
    a: Option<Input>,
) -> Result<(), CheckError> {
    match a {
        Some(i) => s.step(p, h, i),
        None => subject.measure(s),
    }
}

/// Each step supplies exactly one immutable snapshot, as in Tracker.Trace.
/// The subject's own proof takes the road `road` names (`Subject::own`).
fn input(
    h: &mut TestHeaders,
    subject: &Subject,
    code: u8,
    height: u32,
    sibling: u64,
    road: u8,
) -> Option<Input> {
    h.fault = false;
    if code == 16 {
        return None;
    }
    let own = subject.own(height, sibling, road);
    let other = competitor(2 + sibling % 2, height, sibling);
    Some(Input::Evidence(match code {
        0 => {
            h.insert(&own, u64::from(height));
            Evidence::Proof(own)
        }
        1 => {
            h.insert(&other, u64::from(height));
            Evidence::Proof(own)
        }
        2 => {
            h.fault = true;
            Evidence::Proof(own)
        }
        3 => {
            h.insert(&own, u64::from(height));
            Evidence::Recheck
        }
        4 => {
            h.insert(&other, u64::from(height));
            Evidence::Competitor(other)
        }
        5 => {
            h.insert(&own, u64::from(height));
            Evidence::Competitor(other)
        }
        6 => Evidence::Chain(reorg(height)),
        7 => Evidence::Chain(fork(height)),
        8 => Evidence::Chain(tip(height, 90)),
        9 => Evidence::Chain(ChainEvent::Invalidated {
            block_hash: hash(u64::from(height)),
        }),
        10 => Evidence::Chain(ChainEvent::Frozen {
            outpoint: Outpoint {
                txid: subject.txid.clone(),
                vout: 0,
            },
        }),
        11 => Evidence::Chain(ChainEvent::TipAge {
            seconds: sibling,
            tip: event_header(height, 90),
        }),
        12 => Evidence::Verdict(NodeVerdict::Rejected {
            reason: format!("node-{height}"),
        }),
        13 => Evidence::Verdict(NodeVerdict::Conflicted {
            competitors: vec![hash(sibling)],
        }),
        14 => {
            h.headers.clear();
            Evidence::Recheck
        }
        _ => {
            h.fault = true;
            Evidence::Recheck
        }
    }))
}

#[test]
fn mined_implies_checked_proof() {
    runner()
        .run(&trace(), |(kind, trace)| {
            let subject = Subject::of(kind);
            for p in MODES.map(machine) {
                let mut s = subject.state();
                let mut h = TestHeaders::default();
                for &(code, height, sibling, noise, time) in &trace {
                    let a = input(&mut h, &subject, code, height, sibling, noise);
                    let _ = act(&mut s, &p, &subject, &h, a);
                    play(&mut s, &p, &h, status(noise, height, u64::from(time)));
                    play(&mut s, &p, &h, host(noise, u64::from(time)));
                    if let Word::Mined(mined) = s.word() {
                        let checked = s.evidence().unwrap();
                        prop_assert_eq!(mined.height(), checked.proof().height());
                        prop_assert_eq!(mined.checked(), checked);
                        prop_assert_eq!(checked.proof().txid(), s.txid());
                        prop_assert_eq!(
                            checked
                                .proof()
                                .path()
                                .compute_root(Some(s.txid().parse().unwrap()))
                                .unwrap(),
                            checked.header().merkle_root.clone()
                        );
                        prop_assert!(checked.depth() >= 1);
                        prop_assert!(s.tx_len() != Some(AMBIGUOUS_TX_LEN));
                        // A proof that writes `mined` leaves no instance named.
                        prop_assert!(s.handed_to().is_empty());
                    }
                }
            }
            Ok(())
        })
        .unwrap();
}

// The ruling (5) of 2026-10-20 19:4xZ (bsv-stack-lean docs/RULINGS-2026-10-12.md),
// theorem `stale_iff_header_inactive` in place of (ii) `reorg_reasks_at_or_above`:
// a `mined` word is `stale` when, and only when, its stored proof's root is not
// the active header's root at its height. "At or above the fork point" stays as
// the bound of the recheck: the reorg selects exactly those words, and only the
// ones whose root the host's headers moved go stale with `Reask::Reorg`.
#[test]
fn stale_iff_header_inactive() {
    let states = prop::collection::vec((1u32..20, 0u8..5), 1..40);
    let moved = prop::collection::vec(any::<bool>(), 20);
    runner()
        .run(
            &(states, 0u32..22, moved),
            |(states, fork_height, moved)| {
                for p in MODES.map(machine) {
                    let mut tracker = Tracker::new(p);
                    let mut h = TestHeaders::default();
                    let mut before = vec![];
                    for (n, &(height, kind)) in states.iter().enumerate() {
                        // Kind 0 is mined on a stated length; kind 1 is tracked
                        // from its bytes and mined by a proof built from them;
                        // kind 4 is tracked from 64 bytes, which take no proof.
                        let n = n as u64 + 100;
                        let bytes = match kind {
                            1 => Some(tx_bytes(n, 191)),
                            4 => Some(tx_bytes(n, 64)),
                            _ => None,
                        };
                        let txid = match &bytes {
                            Some(b) => tracker.track_bytes(b).unwrap().txid().to_owned(),
                            None => tracker.track(hash(n)).txid().to_owned(),
                        };
                        match kind {
                            0 | 1 => {
                                let p = match &bytes {
                                    Some(b) => proof_of(b, height, 1_000),
                                    None => proof(&txid, height, 1_000),
                                };
                                h.insert(&p, u64::from(height));
                                tracker
                                    .apply(&txid, &h, Input::Evidence(Evidence::Proof(p)))
                                    .unwrap();
                            }
                            2 => {
                                tracker
                                    .apply(&txid, &h, Input::Host(HostAction::Build))
                                    .unwrap();
                            }
                            3 => {
                                tracker
                                    .apply(
                                        &txid,
                                        &h,
                                        Input::Evidence(Evidence::Verdict(NodeVerdict::Rejected {
                                            reason: "node".into(),
                                        })),
                                    )
                                    .unwrap();
                            }
                            _ => {
                                let p = Proof::with_stated_len(
                                    &txid,
                                    63,
                                    path_of(&txid, height, 1_000),
                                )
                                .unwrap();
                                h.insert(&p, u64::from(height));
                                let refused =
                                    tracker.apply(&txid, &h, Input::Evidence(Evidence::Proof(p)));
                                prop_assert_eq!(refused, Err(CheckError::AmbiguousLength));
                            }
                        }
                        before.push(tracker.get(&txid).unwrap().clone());
                    }
                    // The new branch: some heights at or above the fork carry new roots.
                    for height in fork_height.max(1)..20 {
                        if moved[height as usize] {
                            h.move_root(height, u64::from(height) + 500);
                        }
                    }
                    let affected = tracker.on_chain(&h, reorg(fork_height));
                    let expected = before
                        .iter()
                        .filter(|s| s.word().height().is_some_and(|h| h >= fork_height))
                        .count();
                    prop_assert_eq!(affected.len(), expected);
                    prop_assert!(affected.len() <= before.len());
                    for old in before {
                        let after = tracker.get(old.txid()).unwrap();
                        let Some(height) = old.word().height().filter(|h| *h >= fork_height) else {
                            prop_assert_eq!(after, &old);
                            continue;
                        };
                        prop_assert!(affected
                            .iter()
                            .any(|u| u.txid == old.txid() && u.result.is_ok()));
                        prop_assert_eq!(after.evidence(), old.evidence());
                        prop_assert!(!after.suspect());
                        let active = &h.headers[&height].merkle_root;
                        if active == old.evidence().unwrap().root() {
                            prop_assert_eq!(after, &old);
                        } else {
                            prop_assert_eq!(after.word(), &Word::Stale);
                            let reorg = Reask::Reorg { fork_height };
                            prop_assert_eq!(after.reask(), Some(&reorg));
                        }
                    }
                }
                Ok(())
            },
        )
        .unwrap();
}

#[test]
fn hint_changes_no_chain_word() {
    runner()
        .run(&trace(), |(kind, trace)| {
            let subject = Subject::of(kind);
            for p in MODES.map(machine) {
                let mut s = subject.state();
                let mut h = TestHeaders::default();
                for &(code, height, sibling, noise, time) in &trace {
                    let a = input(&mut h, &subject, code, height, sibling, noise);
                    let _ = act(&mut s, &p, &subject, &h, a);
                    play(&mut s, &p, &h, host(noise, u64::from(time)));
                    let before = s.clone();
                    play(&mut s, &p, &h, status(noise, height, u64::from(time)));
                    prop_assert_eq!(s.word().chain(), before.word().chain());
                    prop_assert_eq!(s.evidence(), before.evidence());
                    prop_assert_eq!(s.suspect(), before.suspect());
                    prop_assert_eq!(s.tx_len(), before.tx_len());
                    if s.word() != before.word() {
                        // An `abandoned` word is raised over the doors alone.
                        let heard = p.doors && before.word() == &Word::Abandoned;
                        prop_assert_eq!(s.retaken(), before.retaken() || heard);
                        let raised = match before.word() {
                            Word::Built | Word::Handed => {
                                matches!(s.word(), Word::Announced | Word::Seen)
                            }
                            Word::Announced => s.word() == &Word::Seen,
                            Word::Abandoned => {
                                heard && matches!(s.word(), Word::Announced | Word::Seen)
                            }
                            _ => false,
                        };
                        prop_assert!(raised);
                        // A hint that moves the word empties the list.
                        prop_assert!(s.handed_to().is_empty());
                    } else {
                        prop_assert_eq!(s.handed_to(), before.handed_to());
                    }
                    // A hint writes no record of a conflict.
                    prop_assert_eq!(s.rivals(), before.rivals());
                    prop_assert_eq!(s.prior(), before.prior());
                }
            }
            Ok(())
        })
        .unwrap();
}

/// Theorem (iv), over the latch alone (`State::step` with
/// `Params::doors` off): the Lean states it of `step`, and over
/// the door equal views of two states that hold different records of a
/// conflict give different words (`sameViewOtherRecord`).
#[test]
fn same_evidence_same_word() {
    runner()
        .run(&trace(), |(kind, trace)| {
            let subject = Subject::of(kind);
            let mut a = subject.state();
            let mut b = a.clone();
            let mut h = TestHeaders::default();
            for (code, height, sibling, noise_a, noise_b) in trace {
                // One road for both: the evidence is the same.
                let i = input(&mut h, &subject, code, height, sibling, noise_a ^ noise_b);
                step(&mut a, &h, status(noise_a, height, u64::from(noise_a)));
                step(&mut b, &h, status(noise_b, height, u64::from(noise_b)));
                step(&mut a, &h, host(noise_a, u64::from(noise_a)));
                step(&mut b, &h, host(noise_b, u64::from(noise_b)));
                let result_a = act(&mut a, &params(), &subject, &h, i.clone());
                let result_b = act(&mut b, &params(), &subject, &h, i);
                prop_assert_eq!(result_a, result_b);
                prop_assert_eq!(a.tx_len(), b.tx_len());
                prop_assert_eq!(a.word().chain(), b.word().chain());
                prop_assert_eq!(a.evidence(), b.evidence());
                prop_assert_eq!(a.suspect(), b.suspect());
            }
            Ok(())
        })
        .unwrap();
}
