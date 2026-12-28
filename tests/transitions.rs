//! Branch witnesses for the charter's transition table and host boundary.
// The lint bar binds the library; a test may unwrap, and its fixtures fail loudly
// (bsv-stack-lean #134).
#![allow(
    clippy::pedantic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic
)]
mod common;
use bsv_rs::transaction::{MerkleHash, MerklePath, MerklePathLeaf, Txid};
use bsv_tracker::*;
use common::*;
use std::cell::Cell;

#[test]
fn proof_checks_fail_closed_and_bind_the_tracked_txid() {
    let txid = hash(1);
    let mut s = State::new(&txid);
    let mut h = TestHeaders::default();
    announce(&mut s, &h);
    let p = proof(&txid, 10, 2);
    assert_eq!(
        s.step(&params(), &h, Input::Evidence(Evidence::Proof(p.clone()))),
        Err(CheckError::Unavailable(10))
    );
    assert_eq!(s.word(), &Word::Seen);
    assert_eq!(s.evidence(), None);
    h.fault = true;
    assert!(matches!(
        s.step(&params(), &h, Input::Evidence(Evidence::Proof(p.clone()))),
        Err(CheckError::Headers(_))
    ));
    assert_eq!(s.word(), &Word::Seen);
    h.fault = false;
    h.insert(&p, 10);
    h.tip = 9;
    assert_eq!(
        s.step(&params(), &h, Input::Evidence(Evidence::Proof(p.clone()))),
        Err(CheckError::Unavailable(10))
    );
    h.tip = 14;
    step(&mut s, &h, Input::Evidence(Evidence::Proof(p)));
    mined(&s, 10);
    assert_eq!(s.evidence().unwrap().depth(), 5);
    let saved = s.evidence().cloned();
    let other = proof(&hash(2), 10, 1);
    assert_eq!(
        s.step(&params(), &h, Input::Evidence(Evidence::Proof(other))),
        Err(CheckError::TxidMismatch)
    );
    mined(&s, 10);
    assert_eq!(s.evidence(), saved.as_ref());
}

#[test]
fn malformed_sdk_paths_are_rejected_before_root_reduction() {
    let txid = hash(1);
    for path in [
        MerklePath {
            block_height: 1,
            path: vec![],
        },
        MerklePath {
            block_height: 1,
            path: vec![vec![]],
        },
        MerklePath {
            block_height: 1,
            path: vec![vec![]; 65],
        },
    ] {
        assert!(matches!(
            Proof::with_stated_len(&txid, STATED_LEN, path),
            Err(CheckError::InvalidProof(_))
        ));
    }
    assert!(Proof::with_stated_len(
        "not a txid",
        STATED_LEN,
        MerklePath::from_coinbase_txid(txid.parse().unwrap(), 1)
    )
    .is_err());
    assert!(Proof::with_stated_len(
        hash(2),
        STATED_LEN,
        MerklePath::from_coinbase_txid(txid.parse().unwrap(), 1)
    )
    .is_err());
}

/// Issue 44: a sibling that is not 64 hex digits is no node of a path. The
/// leaf that would hold it cannot be built, so no path or proof holds one.
/// Until bsv-rs 0.9 a sibling of 62 or 63 digits was paired. It reduced to a
/// root no header carries, but for a right-hand sibling that had lost its
/// leading zero: that one was padded back and reduced to the true root.
#[test]
fn a_sibling_that_is_not_64_hex_digits_cannot_be_built() {
    for sibling in [
        "zz".repeat(32),
        hash(2)[..63].to_string(),
        "ab".repeat(31),
        "ab".repeat(33),
        String::new(),
    ] {
        assert!(MerkleHash::from_hex(&sibling).is_err(), "{sibling:?}");
        assert!(Txid::from_hex(&sibling).is_err(), "{sibling:?}");
    }
    let txid = hash(1);
    let of = |sibling: &str| {
        let leaves = vec![
            MerklePathLeaf::new_txid(0, txid.parse().unwrap()),
            MerklePathLeaf::new(1, sibling.parse().unwrap()),
        ];
        Proof::with_stated_len(&txid, STATED_LEN, MerklePath::new(1, vec![leaves]).unwrap())
            .unwrap()
    };
    // Upper case names the same node.
    let sibling = "ab".repeat(32);
    assert_eq!(of(&sibling), of(&sibling.to_ascii_uppercase()));
}

/// BRC-240, through bsv-rs: a step on the txid's own path whose two nodes are
/// the 64 bytes of a transaction proves nothing, by either road to a proof.
#[test]
fn a_step_that_decodes_as_a_transaction_is_no_proof() {
    let v: serde_json::Value =
        serde_json::from_str(include_str!("vectors/brc237/t64.json")).unwrap();
    let raw = v["raw_tx"].as_str().unwrap();
    let raw: Vec<u8> = (0..64)
        .map(|i| u8::from_str_radix(&raw[2 * i..2 * i + 2], 16).unwrap())
        .collect();
    let left = Txid::from_wire_bytes(raw[..32].try_into().unwrap());
    let of = |right: [u8; 32]| {
        let leaves = vec![
            MerklePathLeaf::new_txid(0, left),
            MerklePathLeaf::new(1, MerkleHash::from_wire_bytes(right)),
        ];
        let path = MerklePath::new(1, vec![leaves]).unwrap();
        Proof::with_stated_len(left.to_string(), STATED_LEN, path)
    };
    assert!(matches!(
        of(raw[32..].try_into().unwrap()),
        Err(CheckError::InvalidProof(_))
    ));
    // The same txid beside a node that completes no transaction.
    assert!(of([0xff; 32]).is_ok());
}

#[test]
fn age_abandon_and_agreeing_hints_follow_the_lean_table() {
    let h = TestHeaders::default();
    let mut s = State::new(hash(1));
    step(&mut s, &h, Input::Host(HostAction::Abandon));
    assert_eq!(s.word(), &Word::Abandoned);
    step(&mut s, &h, Input::Host(HostAction::Build));
    assert_eq!(s.word(), &Word::Abandoned);
    let mut s = State::new(hash(1));
    step(&mut s, &h, Input::Host(HostAction::Build));
    step(&mut s, &h, hint(HintStatus::Accepted, 10));
    assert_eq!(s.word(), &Word::Announced);
    assert_eq!(s.reask(), None);
    step(&mut s, &h, Input::Host(HostAction::Abandon));
    assert_eq!(s.word(), &Word::Announced);
    step(&mut s, &h, Input::Host(HostAction::Tick(69)));
    assert_eq!(s.reask(), None);
    step(&mut s, &h, Input::Host(HostAction::Tick(70)));
    assert_eq!(s.reask(), Some(&Reask::Age));
    step(&mut s, &h, hint(HintStatus::Accepted, 71));
    assert_eq!(s.reask(), Some(&Reask::Age));
    step(&mut s, &h, hint(HintStatus::Seen, 72));
    assert_eq!(s.word(), &Word::Seen);
    step(&mut s, &h, hint(HintStatus::Unknown, 0));
    assert_eq!(s.last_hint_at(), Some(72));
    assert_eq!(s.hints()[0].status, HintStatus::Unknown);
    // A deadline past the clock's end is never due.
    let mut s = State::new(hash(1));
    step(&mut s, &h, Input::Host(HostAction::Build));
    step(&mut s, &h, hint(HintStatus::Seen, u64::MAX));
    step(&mut s, &h, Input::Host(HostAction::Tick(u64::MAX)));
    assert_eq!(s.last_hint_at(), Some(u64::MAX));
    assert_eq!(s.reask(), None);
}

#[test]
fn fork_tip_recheck_and_invalidation_retain_the_evidence_record() {
    let txid = hash(1);
    let p = proof(&txid, 10, 2);
    let mut h = TestHeaders::default();
    h.insert(&p, 10);
    let mut s = State::new(&txid);
    step(&mut s, &h, Input::Evidence(Evidence::Proof(p)));
    let saved = s.evidence().cloned();
    step(&mut s, &h, Input::Evidence(Evidence::Chain(fork(10))));
    mined(&s, 10);
    assert!(s.suspect());
    h.fault = true;
    assert!(s
        .step(&params(), &h, Input::Evidence(Evidence::Chain(tip(11, 11))))
        .is_err());
    mined(&s, 10);
    assert!(s.suspect());
    assert_eq!(s.reask(), Some(&Reask::Recheck));
    h.fault = false;
    step(&mut s, &h, Input::Evidence(Evidence::Chain(tip(11, 11))));
    mined(&s, 10);
    assert!(!s.suspect());
    assert_eq!(s.reask(), None);
    step(
        &mut s,
        &h,
        Input::Evidence(Evidence::Chain(ChainEvent::Invalidated {
            block_hash: hash(9),
        })),
    );
    mined(&s, 10);
    // The ruling (5) of 2026-10-20 19:4xZ (bsv-stack-lean docs/RULINGS-2026-10-12.md):
    // a `mined` word is `stale` when, and only when, its stored proof's root is
    // not the active header's root at its height; the invalidation selects the
    // word by its checked header, and the host's headers have moved the root.
    h.move_root(10, 30);
    step(
        &mut s,
        &h,
        Input::Evidence(Evidence::Chain(ChainEvent::Invalidated {
            block_hash: hash(10),
        })),
    );
    assert_eq!(s.word(), &Word::Stale);
    assert_eq!(s.evidence(), saved.as_ref());
    assert_eq!(s.reask(), Some(&Reask::Reorg { fork_height: 10 }));
}

#[test]
fn successful_recheck_clears_completed_spend_and_fork_triggers() {
    let txid = hash(1);
    let p = proof(&txid, 10, 2);
    let mut h = TestHeaders::default();
    h.insert(&p, 10);
    let mut s = State::new(&txid);
    step(&mut s, &h, Input::Evidence(Evidence::Proof(p)));
    let evidence = s.evidence().cloned();
    step(&mut s, &h, Input::Host(HostAction::SpendAttempt));
    assert_eq!(s.reask(), Some(&Reask::Spend));
    step(&mut s, &h, Input::Evidence(Evidence::Recheck));
    mined(&s, 10);
    assert_eq!(s.reask(), None);
    assert_eq!(s.evidence(), evidence.as_ref());
    step(&mut s, &h, Input::Evidence(Evidence::Chain(fork(10))));
    assert!(s.suspect());
    assert_eq!(s.reask(), Some(&Reask::Fork { height: 10 }));
    step(&mut s, &h, Input::Evidence(Evidence::Chain(tip(11, 11))));
    mined(&s, 10);
    assert!(!s.suspect());
    assert_eq!(s.reask(), None);
    assert_eq!(s.evidence(), evidence.as_ref());
}

#[test]
fn node_and_competitor_evidence_outrank_hints_but_reask_a_mined_word() {
    let mut h = TestHeaders::default();
    let mut s = State::new(hash(1));
    step(
        &mut s,
        &h,
        Input::Evidence(Evidence::Verdict(NodeVerdict::Rejected {
            reason: "node policy".into(),
        })),
    );
    assert_eq!(
        s.word(),
        &Word::Rejected {
            reason: "node policy".into()
        }
    );
    step(
        &mut s,
        &h,
        Input::Evidence(Evidence::Verdict(NodeVerdict::Conflicted {
            competitors: vec![hash(4)],
        })),
    );
    let c = competitor(2, 10, 3);
    h.insert(&c, 10);
    step(&mut s, &h, Input::Evidence(Evidence::Competitor(c.clone())));
    assert_eq!(
        s.word(),
        &Word::Conflicted {
            competitors: vec![c.txid().into(), hash(4)]
        }
    );
    step(
        &mut s,
        &h,
        Input::Evidence(Evidence::Verdict(NodeVerdict::Conflicted {
            competitors: vec![hash(5)],
        })),
    );
    assert_eq!(
        s.word(),
        &Word::Conflicted {
            competitors: vec![hash(5), c.txid().into(), hash(4)]
        }
    );
    let own = proof(&hash(1), 11, 3);
    h.insert(&own, 11);
    step(&mut s, &h, Input::Evidence(Evidence::Proof(own)));
    mined(&s, 11);
    let saved = s.evidence().cloned();
    step(&mut s, &h, Input::Evidence(Evidence::Competitor(c)));
    mined(&s, 11);
    assert_eq!(s.reask(), Some(&Reask::Recheck));
    step(
        &mut s,
        &h,
        Input::Evidence(Evidence::Verdict(NodeVerdict::Rejected {
            reason: "mempool".into(),
        })),
    );
    mined(&s, 11);
    assert_eq!(s.evidence(), saved.as_ref());
    let failed = competitor(3, 99, 4);
    assert!(s
        .step(&params(), &h, Input::Evidence(Evidence::Competitor(failed)))
        .is_err());
    mined(&s, 11);
    let mut unmined = State::new(hash(1));
    let rival = competitor(2, 10, 3);
    let rival_txid = rival.txid().to_owned();
    step(
        &mut unmined,
        &h,
        Input::Evidence(Evidence::Competitor(rival)),
    );
    assert_eq!(
        unmined.word(),
        &Word::Conflicted {
            competitors: vec![rival_txid]
        }
    );
    assert_eq!(unmined.evidence(), None);
}

struct CountHeaders {
    inner: TestHeaders,
    lookups: Cell<usize>,
}

#[test]
fn cached_host_check_cannot_bypass_fail_closed_snapshot_lookup() {
    struct CachedCheck {
        current: TestHeaders,
        old: CheckedProof,
    }
    impl Headers for CachedCheck {
        fn header_at(&self, height: u32) -> Result<Option<Header>, HeaderError> {
            self.current.header_at(height)
        }
        fn tip_height(&self) -> Result<u32, HeaderError> {
            self.current.tip_height()
        }
        fn check(&self, _proof: Proof) -> Result<CheckedProof, CheckError> {
            Ok(self.old.clone())
        }
    }
    let txid = hash(1);
    let p = proof(&txid, 10, 2);
    let mut current = TestHeaders::default();
    current.insert(&p, 10);
    let old = current.check(p.clone()).unwrap();
    current.fault = true;
    let headers = CachedCheck { current, old };
    let mut s = State::new(&txid);
    let result = s.step(&params(), &headers, Input::Evidence(Evidence::Proof(p)));
    assert!(matches!(result, Err(CheckError::Headers(_))), "{result:?}");
    assert_eq!(s.word(), &Word::Unknown);
    assert_eq!(s.evidence(), None);
    assert_eq!(s.reask(), Some(&Reask::ProofFailed { height: 10 }));

    let mut competitor = State::new(hash(2));
    let result = competitor.step(
        &params(),
        &headers,
        Input::Evidence(Evidence::Competitor(common::competitor(1, 10, 2))),
    );
    assert!(matches!(result, Err(CheckError::Headers(_))), "{result:?}");
    assert_eq!(competitor.word(), &Word::Unknown);
    assert_eq!(competitor.evidence(), None);
    assert_eq!(competitor.reask(), Some(&Reask::ProofFailed { height: 10 }));
}
impl Headers for CountHeaders {
    fn header_at(&self, height: u32) -> Result<Option<Header>, HeaderError> {
        self.lookups.set(self.lookups.get() + 1);
        self.inner.header_at(height)
    }
    fn tip_height(&self) -> Result<u32, HeaderError> {
        self.inner.tip_height()
    }
}

#[test]
fn collection_routes_only_affected_heights_headers_and_suspects() {
    let mut h = TestHeaders::default();
    let mut tracker = Tracker::new(params());
    for n in 1..=4 {
        let p = proof(&hash(n), n as u32, 10);
        h.insert(&p, n);
        tracker
            .apply(&hash(n), &h, Input::Evidence(Evidence::Proof(p)))
            .unwrap();
    }
    tracker.track(hash(5));
    let mut h = CountHeaders {
        inner: h,
        lookups: Cell::new(0),
    };
    assert!(tracker.on_chain(&h, tip(5, 5)).is_empty());
    assert_eq!(h.lookups.get(), 0);
    let fork_updates = tracker.on_chain(&h, fork(3));
    assert_eq!(fork_updates.len(), 2);
    assert_eq!(h.lookups.get(), 0);
    let tip_updates = tracker.on_chain(&h, tip(5, 5));
    assert_eq!(tip_updates.len(), 2);
    assert_eq!(h.lookups.get(), 2);
    // The ruling (5) of 2026-10-20 19:4xZ (bsv-stack-lean docs/RULINGS-2026-10-12.md):
    // a `mined` word is `stale` when, and only when, its stored proof's root is
    // not the active header's root at its height. The event selects the words;
    // the recheck reads one header for each selected word and fetches nothing.
    h.inner.move_root(2, 22);
    let invalid = tracker.on_chain(
        &h,
        ChainEvent::Invalidated {
            block_hash: hash(2),
        },
    );
    assert_eq!(invalid.len(), 1);
    assert_eq!(invalid[0].txid, hash(2));
    assert_eq!(h.lookups.get(), 3);
    h.inner.move_root(3, 23);
    h.inner.move_root(4, 24);
    let reorg_updates = tracker.on_chain(&h, reorg(3));
    assert_eq!(reorg_updates.len(), 2);
    assert_eq!(h.lookups.get(), 5);
    assert!(tracker.on_chain(&h, reorg(3)).is_empty());
    assert_eq!(tracker.get(&hash(1)).unwrap().word().height(), Some(1));
    assert_eq!(tracker.get(&hash(5)).unwrap().word(), &Word::Unknown);
    assert_eq!(tracker.len(), 5);
    assert!(!tracker.is_empty());
    let p = proof(&hash(3), 1, 20);
    let mut inner = h.inner.clone();
    inner.insert(&p, 20);
    tracker
        .apply(&hash(3), &inner, Input::Evidence(Evidence::Proof(p)))
        .unwrap();
    assert!(tracker.on_chain(&inner, reorg(3)).is_empty());
    assert_eq!(
        tracker
            .on_chain(
                &inner,
                ChainEvent::Invalidated {
                    block_hash: hash(20)
                }
            )
            .len(),
        1
    );
}

#[test]
fn envelopes_round_trip_and_reject_every_unknown_shape() {
    let events = [
        tip(1, 1),
        fork(1),
        reorg(1),
        ChainEvent::Invalidated {
            block_hash: hash(1),
        },
        ChainEvent::Frozen {
            outpoint: Outpoint {
                txid: hash(1),
                vout: 0,
            },
        },
        ChainEvent::TipAge {
            seconds: 600,
            tip: event_header(1, 1),
        },
    ];
    for event in events {
        let wire = serde_json::to_vec(&ChainEnvelope::new(event.clone())).unwrap();
        assert_eq!(decode_envelope(&wire), Ok(event.clone()));
        let envelope: ChainEnvelope = serde_json::from_slice(&wire).unwrap();
        assert_eq!(envelope.version(), 1);
        assert_eq!(envelope.into_event(), event);
    }
    for body in [
        br#"{}"#.as_slice(),
        br#"{"v":1,"kind":"tip","height":1,"hash":"x","extra":1}"#,
        br#"{"v":"1","kind":"tip","height":1,"hash":"x"}"#,
        br#"{"v":1,"kind":"tip","height":-1,"hash":"x"}"#,
    ] {
        assert!(matches!(
            decode_envelope(body),
            Err(DecodeError::UnknownShape { .. })
        ));
        assert!(serde_json::from_slice::<ChainEnvelope>(body).is_err());
    }
    assert_eq!(
        decode_envelope(br#"{"kind":"unknown","v":3}"#),
        Err(DecodeError::UnknownVersion(3))
    );
    assert!(serde_json::from_slice::<ChainEnvelope>(
        br#"{"v":2,"kind":"tip","height":1,"hash":"x"}"#
    )
    .is_err());
}

#[test]
fn a_couriers_mempool_presence_announces_a_built_word_and_writes_no_chain_word() {
    let txid = hash(1);
    let mut h = TestHeaders::default();
    let present = |source: &str, at| {
        hint(
            HintStatus::MempoolPresent {
                source: source.into(),
            },
            at,
        )
    };

    // Built: the ruling (2) of 2026-10-20 19:4xZ (bsv-stack-lean
    // docs/RULINGS-2026-10-12.md): a courier's mempool presence on a `built`
    // transaction reads `announced`; a node we did not broadcast through
    // holds the bytes, so someone announced it. The word agrees: no re-ask.
    let mut s = State::new(&txid);
    step(&mut s, &h, Input::Host(HostAction::Build));
    step(&mut s, &h, present("woc", 5));
    assert_eq!(s.word(), &Word::Announced);
    assert_eq!(s.reask(), None);
    assert_eq!(s.last_hint_at(), Some(5));
    assert_eq!(
        s.hints()[0].status,
        HintStatus::MempoolPresent {
            source: "woc".into()
        }
    );

    // The same hint gives the same word whether or not this host announced
    // the transaction (the ruling (2)'s stronger statement): `announced`
    // either way, and a second presence over the presence's own `announced`
    // leaves it there.
    let announced_by_us = {
        let mut s = State::new(&txid);
        step(&mut s, &h, Input::Host(HostAction::Build));
        step(&mut s, &h, hint(HintStatus::Accepted, 0));
        step(&mut s, &h, present("woc", 5));
        s
    };
    assert_eq!(announced_by_us.word(), s.word());
    assert_eq!(announced_by_us.reask(), s.reask());
    step(&mut s, &h, present("woc", 6));
    assert_eq!(s.word(), &Word::Announced);
    assert_eq!(s.reask(), None);

    // Announced: it agrees, moves nothing and restarts nothing.
    let mut s = State::new(&txid);
    step(&mut s, &h, Input::Host(HostAction::Build));
    step(&mut s, &h, hint(HintStatus::Accepted, 0));
    step(&mut s, &h, present("woc", 30));
    assert_eq!(s.word(), &Word::Announced);
    assert_eq!(s.reask(), None);
    assert_eq!(s.last_hint_at(), Some(0));
    step(&mut s, &h, Input::Host(HostAction::Tick(59)));
    assert_eq!(s.reask(), None);
    step(&mut s, &h, Input::Host(HostAction::Tick(60)));
    assert_eq!(s.reask(), Some(&Reask::Age));
    assert_eq!(s.word(), &Word::Announced);

    // Mined: the chain word and its evidence stay; the hint is re-asked.
    let mut s = State::new(&txid);
    let p = proof(&txid, 10, 2);
    h.insert(&p, 10);
    step(&mut s, &h, Input::Evidence(Evidence::Proof(p)));
    let before = s.clone();
    step(&mut s, &h, present("woc", 40));
    mined(&s, 10);
    assert_eq!(s.evidence(), before.evidence());
    assert_eq!(s.suspect(), before.suspect());
    assert!(matches!(s.reask(), Some(Reask::Hint(_))));

    // No ARC word reduces to it: a broadcaster's seen stays seen.
    let seen = Verdict::from_arc_body(&txid, br#"{"txStatus":"SEEN_ON_NETWORK"}"#)
        .unwrap()
        .into_hint("arc", 0);
    assert_eq!(seen.status, HintStatus::Seen);
}

// The word `handed` (for #56): one example per arm of the proof page's
// section 3 (bsv-stack-lean `docs/p0/tracker-handed-proof-2026-11-27.md`),
// over `lean/Tracker.lean`'s `onHandOver`, `onDischarge`, `onEndHold`,
// `onTick`, `onHint`, `onProof` and `onVerdict`.

fn host(action: HostAction) -> Input {
    Input::Host(action)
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

#[test]
fn handed_arm_hand_over_writes_handed_from_unknown_and_built() {
    let h = TestHeaders::default();
    let mut s = State::new(hash(1));
    step(&mut s, &h, hand("a", 5));
    assert_eq!(s.word(), &Word::Handed);
    assert_eq!(s.handed_to(), &[HandedTo::new("a", 5)]);
    let mut b = State::new(hash(1));
    step(&mut b, &h, host(HostAction::Build));
    step(&mut b, &h, hand("a", 5));
    assert_eq!(b.word(), &Word::Handed);
    assert_eq!(b.handed_to(), &[HandedTo::new("a", 5)]);
    assert_eq!(Word::Handed.chain(), None);
}

#[test]
fn handed_arm_hand_over_renews_in_place() {
    let h = TestHeaders::default();
    let mut s = State::new(hash(1));
    step(&mut s, &h, hand("a", 5));
    step(&mut s, &h, hand("b", 6));
    step(&mut s, &h, hand("a", 9));
    assert_eq!(
        s.handed_to(),
        &[HandedTo::new("a", 9), HandedTo::new("b", 6)]
    );
}

#[test]
fn handed_arm_hand_over_leaves_abandoned_whole_and_writes_no_other_word() {
    let h = TestHeaders::default();
    let mut s = State::new(hash(1));
    step(&mut s, &h, host(HostAction::Abandon));
    let before = s.clone();
    step(&mut s, &h, hand("a", 5));
    assert_eq!(s, before);
    let mut a = State::new(hash(1));
    step(&mut a, &h, hand("a", 5));
    step(&mut a, &h, host(HostAction::Tick(65)));
    assert_eq!(a.reask(), Some(&Reask::Reannounce));
    step(&mut a, &h, hint(HintStatus::Accepted, 70));
    assert_eq!(a.word(), &Word::Announced);
    assert!(a.handed_to().is_empty());
    assert_eq!(a.reask(), Some(&Reask::Reannounce));
    step(&mut a, &h, hand("b", 71));
    assert_eq!(a.word(), &Word::Announced);
    assert!(a.handed_to().is_empty());
    assert_eq!(a.reask(), None);
}

#[test]
fn handed_arm_hints_raise_and_never_lower() {
    let h = TestHeaders::default();
    for (status, word) in [
        (HintStatus::Accepted, Word::Announced),
        (
            HintStatus::MempoolPresent {
                source: "courier".into(),
            },
            Word::Announced,
        ),
        (HintStatus::Seen, Word::Seen),
        (HintStatus::Rejected { reason: "r".into() }, Word::Handed),
        (HintStatus::StaleBlock, Word::Handed),
        (HintStatus::Unknown, Word::Handed),
    ] {
        let mut s = State::new(hash(1));
        step(&mut s, &h, hand("a", 5));
        step(&mut s, &h, hint(status.clone(), 6));
        assert_eq!(s.word(), &word, "{status:?}");
        assert_eq!(s.handed_to().is_empty(), word != Word::Handed, "{status:?}");
    }
}

#[test]
fn handed_arm_discharge_keeps_while_held_then_returns_built() {
    let h = TestHeaders::default();
    let mut s = State::new(hash(1));
    step(&mut s, &h, hand("a", 5));
    step(&mut s, &h, hand("b", 6));
    step(&mut s, &h, discharge("a"));
    assert_eq!(s.word(), &Word::Handed);
    assert_eq!(s.handed_to(), &[HandedTo::new("b", 6)]);
    step(&mut s, &h, discharge("b"));
    assert_eq!(s.word(), &Word::Built);
    assert!(s.handed_to().is_empty());
    let mut other = State::new(hash(1));
    step(&mut other, &h, host(HostAction::Build));
    let before = other.clone();
    step(&mut other, &h, discharge("a"));
    assert_eq!(other, before);
}

#[test]
fn handed_arm_abandon_refused_end_hold_ends() {
    let h = TestHeaders::default();
    let mut s = State::new(hash(1));
    step(&mut s, &h, hand("a", 5));
    step(&mut s, &h, host(HostAction::Abandon));
    assert_eq!(s.word(), &Word::Handed);
    step(&mut s, &h, host(HostAction::Tick(65)));
    step(&mut s, &h, host(HostAction::EndHold));
    assert_eq!(s.word(), &Word::Abandoned);
    assert!(s.handed_to().is_empty());
    assert_eq!(s.reask(), None);
    let mut taken = State::new(hash(1));
    step(&mut taken, &h, hand("a", 5));
    step(&mut taken, &h, hint(HintStatus::Accepted, 6));
    let before = taken.clone();
    step(&mut taken, &h, host(HostAction::EndHold));
    assert_eq!(taken, before);
}

#[test]
fn handed_arm_tick_reannounces_on_the_oldest_and_never_on_built() {
    let h = TestHeaders::default();
    let mut s = State::new(hash(1));
    step(&mut s, &h, hand("a", 10));
    step(&mut s, &h, hand("b", 30));
    step(&mut s, &h, host(HostAction::Tick(69)));
    assert_eq!(s.reask(), None);
    step(&mut s, &h, host(HostAction::Tick(70)));
    assert_eq!(s.reask(), Some(&Reask::Reannounce));
    assert_eq!(Reask::Reannounce.label(), "reannounce");
    let mut built = State::new(hash(1));
    step(&mut built, &h, host(HostAction::Build));
    step(&mut built, &h, host(HostAction::Tick(u64::MAX)));
    assert_eq!(built.reask(), None);
    let mut late = State::new(hash(1));
    step(&mut late, &h, hand("a", u64::MAX - 1));
    step(&mut late, &h, host(HostAction::Tick(u64::MAX)));
    assert_eq!(late.reask(), None);
}

#[test]
fn handed_arm_evidence_leaves_and_the_list_follows() {
    let txid = hash(1);
    let mut h = TestHeaders::default();
    let p = proof(&txid, 10, 2);
    h.insert(&p, 10);
    let mut s = State::new(&txid);
    step(&mut s, &h, hand("a", 5));
    step(&mut s, &h, Input::Evidence(Evidence::Proof(p)));
    assert!(matches!(s.word(), Word::Mined(_)));
    assert!(s.handed_to().is_empty());

    let mut r = State::new(&txid);
    step(&mut r, &h, hand("a", 5));
    step(
        &mut r,
        &h,
        Input::Evidence(Evidence::Verdict(NodeVerdict::Rejected {
            reason: "no".into(),
        })),
    );
    assert_eq!(
        r.word(),
        &Word::Rejected {
            reason: "no".into()
        }
    );
    assert!(r.handed_to().is_empty());

    let mut c = State::new(&txid);
    step(&mut c, &h, hand("a", 5));
    step(
        &mut c,
        &h,
        Input::Evidence(Evidence::Verdict(NodeVerdict::Conflicted {
            competitors: vec![hash(9)],
        })),
    );
    assert!(matches!(c.word(), Word::Conflicted { .. }));
    assert_eq!(c.handed_to(), &[HandedTo::new("a", 5)]);

    let rival = competitor(8, 11, 3);
    h.insert(&rival, 11);
    let mut k = State::new(&txid);
    step(&mut k, &h, hand("a", 5));
    step(&mut k, &h, Input::Evidence(Evidence::Competitor(rival)));
    assert!(matches!(k.word(), Word::Conflicted { .. }));
    assert_eq!(k.handed_to(), &[HandedTo::new("a", 5)]);
}

#[test]
fn handed_to_is_stored_by_its_serde_form() {
    let held = HandedTo::new("arcade", 1_700_000_000);
    let text = serde_json::to_string(&held).unwrap();
    assert_eq!(text, r#"{"instance":"arcade","at":1700000000}"#);
    assert_eq!(serde_json::from_str::<HandedTo>(&text).unwrap(), held);
}

/// A `conflicted` word under the latch: every chain event and an executed
/// recheck leave the state whole, even when the competitor's block has been
/// replaced (`Tracker.step_conflicted_latched`).
#[test]
fn a_conflicted_word_is_latched_under_every_chain_event_and_a_recheck() {
    let mut h = TestHeaders::default();
    let rival = competitor(2, 10, 3);
    h.insert(&rival, 10);
    let mut s = State::new(hash(1));
    step(&mut s, &h, Input::Host(HostAction::Build));
    step(&mut s, &h, hint(HintStatus::Accepted, 1));
    step(
        &mut s,
        &h,
        Input::Evidence(Evidence::Competitor(rival.clone())),
    );
    let before = s.clone();
    let block = h.headers[&10].hash.clone();
    let mut moved = h.clone();
    moved.move_root(10, 300);
    for headers in [&h, &moved] {
        for input in [
            Input::Evidence(Evidence::Chain(tip(11, 11))),
            Input::Evidence(Evidence::Chain(fork(10))),
            Input::Evidence(Evidence::Chain(reorg(9))),
            Input::Evidence(Evidence::Chain(split(10))),
            Input::Evidence(Evidence::Chain(split_resolved(10))),
            Input::Evidence(Evidence::Chain(ChainEvent::Invalidated {
                block_hash: block.clone(),
            })),
            Input::Evidence(Evidence::Recheck),
        ] {
            assert_eq!(s.step(&params(), headers, input), Ok(()));
            assert_eq!(s, before);
        }
    }
}

/// A proof offered as a competitor's whose txid is the tracked one: a
/// competitor is another transaction (`Tracker.competitor_is_another`), so
/// the door refuses it with `TxidMismatch` and `ProofFailed`, the word and
/// the record untouched, for every host and in either mode.
///
/// It replaces the latch's old answer, which wrote `conflicted` on the
/// tracked transaction from its own proof:
///
/// ```text
/// step(&mut s, &h, Input::Evidence(Evidence::Competitor(own)));
/// assert_eq!(s.word(), &Word::Conflicted { competitors: vec![s.txid().to_owned()] });
/// ```
#[test]
fn a_competitor_proof_for_the_tracked_txid() {
    let bytes = tx_bytes(1, 191);
    let own = proof_of(&bytes, 10, 3);
    let mut h = TestHeaders::default();
    h.insert(&own, 10);
    for recheck in [false, true] {
        let params = params().with_doors(recheck);
        let mut s = State::measured(&bytes);
        step(&mut s, &h, Input::Host(HostAction::Build));
        let before = s.clone();
        assert_eq!(
            s.step(
                &params,
                &h,
                Input::Evidence(Evidence::Competitor(own.clone()))
            ),
            Err(CheckError::TxidMismatch)
        );
        assert_eq!(s.word(), &Word::Built);
        assert!(s.rivals().is_empty());
        assert_eq!(s.prior(), None);
        assert_eq!(s.reask(), Some(&Reask::ProofFailed { height: 10 }));
        assert_eq!(s.evidence(), before.evidence());
        // The proof door is the one that takes it.
        assert_eq!(
            s.step(&params, &h, Input::Evidence(Evidence::Proof(own.clone()))),
            Ok(())
        );
        mined(&s, 10);
    }
}

/// The record of a conflict (`Tracker.onCompetitor`, `Tracker.onVerdict`):
/// a checked competitor goes on it at the front with its proof and its own
/// length, a node's named competitor with neither; the prior word is the
/// word of the moment the conflict began and is kept while it lasts; a
/// `mined` word only re-asks; a `rejected` verdict leaves record and prior.
#[test]
fn the_record_and_the_prior_word() {
    let mut h = TestHeaders::default();
    let x = competitor(2, 10, 3);
    let z = competitor(3, 11, 3);
    h.insert(&x, 10);
    h.insert(&z, 11);
    let mut s = State::new(hash(1));
    step(&mut s, &h, Input::Host(HostAction::Build));
    step(&mut s, &h, hint(HintStatus::Seen, 1));
    step(&mut s, &h, Input::Evidence(Evidence::Competitor(x.clone())));
    assert_eq!(s.prior(), Some(&Word::Seen));
    assert_eq!(s.rivals().len(), 1);
    assert_eq!(s.rivals()[0].txid(), x.txid());
    assert_eq!(s.rivals()[0].tx_len(), Some(191));
    assert_eq!(s.rivals()[0].checked().unwrap().height(), 10);
    assert!(s.rivals()[0].standing() && !s.rivals()[0].gone());
    step(
        &mut s,
        &h,
        Input::Evidence(Evidence::Verdict(NodeVerdict::Conflicted {
            competitors: vec![hash(4)],
        })),
    );
    step(&mut s, &h, Input::Evidence(Evidence::Competitor(z.clone())));
    assert_eq!(
        s.word(),
        &Word::Conflicted {
            competitors: vec![z.txid().into(), hash(4), x.txid().into()]
        }
    );
    let named: Vec<(&str, Option<u64>, bool)> = s
        .rivals()
        .iter()
        .map(|r| (r.txid(), r.tx_len(), r.checked().is_some()))
        .collect();
    assert_eq!(
        named,
        [
            (z.txid(), Some(191), true),
            (hash(4).as_str(), None, false),
            (x.txid(), Some(191), true),
        ]
    );
    // The prior word is the one the conflict began from.
    assert_eq!(s.prior(), Some(&Word::Seen));
    let record = s.rivals().to_vec();
    step(
        &mut s,
        &h,
        Input::Evidence(Evidence::Verdict(NodeVerdict::Rejected {
            reason: "no".into(),
        })),
    );
    assert_eq!(s.rivals(), record.as_slice());
    assert_eq!(s.prior(), Some(&Word::Seen));
    // A conflict that begins again starts its own record from the word of
    // its moment.
    step(&mut s, &h, Input::Evidence(Evidence::Competitor(x.clone())));
    assert_eq!(
        s.prior(),
        Some(&Word::Rejected {
            reason: "no".into()
        })
    );
    assert_eq!(s.rivals().len(), 1);
    // A mined word re-asks and keeps its record as it was.
    let own = proof(&hash(1), 12, 3);
    h.insert(&own, 12);
    step(&mut s, &h, Input::Evidence(Evidence::Proof(own)));
    let kept = s.rivals().to_vec();
    step(&mut s, &h, Input::Evidence(Evidence::Competitor(z)));
    mined(&s, 12);
    assert_eq!(s.reask(), Some(&Reask::Recheck));
    assert_eq!(s.rivals(), kept.as_slice());
}

/// K4's scope (the crate's issue 57): a measure of 64 bytes is a fault road
/// for the tracked transaction's own proof alone. A competitor's proof on
/// the record is the competitor's and is judged by its own length: the
/// tracked transaction's measure never unsays it, and the competitor's door
/// never reads that measure.
#[test]
fn a_competitors_length_and_the_tracked_measure_are_kept_apart() {
    let ours = tx_bytes(1, 64);
    let x = competitor(2, 10, 3);
    let mut h = TestHeaders::default();
    h.insert(&x, 10);
    // Unmeasured, conflicted on X's proof, then measured at 64: no fault,
    // the word and the record kept.
    let mut s = State::new(txid_of(&ours));
    step(&mut s, &h, Input::Evidence(Evidence::Competitor(x.clone())));
    let before = s.clone();
    assert_eq!(s.measure(&ours), Ok(()));
    assert_eq!(s.tx_len(), Some(64));
    assert_eq!(s.word(), before.word());
    assert_eq!(s.rivals(), before.rivals());
    assert_eq!(s.rivals()[0].tx_len(), Some(191));
    // Measured at 64 from birth: the competitor's door takes X's proof.
    let mut m = State::measured(&ours);
    step(&mut m, &h, Input::Evidence(Evidence::Competitor(x.clone())));
    assert_eq!(
        m.word(),
        &Word::Conflicted {
            competitors: vec![x.txid().to_owned()]
        }
    );
    assert_eq!(m.rivals()[0].tx_len(), Some(191));
    assert_eq!(m.tx_len(), Some(64));
}

// ---------------------------------------------------------------------------
// The door: the recheck of `conflicted` (for #47), the Lean's `stepRecheck`
// ---------------------------------------------------------------------------

/// The machine with the door.
fn door() -> Params {
    params().with_doors(true)
}

/// Headers that carry X's root at 10 (`hX`), the same height with another
/// root (`hY`), and none at all (`h0`); X's proof.
fn door_headers() -> (TestHeaders, TestHeaders, TestHeaders, Proof) {
    let x = competitor(2, 10, 3);
    let mut hx = TestHeaders::default();
    hx.insert(&x, 10);
    let mut hy = hx.clone();
    hy.move_root(10, 300);
    hy.tip = 11;
    (hx, hy, TestHeaders::default(), x)
}

/// `taken`, then X's checked proof: `conflictedT`.
fn conflicted_t(hx: &TestHeaders, x: &Proof) -> State {
    let mut s = State::new(hash(1));
    step(&mut s, hx, Input::Host(HostAction::Build));
    step(&mut s, hx, hint(HintStatus::Accepted, 2));
    s.step(
        &door(),
        hx,
        Input::Evidence(Evidence::Competitor(x.clone())),
    )
    .unwrap();
    s
}

fn chain(e: ChainEvent) -> Input {
    Input::Evidence(Evidence::Chain(e))
}

#[test]
fn the_door_returns_a_conflict_whose_competitor_lost_its_root() {
    let (hx, hy, _, x) = door_headers();
    let t = conflicted_t(&hx, &x);
    assert_eq!(t.prior(), Some(&Word::Announced));
    // `returned`: the reorg at the competitor's height, the root gone.
    let mut returned = t.clone();
    assert_eq!(returned.step(&door(), &hy, chain(reorg(10))), Ok(()));
    assert_eq!(returned.word(), &Word::Announced);
    assert_eq!(
        returned.reask(),
        Some(&Reask::CompetitorGone {
            competitors: vec![x.txid().to_owned()]
        })
    );
    assert!(!returned.suspect());
    let marks: Vec<bool> = returned.rivals().iter().map(Competitor::gone).collect();
    assert_eq!(marks, [true]);
    assert_eq!(returned.prior(), Some(&Word::Announced));
    // The latch leaves the same state as it was on the same row.
    let mut latched = t.clone();
    assert_eq!(latched.step(&params(), &hy, chain(reorg(10))), Ok(()));
    assert_eq!(latched, t);
    // After the return the transaction's own proof writes `mined`.
    let own = proof(&hash(1), 11, 3);
    let mut ht = hy.clone();
    ht.insert(&own, 11);
    let mut mined_after = returned.clone();
    mined_after
        .step(&door(), &ht, Input::Evidence(Evidence::Proof(own.clone())))
        .unwrap();
    mined(&mined_after, 11);
    // So it does from `conflicted`, with no recheck at all.
    let mut direct = t.clone();
    direct
        .step(&door(), &ht, Input::Evidence(Evidence::Proof(own)))
        .unwrap();
    mined(&direct, 11);
    // A competitor proven again after the return starts a fresh record.
    let mut again = returned.clone();
    again
        .step(
            &door(),
            &hx,
            Input::Evidence(Evidence::Competitor(x.clone())),
        )
        .unwrap();
    assert_eq!(
        again.word(),
        &Word::Conflicted {
            competitors: vec![x.txid().to_owned()]
        }
    );
    assert_eq!(again.prior(), Some(&Word::Announced));
    let marks: Vec<bool> = again.rivals().iter().map(Competitor::gone).collect();
    assert_eq!(marks, [false]);
}

#[test]
fn the_door_is_bounded_and_keeps_a_root_that_stands() {
    let (hx, hy, _, x) = door_headers();
    let t = conflicted_t(&hx, &x);
    // A reorg above the competitor's height reads nothing.
    let mut above = t.clone();
    assert_eq!(above.step(&door(), &hy, chain(reorg(11))), Ok(()));
    assert_eq!(above, t);
    // A reorg whose new branch still carries the root: the word stands and
    // the marks clear.
    let mut stands = t.clone();
    assert_eq!(stands.step(&door(), &hx, chain(reorg(10))), Ok(()));
    assert_eq!(stands.word(), t.word());
    assert!(!stands.suspect());
    assert_eq!(stands.reask(), None);
    // A tip on an unmarked word reads nothing.
    let mut tipped = t.clone();
    assert_eq!(tipped.step(&door(), &hy, chain(tip(11, 11))), Ok(()));
    assert_eq!(tipped, t);
}

#[test]
fn the_door_fails_closed_without_a_header() {
    let (hx, hy, h0, x) = door_headers();
    let t = conflicted_t(&hx, &x);
    // `behind`: no header at the competitor's height.
    let mut behind = t.clone();
    assert_eq!(
        behind.step(&door(), &h0, chain(reorg(10))),
        Err(CheckError::Unavailable(10))
    );
    assert_eq!(behind.word(), t.word());
    assert!(behind.suspect());
    assert_eq!(behind.reask(), Some(&Reask::Recheck));
    // The next tip with the header back reads it, and the word leaves.
    assert_eq!(behind.step(&door(), &hy, chain(tip(11, 11))), Ok(()));
    assert_eq!(behind.word(), &Word::Announced);
    // A headers fault is not gone either.
    let mut fault = hy.clone();
    fault.fault = true;
    let mut faulted = t.clone();
    assert!(matches!(
        faulted.step(&door(), &fault, Input::Evidence(Evidence::Recheck)),
        Err(CheckError::Headers(_))
    ));
    assert_eq!(faulted.word(), t.word());
    assert_eq!(faulted.reask(), Some(&Reask::Recheck));
    // An executed recheck with the root gone returns the word.
    let mut rechecked = t.clone();
    assert_eq!(
        rechecked.step(&door(), &hy, Input::Evidence(Evidence::Recheck)),
        Ok(())
    );
    assert_eq!(rechecked.word(), &Word::Announced);
}

/// `leaveWord` over the words a conflict began from (ruling 28.8.3 (1b)):
/// `seen` returns as `announced`; `rejected`, `stale` with its own proof
/// kept, `abandoned`, `built`, and `handed` with its instances, as they were.
#[test]
fn the_door_returns_to_the_word_held_before() {
    let (hx, hy, _, x) = door_headers();
    let through = |mut s: State| {
        s.step(
            &door(),
            &hx,
            Input::Evidence(Evidence::Competitor(x.clone())),
        )
        .unwrap();
        s.step(&door(), &hy, chain(reorg(10))).unwrap();
        s
    };
    let mut seen = State::new(hash(1));
    step(&mut seen, &hx, Input::Host(HostAction::Build));
    step(&mut seen, &hx, hint(HintStatus::Seen, 2));
    assert_eq!(through(seen).word(), &Word::Announced);

    let mut rejected = State::new(hash(1));
    step(
        &mut rejected,
        &hx,
        Input::Evidence(Evidence::Verdict(NodeVerdict::Rejected {
            reason: "bad".into(),
        })),
    );
    assert_eq!(
        through(rejected).word(),
        &Word::Rejected {
            reason: "bad".into()
        }
    );

    let mut handed = State::new(hash(1));
    step(
        &mut handed,
        &hx,
        Input::Host(HostAction::HandOver {
            instance: "arc".into(),
            at: 1,
        }),
    );
    let back = through(handed);
    assert_eq!(back.word(), &Word::Handed);
    assert_eq!(back.handed_to(), &[HandedTo::new("arc", 1)]);

    let mut built = State::new(hash(1));
    step(&mut built, &hx, Input::Host(HostAction::Build));
    assert_eq!(through(built.clone()).word(), &Word::Built);
    step(&mut built, &hx, Input::Host(HostAction::Abandon));
    assert_eq!(through(built).word(), &Word::Abandoned);

    // `stale`: our own old proof at 8, its root moved; the record kept.
    let own = proof(&hash(1), 8, 3);
    let mut ha = TestHeaders::default();
    ha.insert(&own, 8);
    let mut stale = State::new(hash(1));
    step(&mut stale, &ha, Input::Evidence(Evidence::Proof(own)));
    ha.move_root(8, 400);
    step(&mut stale, &ha, chain(reorg(8)));
    assert_eq!(stale.word(), &Word::Stale);
    let evidence = stale.evidence().cloned();
    let back = through(stale);
    assert_eq!(back.word(), &Word::Stale);
    assert_eq!(back.evidence(), evidence.as_ref());
}

#[test]
fn the_door_keeps_a_standing_competitor_and_never_returns_a_named_one() {
    let (hx, _, _, x) = door_headers();
    // Two competitors, X at 10 and Z at 9; the block at 10 alone removed.
    let z = competitor(3, 9, 3);
    let mut hxz = hx.clone();
    hxz.insert(&z, 9);
    let mut hyz = hxz.clone();
    hyz.move_root(10, 300);
    let mut s = conflicted_t(&hxz, &x);
    s.step(
        &door(),
        &hxz,
        Input::Evidence(Evidence::Competitor(z.clone())),
    )
    .unwrap();
    assert_eq!(s.step(&door(), &hyz, chain(reorg(9))), Ok(()));
    assert_eq!(
        s.word(),
        &Word::Conflicted {
            competitors: vec![z.txid().to_owned()]
        }
    );
    let marks: Vec<bool> = s.rivals().iter().map(Competitor::gone).collect();
    assert_eq!(marks, [false, true]);

    // A competitor a node named never leaves by the recheck.
    let mut named = State::new(hash(1));
    step(&mut named, &hx, Input::Host(HostAction::Build));
    step(
        &mut named,
        &hx,
        Input::Evidence(Evidence::Verdict(NodeVerdict::Conflicted {
            competitors: vec![hash(5)],
        })),
    );
    let mut hy = hx.clone();
    hy.move_root(10, 300);
    for input in [
        chain(reorg(0)),
        Input::Evidence(Evidence::Recheck),
        chain(tip(11, 11)),
    ] {
        named.step(&door(), &hy, input).unwrap();
    }
    assert_eq!(
        named.word(),
        &Word::Conflicted {
            competitors: vec![hash(5)]
        }
    );
    // An empty record (a version 1 row) never leaves either.
    let v1 = {
        // The conflicted word of X with no record: the version, the txid
        // (34 bytes), word tag 7 and its one id (34 bytes), then version 1's
        // five empty fields.
        let mut c = State::new(hash(1));
        c.step(
            &door(),
            &hx,
            Input::Evidence(Evidence::Competitor(x.clone())),
        )
        .unwrap();
        let mut b = c.to_compact();
        assert_eq!((b[34], b[35]), (7, 1));
        b.truncate(34 + 2 + 33 + 5);
        b[0] = 1;
        State::from_compact(&b).unwrap()
    };
    assert!(v1.rivals().is_empty());
    let mut empty = v1.clone();
    empty
        .step(&door(), &hy, Input::Evidence(Evidence::Recheck))
        .unwrap();
    assert_eq!(empty, v1);
}

#[test]
fn the_door_reads_a_fork_then_a_tip_an_invalidation_and_splits() {
    let (hx, hy, _, x) = door_headers();
    let t = conflicted_t(&hx, &x);
    // `forkThenTip`: a fork at or below the competitor marks; the next tip
    // reads the header, and here the word leaves.
    let mut forked = t.clone();
    forked.step(&door(), &hx, chain(fork(10))).unwrap();
    assert!(forked.suspect());
    assert_eq!(forked.reask(), Some(&Reask::Fork { height: 10 }));
    forked.step(&door(), &hy, chain(tip(11, 11))).unwrap();
    assert_eq!(forked.word(), &Word::Announced);
    // An invalidation of the competitor's header reads too.
    let block = hx.headers[&10].hash.clone();
    let mut invalidated = t.clone();
    invalidated
        .step(
            &door(),
            &hy,
            chain(ChainEvent::Invalidated { block_hash: block }),
        )
        .unwrap();
    assert_eq!(invalidated.word(), &Word::Announced);
    // The crate's split is a fork, its resolution a tip of a marked word.
    let mut split_word = t.clone();
    split_word.step(&door(), &hx, chain(split(10))).unwrap();
    assert!(split_word.suspect());
    assert_eq!(split_word.reask(), Some(&Reask::Fork { height: 10 }));
    split_word
        .step(&door(), &hy, chain(split_resolved(10)))
        .unwrap();
    assert_eq!(split_word.word(), &Word::Announced);
    // No word on a broadcaster's word, and the host acts of `handed` move
    // no conflicted word.
    let mut hinted = t.clone();
    for input in [
        hint(HintStatus::Mined { height: 11 }, 9),
        hint(HintStatus::Accepted, 9),
        hint(HintStatus::Seen, 9),
        Input::Host(HostAction::EndHold),
        Input::Host(HostAction::Discharge {
            instance: "arc".into(),
        }),
    ] {
        hinted.step(&door(), &hy, input).unwrap();
        assert_eq!(hinted.word(), t.word());
    }
}
