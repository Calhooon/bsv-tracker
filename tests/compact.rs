//! The compact State form (bsv-stack-lean #92): the round trip over 256
//! reproducible random states, the refusals, and the restore rule that a
//! restored mined word is suspect until its proof is rechecked.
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
use bsv_tracker::*;
use common::*;
use proptest::prelude::*;
use proptest::test_runner::{Config, RngAlgorithm, TestRng, TestRunner};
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

/// Every hint shape, text that is and is not an id, and ARC metadata.
fn status(code: u8, height: u32, n: u64) -> Hint {
    let status = match code % 11 {
        0 => HintStatus::Accepted,
        1 => HintStatus::Seen,
        2 => HintStatus::Mined { height },
        3 => HintStatus::StaleBlock,
        4 => HintStatus::Rejected {
            reason: format!("reason \u{e9} {n}"),
        },
        5 => HintStatus::DoubleSpend {
            competitors: vec![hash(n), hash(n).to_ascii_uppercase(), "short".into()],
        },
        6 => HintStatus::OrphanMempool,
        7 => HintStatus::Unknown,
        8 => HintStatus::MempoolPresent {
            source: format!("courier-{n}"),
        },
        9 => {
            let body =
                format!(r#"{{"txStatus":"MINED","blockHeight":{height},"extraInfo":"x{n}"}}"#);
            return Verdict::from_arc_body(&hash(1), body.as_bytes())
                .unwrap()
                .into_hint("arc", n);
        }
        _ => {
            let body = format!(
                r#"{{"txStatus":"SEEN_ON_NETWORK","competingTxs":["{}"]}}"#,
                hash(n)
            );
            return Verdict::from_arc_body(&hash(1), body.as_bytes())
                .unwrap()
                .into_hint("arc", n);
        }
    };
    Hint::new(format!("source-{code}"), status, n)
}

fn input(h: &mut TestHeaders, subject: &Subject, code: u8, height: u32, n: u64) -> Input {
    h.fault = false;
    let own = subject.own(height, n, (n >> 3) as u8);
    let other = competitor(2 + n % 2, height, n);
    match code % 17 {
        0 | 1 => {
            h.insert(&own, u64::from(height));
            Input::Evidence(Evidence::Proof(own))
        }
        2 => Input::Evidence(Evidence::Proof(own)),
        3 => {
            h.insert(&other, u64::from(height));
            Input::Evidence(Evidence::Competitor(other))
        }
        4 => Input::Evidence(Evidence::Chain(reorg(height))),
        5 => Input::Evidence(Evidence::Chain(fork(height))),
        6 => Input::Evidence(Evidence::Chain(split(height))),
        7 => Input::Evidence(Evidence::Verdict(NodeVerdict::Rejected {
            reason: format!("node-{n}"),
        })),
        8 => Input::Evidence(Evidence::Verdict(NodeVerdict::Conflicted {
            competitors: vec![hash(n), format!("Not-An-Id-{n}")],
        })),
        9 => Input::Host(HostAction::Build),
        10 => Input::Host(HostAction::SpendAttempt),
        11 => Input::Host(HostAction::Tick(n + 1_000)),
        12 => Input::Host(HostAction::Abandon),
        // The three acts of the hand-over (for #56), at the trace's time.
        k @ 14..=16 => Input::Host(hand_act(k - 14 + 3 * (code / 17), n % 1_000)),
        _ => Input::Hint(status(n as u8, height, n)),
    }
}

/// A state reached by a random trace, so every field is one the machine
/// writes: the birth (`Subject`: a txid alone, or bytes of 63, 64, 65 or 191,
/// born measured or from the txid), the subject's own proofs by either
/// constructor at a length that agrees or not, and the measure act at random
/// places (GHSA-jjhc-7hvh-c3hm, BRC-237); and, for #47, the door at random
/// places: the block of the newest standing competitor replaced and the
/// reorg at its height fed under `Params::doors`, so the record
/// holds marks and the word returns; each step of the trace under the latch
/// or the door (a bit of the hint byte picks), and a competitor's proof one
/// of two competitors', built from its bytes.
fn states() -> impl Strategy<Value = (u8, Vec<(u8, u32, u64, u8)>)> {
    (
        any::<u8>(),
        prop::collection::vec(
            (any::<u8>(), 1u32..300_000, 0u64..1 << 40, any::<u8>()),
            0..40,
        ),
    )
}

fn build(kind: u8, trace: Vec<(u8, u32, u64, u8)>) -> State {
    let subject = Subject::of(kind);
    let mut s = subject.state();
    let mut h = TestHeaders::default();
    for (code, height, n, hint) in trace {
        let i = input(&mut h, &subject, code, height, n);
        let machine = params().with_doors(hint & 0x40 != 0);
        let _ = s.step(&machine, &h, i);
        if hint % 3 == 0 {
            let _ = s.step(&params(), &h, Input::Hint(status(hint, height, n)));
        }
        if hint % 7 == 1 {
            let _ = subject.measure(&mut s);
        }
        if hint % 11 == 4 {
            let newest = s
                .rivals()
                .iter()
                .find(|r| r.standing())
                .and_then(Competitor::checked)
                .map(CheckedProof::height);
            if let Some(at) = newest {
                h.move_root(at, n);
                let door = params().with_doors(true);
                let _ = s.step(&door, &h, Input::Evidence(Evidence::Chain(reorg(at))));
            }
        }
    }
    s
}

#[test]
fn compact_round_trip_over_256_random_states() {
    let mined = Cell::new(0);
    let (measured_mined, at_64, unmeasured) = (Cell::new(0), Cell::new(0), Cell::new(0));
    let (handed, conflicted_held) = (Cell::new(0), Cell::new(0));
    let (recorded, marked, returned) = (Cell::new(0), Cell::new(0), Cell::new(0));
    runner()
        .run(&states(), |(kind, trace)| {
            let s = build(kind, trace);
            let bytes = s.to_compact();
            prop_assert_eq!(bytes[0], COMPACT_VERSION);
            let restored = State::from_compact(&bytes).unwrap();
            match s.tx_len() {
                None => unmeasured.set(unmeasured.get() + 1),
                Some(AMBIGUOUS_TX_LEN) => {
                    at_64.set(at_64.get() + 1);
                    prop_assert!(s.evidence().is_none());
                }
                Some(_) if matches!(s.word(), Word::Mined(_)) => {
                    measured_mined.set(measured_mined.get() + 1)
                }
                Some(_) => {}
            }
            // The list of instances (for #56): beside `handed`, and kept
            // beside `conflicted` for its return.
            match s.word() {
                Word::Handed => handed.set(handed.get() + 1),
                Word::Conflicted { .. } if !s.handed_to().is_empty() => {
                    conflicted_held.set(conflicted_held.get() + 1)
                }
                _ => {}
            }
            prop_assert_eq!(restored.handed_to(), s.handed_to());
            // The record of a conflict and the prior word (for #47).
            if s.rivals().iter().any(|r| r.checked().is_some()) {
                recorded.set(recorded.get() + 1);
            }
            if s.rivals().iter().any(Competitor::gone) {
                marked.set(marked.get() + 1);
            }
            if matches!(s.reask(), Some(Reask::CompetitorGone { .. })) {
                returned.set(returned.get() + 1);
            }
            prop_assert_eq!(restored.rivals(), s.rivals());
            prop_assert_eq!(restored.prior(), s.prior());
            if let Word::Mined(m) = s.word() {
                mined.set(mined.get() + 1);
                // The word and its record come back; the recheck falls due.
                prop_assert_eq!(restored.word(), s.word());
                prop_assert_eq!(restored.evidence(), s.evidence());
                prop_assert_eq!(restored.evidence(), Some(m.checked()));
                prop_assert!(restored.suspect());
                prop_assert_eq!(restored.reask(), s.reask().or(Some(&Reask::Recheck)));
                prop_assert_eq!(restored.hints(), s.hints());
                prop_assert_eq!(restored.last_hint_at(), s.last_hint_at());
                prop_assert_eq!(restored.txid(), s.txid());
                prop_assert_eq!(restored.tx_len(), s.tx_len());
            } else {
                prop_assert_eq!(&restored, &s);
                prop_assert_eq!(restored.to_compact(), bytes);
            }
            // A restored state is a fixed point: its bytes restore it exactly.
            let again = restored.to_compact();
            prop_assert_eq!(State::from_compact(&again).unwrap(), restored.clone());
            prop_assert_eq!(State::from_compact(&again).unwrap().to_compact(), again);
            Ok(())
        })
        .unwrap();
    // Both arms run: the generator reaches mined words and every other kind,
    // and measured states of each kind of length field.
    assert!((1..256).contains(&mined.get()), "mined: {}", mined.get());
    for (what, n) in [
        ("measured mined", measured_mined.get()),
        ("measured at 64", at_64.get()),
        ("unmeasured", unmeasured.get()),
        ("handed", handed.get()),
        ("conflicted keeping its instances", conflicted_held.get()),
        ("a record with a checked competitor", recorded.get()),
        ("a competitor marked gone", marked.get()),
        ("a returned word", returned.get()),
    ] {
        assert!(n > 0, "{what}: none");
    }
}

/// A version 1 `conflicted` row on `hash(9)` for the subject's txid, as a
/// published release wrote it: the version, the txid (34 bytes, from the
/// subject's own bytes), word tag 7 with its one id, then version 1's five
/// empty fields. It restores with an empty record and no prior word.
fn version_1_conflicted_of(subject: &Subject) -> State {
    let born = subject.state().to_compact();
    let mut v1 = vec![1];
    v1.extend_from_slice(&born[1..34]);
    v1.extend_from_slice(&[7, 1, 0]);
    v1.extend((0..32).map(|i| u8::from_str_radix(&hash(9)[2 * i..2 * i + 2], 16).unwrap()));
    v1.extend_from_slice(&[0; 5]);
    let s = State::from_compact(&v1).unwrap();
    assert_eq!(s.txid(), subject.txid);
    assert!(s.rivals().is_empty());
    s
}

/// The ids of a `conflicted` word's list and the ids standing on its record
/// are one set, unless the record is empty (a restored version 1 row that
/// nothing has joined, whose word is still the row's own).
fn word_and_record_agree(
    s: &State,
    restored_untouched: Option<&Word>,
) -> Result<(), TestCaseError> {
    if let Word::Conflicted { competitors } = s.word() {
        if s.rivals().is_empty() {
            prop_assert_eq!(Some(s.word()), restored_untouched);
        } else {
            let listed: std::collections::BTreeSet<&str> =
                competitors.iter().map(String::as_str).collect();
            let standing: std::collections::BTreeSet<&str> = s
                .rivals()
                .iter()
                .filter(|r| r.standing())
                .map(Competitor::txid)
                .collect();
            prop_assert_eq!(listed, standing);
        }
    }
    Ok(())
}

/// For #47: over the round trip's generator, every other case born as a
/// restored version 1 `conflicted` row, each step under the door or the latch
/// (the hint byte picks), and the door's reorg at random places as `build`
/// feeds it: after every step the word and the record name the same
/// competitors, unless the record is empty. A restored row that a competitor
/// or a verdict joins puts the row's own competitors on the record as named.
#[test]
fn a_conflicted_word_and_its_record_name_the_same_competitors() {
    let (restored_rows, joined, returned_from_a_row) = (Cell::new(0), Cell::new(0), Cell::new(0));
    runner()
        .run(&states(), |(kind, trace)| {
            let subject = Subject::of(kind);
            let from_row = kind % 2 == 1;
            let mut s = if from_row {
                restored_rows.set(restored_rows.get() + 1);
                version_1_conflicted_of(&subject)
            } else {
                subject.state()
            };
            let mut untouched = from_row.then(|| s.word().clone());
            // Whether the row's own conflict has ended by another door (the
            // subject's proof): a later conflict has its own record and may return.
            let mut left = false;
            let mut h = TestHeaders::default();
            word_and_record_agree(&s, untouched.as_ref())?;
            for (code, height, n, hint) in trace {
                let machine = params().with_doors(hint & 0x80 != 0);
                let empty_before = s.rivals().is_empty() && untouched.is_some();
                let i = input(&mut h, &subject, code, height, n);
                // Read before the step, so that a return by this very step
                // finds the row's conflict still open.
                let was_left = left;
                let was_conflicted = matches!(s.word(), Word::Conflicted { .. });
                let _ = s.step(&machine, &h, i);
                if empty_before && !s.rivals().is_empty() {
                    joined.set(joined.get() + 1);
                }
                // The row's own competitors never leave: a return is of a
                // later conflict, begun after the row's ended by another door.
                if from_row
                    && was_conflicted
                    && !matches!(s.word(), Word::Conflicted { .. })
                    && matches!(s.reask(), Some(Reask::CompetitorGone { .. }))
                {
                    prop_assert!(was_left);
                    returned_from_a_row.set(returned_from_a_row.get() + 1);
                }
                if !matches!(s.word(), Word::Conflicted { .. }) {
                    left = true;
                }
                if !s.rivals().is_empty() || !matches!(s.word(), Word::Conflicted { .. }) {
                    untouched = None;
                }
                word_and_record_agree(&s, untouched.as_ref())?;
                if hint % 11 == 4 {
                    let newest = s
                        .rivals()
                        .iter()
                        .find(|r| r.standing())
                        .and_then(Competitor::checked)
                        .map(CheckedProof::height);
                    if let Some(at) = newest {
                        h.move_root(at, n);
                        let door = params().with_doors(true);
                        let was_conflicted = matches!(s.word(), Word::Conflicted { .. });
                        let _ = s.step(&door, &h, Input::Evidence(Evidence::Chain(reorg(at))));
                        if from_row
                            && was_conflicted
                            && !matches!(s.word(), Word::Conflicted { .. })
                        {
                            // The row's own competitors never leave.
                            prop_assert!(left);
                            returned_from_a_row.set(returned_from_a_row.get() + 1);
                        }
                        if !matches!(s.word(), Word::Conflicted { .. }) {
                            left = true;
                            untouched = None;
                        }
                        word_and_record_agree(&s, untouched.as_ref())?;
                    }
                }
            }
            Ok(())
        })
        .unwrap();
    println!(
        "restored rows {}, joins on a restored row {}, returns from a restored row {}",
        restored_rows.get(),
        joined.get(),
        returned_from_a_row.get()
    );
    assert!(restored_rows.get() > 0, "restored rows: none");
    assert!(joined.get() > 0, "joins on a restored row: none");
    assert!(
        returned_from_a_row.get() > 0,
        "returns of a later conflict on a restored row: none"
    );
}

#[test]
fn every_proper_prefix_is_truncated_and_a_suffix_is_trailing() {
    // Over the generator: every birth, measured or not, and every length
    // field (a prefix that ends inside its varint included).
    runner()
        .run(&states(), |(kind, trace)| {
            let bytes = build(kind, trace).to_compact();
            for n in 0..bytes.len() {
                prop_assert_eq!(
                    State::from_compact(&bytes[..n]),
                    Err(CompactError::Truncated),
                    "prefix {}",
                    n
                );
            }
            let mut long = bytes;
            long.push(0);
            prop_assert_eq!(State::from_compact(&long), Err(CompactError::TrailingBytes));
            Ok(())
        })
        .unwrap();
    let s = build(
        0,
        vec![(9, 10, 5, 0), (13, 10, 9, 3), (0, 10, 7, 0), (10, 10, 7, 1)],
    );
    assert!(matches!(s.word(), Word::Mined(_)));
    let bytes = s.to_compact();
    for n in 0..bytes.len() {
        assert_eq!(
            State::from_compact(&bytes[..n]),
            Err(CompactError::Truncated),
            "prefix {n}"
        );
    }
    let mut long = bytes.clone();
    long.push(0);
    assert_eq!(State::from_compact(&long), Err(CompactError::TrailingBytes));
    let mut later = bytes;
    later[0] = COMPACT_VERSION + 1;
    assert_eq!(
        State::from_compact(&later),
        Err(CompactError::UnknownVersion(COMPACT_VERSION + 1))
    );
}

#[test]
fn bytes_that_forge_a_mined_word_are_refused() {
    let txid = hash(1);
    let mut s = State::new(&txid);
    let mut h = TestHeaders::default();
    let p = proof(&txid, 10, 2);
    h.insert(&p, 10);
    step(&mut s, &h, Input::Evidence(Evidence::Proof(p)));
    let bytes = s.to_compact();
    // version, txid id (tag and 32 bytes), word tag
    assert_eq!(bytes[34], 4);

    // A mined word with no stored proof.
    let mut no_proof = State::new(&txid).to_compact();
    no_proof[34] = 4;
    assert_eq!(
        State::from_compact(&no_proof),
        Err(CompactError::Malformed("mined word with no stored proof"))
    );

    // The stored header's root altered: the record no longer holds together.
    let checked = s.evidence().unwrap();
    let root = hex_bytes(&checked.header().merkle_root);
    let at = find(&bytes, &root, 0);
    let mut forged = bytes.clone();
    forged[at] ^= 1;
    assert_eq!(
        State::from_compact(&forged),
        Err(CompactError::Evidence(CheckError::RootMismatch(10)))
    );

    // The stored proof bound to another transaction.
    let other = hash(9);
    let mut s9 = State::new(&other);
    let p9 = proof(&other, 10, 2);
    let mut h9 = TestHeaders::default();
    h9.insert(&p9, 10);
    step(&mut s9, &h9, Input::Evidence(Evidence::Proof(p9)));
    let mut swapped = s9.to_compact();
    swapped[2..34].copy_from_slice(&hex_bytes(&txid));
    assert_eq!(
        State::from_compact(&swapped),
        Err(CompactError::Evidence(CheckError::TxidMismatch))
    );

    // An unknown tag and a non-canonical varint.
    let mut tag = State::new(&txid).to_compact();
    tag[34] = 10;
    assert_eq!(
        State::from_compact(&tag),
        Err(CompactError::Malformed("word tag"))
    );
    let mut fresh = State::new(&txid).to_compact();
    // Version 4: the hints, the last hint time and the re-ask, then the
    // instances, the competitors, the prior word, the measured length, the
    // mark and the time of the un-saying.
    let hints_at = fresh.len() - 9;
    assert_eq!(&fresh[hints_at..], &[0; 9]);
    fresh.splice(hints_at..hints_at + 1, [0x80, 0x00]);
    assert_eq!(
        State::from_compact(&fresh),
        Err(CompactError::Malformed("varint not shortest"))
    );
}

/// Issue 44: a stored leaf is one of three forms. One whose hash is not 64
/// hex digits, or whose flags contradict, is refused where it is read, never
/// read as a duplicate; a hash an earlier release kept in upper case restores
/// in lower case.
#[test]
fn a_stored_leaf_that_is_no_leaf_is_malformed() {
    let txid = hash(1);
    let sibling = "ab".repeat(32);
    let path = MerklePath::new(
        10,
        vec![vec![
            MerklePathLeaf::new_txid(0, txid.parse().unwrap()),
            MerklePathLeaf::new(1, sibling.parse().unwrap()),
        ]],
    )
    .unwrap();
    let p = Proof::with_stated_len(&txid, STATED_LEN, path).unwrap();
    let mut h = TestHeaders::default();
    h.insert(&p, 10);
    let mut s = State::new(&txid);
    step(&mut s, &h, Input::Evidence(Evidence::Proof(p)));
    let bytes = s.to_compact();
    // The sibling's leaf: its flag byte, the id's tag, the 32 bytes.
    let flags = find(&bytes, &hex_bytes(&sibling), 0) - 2;
    assert_eq!(bytes[flags..flags + 2], [4, 0]);
    let leaf = |form: &[u8]| {
        let mut row = bytes.clone();
        row.splice(flags..flags + 34, form.iter().copied());
        State::from_compact(&row)
    };
    let text = |flags: u8, hash: &str| {
        let mut form = vec![flags, 1, u8::try_from(hash.len()).unwrap()];
        form.extend_from_slice(hash.as_bytes());
        form
    };
    for flags in [4, 6] {
        for hash in ["", "zz", &sibling[..62], &sibling[..63], &"zz".repeat(32)] {
            assert_eq!(
                leaf(&text(flags, hash)),
                Err(CompactError::Malformed("leaf hash")),
                "{flags} {hash:?}"
            );
        }
    }
    // No hash and not a duplicate, a duplicate flagged a txid, an unknown bit.
    for flags in [0, 2, 3, 8, 9] {
        assert_eq!(
            leaf(&[flags]),
            Err(CompactError::Malformed("leaf flags")),
            "{flags}"
        );
    }
    // A duplicate with a hash.
    for flags in [5, 7] {
        let mut form = vec![flags, 0];
        form.extend(hex_bytes(&sibling));
        assert_eq!(
            leaf(&form),
            Err(CompactError::Malformed("leaf flags")),
            "{flags}"
        );
    }
    // A duplicate is still a leaf: the row is read, and its root is another.
    assert_eq!(
        leaf(&[1]),
        Err(CompactError::Evidence(CheckError::RootMismatch(10)))
    );
    let upper = leaf(&text(4, &sibling.to_ascii_uppercase())).unwrap();
    assert_eq!(
        upper.to_compact(),
        State::from_compact(&bytes).unwrap().to_compact()
    );
}

/// A stored proof with a step that decodes as a transaction (BRC-240) is no
/// proof when the row is read back, as at the constructor
/// (`a_step_that_decodes_as_a_transaction_is_no_proof`).
#[test]
fn a_stored_step_that_decodes_as_a_transaction_is_refused() {
    let v: serde_json::Value =
        serde_json::from_str(include_str!("vectors/brc237/t64.json")).unwrap();
    let raw = hex_bytes(v["raw_tx"].as_str().unwrap());
    let display = |half: &[u8]| -> Vec<u8> { half.iter().rev().copied().collect() };
    let text = |b: &[u8]| -> String { b.iter().map(|b| format!("{b:02x}")).collect() };
    let txid = text(&display(&raw[..32]));
    let p = proof(&txid, 10, 2);
    let mut h = TestHeaders::default();
    h.insert(&p, 10);
    let mut s = State::new(&txid);
    step(&mut s, &h, Input::Evidence(Evidence::Proof(p)));
    let mut bytes = s.to_compact();
    let at = find(&bytes, &hex_bytes(&hash(2)), 0);
    bytes[at..at + 32].copy_from_slice(&display(&raw[32..]));
    assert!(matches!(
        State::from_compact(&bytes),
        Err(CompactError::Evidence(CheckError::InvalidProof(_)))
    ));
}

/// A path with a leaf outside its tree (an offset no node of a tree of that
/// many levels has), under either end of the bsv-rs range. bsv-rs 0.12 refuses
/// the path, so no constructor yields a proof and a row that holds one restores
/// nothing. bsv-rs 0.11 reads it and nothing here refuses it: the proof reduces
/// to the root of the same path inside its tree, and proves only that. The
/// crate's answer is bsv-rs's own, the same at each of its doors.
#[test]
fn a_leaf_outside_its_tree_is_refused_or_proves_only_what_the_path_inside_proves() {
    let raw = tx_bytes(7, STATED_LEN as usize);
    let txid = txid_of(&raw);
    let tx = |offset| MerklePathLeaf::new_txid(offset, txid.parse().unwrap());
    let node = |offset, n| MerklePathLeaf::new(offset, hash(n).parse().unwrap());
    for (name, outside, inside) in [
        (
            "level 0",
            vec![vec![tx(2), node(3, 2)]],
            vec![vec![tx(0), node(1, 2)]],
        ),
        (
            "both levels",
            vec![vec![tx(4), node(5, 2)], vec![node(3, 3)]],
            vec![vec![tx(0), node(1, 2)], vec![node(1, 3)]],
        ),
        (
            "a spare leaf at level 1",
            vec![vec![tx(0), node(1, 2)], vec![node(1, 3), node(2, 4)]],
            vec![vec![tx(0), node(1, 2)], vec![node(1, 3)]],
        ),
    ] {
        let read = MerklePath::new_unchecked(10, outside.clone()).is_ok();
        let outside = MerklePath {
            block_height: 10,
            path: outside,
        };
        let inside = Proof::new(&raw, MerklePath::new(10, inside).unwrap()).unwrap();
        for built in [
            Proof::new(&raw, outside.clone()),
            Proof::with_stated_len(&txid, STATED_LEN, outside),
        ] {
            match built {
                Ok(p) => {
                    assert!(read, "{name}");
                    assert_eq!(p.root(), inside.root(), "{name}");
                }
                Err(fault) => {
                    assert!(!read, "{name}");
                    assert!(matches!(fault, CheckError::InvalidProof(_)), "{name}");
                }
            }
        }
    }

    // The row of a mined word, its two leaves moved from 0 and 1 to 2 and 3.
    let p = proof_of(&raw, 10, 2);
    let mut h = TestHeaders::default();
    h.insert(&p, 10);
    let mut s = State::measured(&raw);
    step(&mut s, &h, Input::Evidence(Evidence::Proof(p)));
    let mut row = s.to_compact();
    // One level of two leaves: a leaf is its offset, its flags, the id's tag
    // and the 32 bytes.
    let leaves = find(&row, &[1, 2, 0, 6, 0], 0) + 2;
    assert_eq!(row[leaves + 3..leaves + 35], hex_bytes(&txid));
    assert_eq!(row[leaves + 35..leaves + 38], [1, 4, 0]);
    row[leaves] = 2;
    row[leaves + 35] = 3;
    let moved = vec![vec![tx(2), node(3, 2)]];
    match State::from_compact(&row) {
        Ok(restored) => {
            assert!(MerklePath::new_unchecked(10, moved).is_ok());
            assert!(restored.suspect());
            assert_eq!(restored.reask(), Some(&Reask::Recheck));
        }
        Err(fault) => {
            assert!(MerklePath::new_unchecked(10, moved).is_err());
            assert!(matches!(
                fault,
                CompactError::Evidence(CheckError::InvalidProof(_))
            ));
        }
    }
}

/// A competitor is another transaction: a stored row whose competitor is the
/// tracked transaction is refused, whatever case the competitor's id is
/// written in. The form keeps an id that is not lower case as text.
#[test]
fn a_stored_competitor_that_is_the_tracked_transaction_is_refused_in_any_case() {
    let txid = "ab".repeat(32);
    let mut s = State::new(&txid);
    step(
        &mut s,
        &TestHeaders::default(),
        Input::Evidence(Evidence::Verdict(NodeVerdict::Conflicted {
            competitors: vec![hash(9)],
        })),
    );
    let bytes = s.to_compact();
    // The record's one competitor, `00 id` then `00 00 00`, before the prior
    // word `01 00`, no measured length `00`, no mark `00` and no un-saying `00`.
    let at = bytes.len() - 41;
    assert_eq!(bytes[at], 0);
    assert_eq!(&bytes[at + 1..at + 33], hex_bytes(&hash(9)));
    let naming = |id: Vec<u8>| {
        let mut row = bytes.clone();
        row.splice(at..at + 33, id);
        State::from_compact(&row)
    };
    let text = |id: &str| -> Vec<u8> { [1, 64].into_iter().chain(id.bytes()).collect() };
    let raw = |id: &str| -> Vec<u8> { [0].into_iter().chain(hex_bytes(id)).collect() };
    let own = Err(CompactError::Evidence(CheckError::TxidMismatch));
    assert_eq!(naming(raw(&txid)), own, "lower case");
    assert_eq!(naming(text(&txid.to_ascii_uppercase())), own, "upper case");
    assert_eq!(naming(text(&"aB".repeat(32))), own, "mixed case");
    // Another transaction's id restores in either case.
    assert!(naming(raw(&"cd".repeat(32))).is_ok());
    assert!(naming(text(&"CD".repeat(32))).is_ok());
}

#[test]
fn a_restored_mined_word_is_rechecked_before_it_counts() {
    let txid = hash(1);
    let mut h = TestHeaders::default();
    let p = proof(&txid, 10, 2);
    h.insert(&p, 10);
    let mut tracker = Tracker::new(params());
    tracker
        .apply(&txid, &h, Input::Evidence(Evidence::Proof(p)))
        .unwrap();
    let bytes = tracker.get(&txid).unwrap().to_compact();

    // A fresh host (a Worker's next request) restores it: suspect, recheck due.
    let mut host = Tracker::new(params());
    let restored = State::from_compact(&bytes).unwrap();
    mined(&restored, 10);
    assert!(restored.suspect());
    assert_eq!(restored.reask(), Some(&Reask::Recheck));
    assert_eq!(host.restore(restored.clone()), Ok(None));
    assert_eq!(
        host.restore(restored),
        Ok(Some(State::from_compact(&bytes).unwrap()))
    );

    // The next tip reaches it through the suspect set; the headers agree.
    let updates = host.on_chain(&h, tip(11, 90));
    assert_eq!(updates.len(), 1);
    assert_eq!(updates[0].result, Ok(()));
    let after = host.get(&txid).unwrap();
    mined(after, 10);
    assert!(!after.suspect());
    assert_eq!(after.reask(), None);

    // Restored again while the chain moved under it: the recheck makes it stale.
    let mut moved = TestHeaders::default();
    moved.insert(&proof(&txid, 10, 3), 77);
    let mut s = State::from_compact(&bytes).unwrap();
    step(&mut s, &moved, Input::Evidence(Evidence::Recheck));
    assert_eq!(s.word(), &Word::Stale);
    assert_eq!(s.reask(), Some(&Reask::Reorg { height: 10 }));
    assert_eq!(
        s.evidence(),
        State::from_compact(&bytes).unwrap().evidence()
    );
}

/// Version 2's refusals (for #56): each byte string the encoder never writes.
#[test]
fn version_2_refusals() {
    let h = TestHeaders::default();
    let txid = hash(1);
    let mut s = State::new(&txid);
    let hand = |instance: &str, at| {
        Input::Host(HostAction::HandOver {
            instance: instance.into(),
            at,
        })
    };
    step(&mut s, &h, hand("a", 5));
    step(&mut s, &h, hand("b", 6));
    step(&mut s, &h, Input::Host(HostAction::Tick(65)));
    assert_eq!(s.reask(), Some(&Reask::Reannounce));
    let bytes = s.to_compact();
    assert_eq!(State::from_compact(&bytes).unwrap(), s);
    // version, txid (34 bytes), word tag 9 handed, evidence 0, suspect 0,
    // hints 0, last hint 0, re-ask 1 and tag 7, two instances ("a" at 5,
    // "b" at 6), no competitor, no prior word, no measured length, not
    // retaken, no un-saying.
    assert_eq!(bytes[34], 9);
    let tail = [0, 0, 0, 0, 1, 7, 2, 1, b'a', 5, 1, b'b', 6, 0, 0, 0, 0, 0];
    assert_eq!(&bytes[35..], &tail);
    let malformed = |b: &[u8], why| {
        assert_eq!(State::from_compact(b), Err(CompactError::Malformed(why)));
    };

    // Under version 1, word tag 9 and re-ask tag 7 do not exist.
    let mut v1 = bytes[..35].to_vec();
    v1[0] = 1;
    v1.extend_from_slice(&[0, 0, 0, 0, 0]);
    malformed(&v1, "word tag");
    let mut v1 = State::new(&txid).to_compact();
    v1.truncate(v1.len() - 7);
    v1[0] = 1;
    v1.extend_from_slice(&[1, 7]);
    malformed(&v1, "re-ask tag");
    // Nor re-ask tag 8, which version 2 reads (for #47).
    let mut v1 = State::new(&txid).to_compact();
    v1.truncate(v1.len() - 7);
    v1[0] = 1;
    v1.extend_from_slice(&[1, 8, 0]);
    malformed(&v1, "re-ask tag");

    // A handed word with no instance.
    let mut none = bytes[..41].to_vec();
    none.extend_from_slice(&[0, 0, 0, 0, 0, 0]);
    malformed(&none, "handed word with no instance");
    // An instance named twice.
    let mut twice = bytes.clone();
    twice[46] = b'a';
    malformed(&twice, "instance named twice");
    // Instances beside a word that holds none.
    for tag in [0, 1, 2, 3, 5, 8] {
        let mut beside = bytes.clone();
        beside[34] = tag;
        malformed(&beside, "instances beside a word that holds none");
    }
    // The record of competitors and the prior word hold values since #47:
    // their refusals are `the_record_and_the_prior_word_refusals`.
    // A version 1 row with the three fields is trailing.
    let mut long = State::new(&txid).to_compact();
    long[0] = 1;
    assert_eq!(State::from_compact(&long), Err(CompactError::TrailingBytes));
}

/// A conflict that began from `handed` keeps its instances, and the bytes
/// hold them (`Tracker.verdictHanded`).
#[test]
fn conflicted_from_handed_keeps_its_instances_through_the_bytes() {
    let h = TestHeaders::default();
    let mut s = State::new(hash(1));
    step(
        &mut s,
        &h,
        Input::Host(HostAction::HandOver {
            instance: "a".into(),
            at: 5,
        }),
    );
    step(
        &mut s,
        &h,
        Input::Evidence(Evidence::Verdict(NodeVerdict::Conflicted {
            competitors: vec![hash(9)],
        })),
    );
    assert_eq!(s.handed_to(), &[HandedTo::new("a", 5)]);
    assert_eq!(State::from_compact(&s.to_compact()).unwrap(), s);
}

/// The measured length, before the two closing fields: `0`, or `1` and a varint. A
/// transaction of exactly 64 bytes is never taken as proven by a merkle path,
/// so that length beside a stored proof is refused.
#[test]
fn tx_length_field() {
    let txid = hash(1);
    let fresh = State::new(&txid).to_compact();
    let with = |row: &[u8], field: &[u8]| {
        let mut bytes = row[..row.len() - 3].to_vec();
        bytes.extend_from_slice(field);
        bytes.extend([0, 0]);
        bytes
    };
    let read = |bytes: &[u8]| State::from_compact(bytes).map(|s| s.tx_len());

    // `00`: the host never handed the bytes.
    assert_eq!(fresh[fresh.len() - 3..], [0, 0, 0]);
    assert_eq!(read(&fresh), Ok(None));
    // `01` and a varint: a measure, written back as it was read.
    for (field, len) in [
        (&[1, 0x3f][..], 63),
        (&[1, 0x41][..], 65),
        (&[1, 0xbf, 0x01][..], 191),
        // A length of zero is a measure, never absence.
        (&[1, 0x00][..], 0),
        // 64 with no stored proof: a state measured at 64.
        (&[1, 0x40][..], AMBIGUOUS_TX_LEN),
    ] {
        let bytes = with(&fresh, field);
        assert_eq!(read(&bytes), Ok(Some(len)));
        let restored = State::from_compact(&bytes).unwrap();
        assert_eq!(restored.to_compact(), bytes);
        assert_ne!(restored, State::new(&txid));
    }

    // Beside a stored proof: 63 is read, 64 is refused.
    let mut h = TestHeaders::default();
    let p = proof(&txid, 10, 2);
    h.insert(&p, 10);
    let mut s = State::new(&txid);
    step(&mut s, &h, Input::Evidence(Evidence::Proof(p)));
    let mined_row = s.to_compact();
    assert_eq!(read(&mined_row), Ok(None));
    assert_eq!(read(&with(&mined_row, &[1, 0x3f])), Ok(Some(63)));
    assert_eq!(
        read(&with(&mined_row, &[1, 0x40])),
        Err(CompactError::Evidence(CheckError::AmbiguousLength))
    );
    // The same for a stale word, which keeps its record.
    let mut moved = h.clone();
    moved.move_root(10, 77);
    step(&mut s, &moved, Input::Evidence(Evidence::Recheck));
    assert_eq!(s.word(), &Word::Stale);
    assert_eq!(
        read(&with(&s.to_compact(), &[1, 0x40])),
        Err(CompactError::Evidence(CheckError::AmbiguousLength))
    );

    // The refusals of the field's own bytes.
    assert_eq!(
        read(&with(&fresh, &[2])),
        Err(CompactError::Malformed("flag"))
    );
    assert_eq!(
        read(&with(&fresh, &[1, 0x80, 0x00])),
        Err(CompactError::Malformed("varint not shortest"))
    );
    // Bytes without the field, or with its flag alone.
    assert_eq!(read(&with(&fresh, &[])), Err(CompactError::Truncated));
    assert_eq!(read(&with(&fresh, &[1])), Err(CompactError::Truncated));
    assert_eq!(
        read(&with(&fresh, &[1, 0x3f, 0])),
        Err(CompactError::TrailingBytes)
    );

    // A version 1 row has no such field and reads unmeasured.
    let mut v1 = fresh[..fresh.len() - 6].to_vec();
    v1[0] = 1;
    assert_eq!(read(&v1), Ok(None));
}

fn hex_bytes(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}

fn find(haystack: &[u8], needle: &[u8], from: usize) -> usize {
    from + haystack[from..]
        .windows(needle.len())
        .position(|w| w == needle)
        .unwrap()
}

/// A conflicted state on X's checked proof (`tx_bytes(2, 191)` at 10), and the
/// offset of X's entry on the record: its id is the second `00` and X's raw
/// bytes (the word's list holds one before it, its proof and path two after).
fn with_a_checked_competitor() -> (State, Vec<u8>, usize) {
    let x = competitor(2, 10, 3);
    let mut h = TestHeaders::default();
    h.insert(&x, 10);
    let mut s = State::new(hash(1));
    step(&mut s, &h, Input::Evidence(Evidence::Competitor(x.clone())));
    let bytes = s.to_compact();
    let mut id = vec![0u8];
    id.extend((0..32).map(|i| u8::from_str_radix(&x.txid()[2 * i..2 * i + 2], 16).unwrap()));
    let at: Vec<usize> = (0..bytes.len() - 33)
        .filter(|&i| bytes[i..i + 33] == id[..])
        .collect();
    // The word's list, the record's entry, the record's proof and its
    // path's leaf.
    assert_eq!(at.len(), 4);
    (s, bytes, at[1])
}

/// A state with a record round-trips: a checked competitor with its length
/// and its proof, a named one, the marks after a return and the prior word.
/// A restored record is not marked suspect: it comes back exactly.
#[test]
fn a_state_with_a_record_round_trips() {
    let (s, bytes, at) = with_a_checked_competitor();
    // The length of 191 (`01 bf 01`), then the checked proof.
    assert_eq!(&bytes[at + 33..at + 37], &[1, 0xbf, 1, 1]);
    // The mark, the prior word `unknown`, no measured length, not retaken,
    // no un-saying.
    assert_eq!(&bytes[bytes.len() - 6..], &[0, 1, 0, 0, 0, 0]);
    let restored = State::from_compact(&bytes).unwrap();
    assert_eq!(restored, s);
    assert!(!restored.suspect());
    assert_eq!(restored.rivals()[0].tx_len(), Some(191));
    assert!(restored.rivals()[0].checked().is_some());

    // After a return: the mark, the re-ask, a named competitor beside.
    let x = competitor(2, 10, 3);
    let mut h = TestHeaders::default();
    h.insert(&x, 10);
    let door = params().with_doors(true);
    let mut r = State::new(hash(1));
    step(&mut r, &h, Input::Host(HostAction::Build));
    r.step(
        &door,
        &h,
        Input::Evidence(Evidence::Verdict(NodeVerdict::Conflicted {
            competitors: vec![hash(5)],
        })),
    )
    .unwrap();
    r.step(&door, &h, Input::Evidence(Evidence::Competitor(x)))
        .unwrap();
    assert_eq!(r.prior(), Some(&Word::Built));
    let named = State::from_compact(&r.to_compact()).unwrap();
    assert_eq!(named, r);
    // Only the named competitor stands, so the word never returns; a
    // stored row keeps that across the bytes.
    h.move_root(10, 300);
    r.step(&door, &h, Input::Evidence(Evidence::Chain(reorg(10))))
        .unwrap();
    assert_eq!(
        r.word(),
        &Word::Conflicted {
            competitors: vec![hash(5)]
        }
    );
    let marks: Vec<bool> = r.rivals().iter().map(Competitor::gone).collect();
    assert_eq!(marks, [true, false]);
    assert_eq!(State::from_compact(&r.to_compact()).unwrap(), r);

    let mut gone = State::new(hash(1));
    let x = competitor(2, 10, 3);
    let mut hx = TestHeaders::default();
    hx.insert(&x, 10);
    gone.step(&door, &hx, Input::Evidence(Evidence::Competitor(x)))
        .unwrap();
    hx.move_root(10, 300);
    gone.step(&door, &hx, Input::Evidence(Evidence::Chain(reorg(10))))
        .unwrap();
    assert!(matches!(gone.reask(), Some(Reask::CompetitorGone { .. })));
    let bytes = gone.to_compact();
    assert_eq!(State::from_compact(&bytes).unwrap(), gone);
    assert_eq!(State::from_compact(&bytes).unwrap().to_compact(), bytes);
}

/// The record's and the prior word's refusals (for #47): each byte string
/// the encoder never writes.
#[test]
fn the_record_and_the_prior_word_refusals() {
    let refused = |b: &[u8], why: CompactError, what: &str| {
        assert_eq!(State::from_compact(b), Err(why), "{what}");
    };
    let malformed = CompactError::Malformed;
    let (s, bytes, at) = with_a_checked_competitor();

    // A competitor that is the tracked transaction.
    let mut own = bytes.clone();
    own[at + 1..at + 33].copy_from_slice(&bytes[2..34]);
    refused(
        &own,
        CompactError::Evidence(CheckError::TxidMismatch),
        "the tracked txid as a competitor",
    );
    // A competitor's proof that is another transaction's.
    let mut other = bytes.clone();
    other[at + 32] ^= 1;
    refused(
        &other,
        CompactError::Evidence(CheckError::TxidMismatch),
        "a proof of another txid",
    );
    // A checked proof with no length.
    let mut no_len = bytes.clone();
    no_len.splice(at + 33..at + 36, [0]);
    refused(
        &no_len,
        malformed("competitor's proof with no length"),
        "no length",
    );
    // A length of 64.
    let mut at_64 = bytes.clone();
    at_64.splice(at + 33..at + 36, [1, 64]);
    refused(
        &at_64,
        CompactError::Evidence(CheckError::AmbiguousLength),
        "a length of 64",
    );
    // A record that does not hold together: its root changed.
    let gone_at = bytes.len() - 6;
    let mut root = bytes.clone();
    root[gone_at - 2] ^= 1;
    assert!(
        matches!(State::from_compact(&root), Err(CompactError::Evidence(_))),
        "a root that does not hold"
    );
    // A competitor marked gone keeps its mark: a checked one restores.
    let mut marked = bytes.clone();
    marked[gone_at] = 1;
    let restored = State::from_compact(&marked).unwrap();
    assert!(restored.rivals()[0].gone());
    assert_eq!(restored.word(), s.word());

    // A named competitor (a node's verdict): `id 00 00 00`.
    let mut v = State::new(hash(1));
    step(
        &mut v,
        &TestHeaders::default(),
        Input::Evidence(Evidence::Verdict(NodeVerdict::Conflicted {
            competitors: vec![hash(9)],
        })),
    );
    let named = v.to_compact();
    let tail = named.len() - 8;
    assert_eq!(&named[tail..], &[0, 0, 0, 1, 0, 0, 0, 0]);
    let mut with_len = named.clone();
    with_len.splice(tail..tail + 1, [1, 5]);
    refused(
        &with_len,
        malformed("named competitor with a length"),
        "a named competitor with a length",
    );
    let mut gone = named.clone();
    gone[tail + 2] = 1;
    refused(
        &gone,
        malformed("named competitor marked gone"),
        "a named competitor marked gone",
    );

    // The prior word: never `mined` (tag 4) and never `conflicted` (tag 7).
    let prior = named.len() - 5;
    for word in [vec![4u8], vec![7, 0]] {
        let mut b = named.clone();
        b.splice(prior..prior + 2, [1].into_iter().chain(word));
        refused(&b, malformed("prior word"), "a prior word");
    }
    let mut flag = named.clone();
    flag[prior] = 2;
    refused(&flag, malformed("flag"), "a prior word's flag");

    // A count of competitors past the bytes left.
    let mut count = named.clone();
    count[tail - 34] = 9;
    refused(&count, CompactError::Truncated, "a count past the bytes");
}
