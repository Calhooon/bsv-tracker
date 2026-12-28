//! The compact bytes pinned (bsv-stack-lean #92; the make-room pull request
//! of the rulings of 2026-11-17, the stack's 28.8.1 (c)): fixed states that
//! between them hold every word, a checked proof, every hint status with and
//! without a verdict and every re-ask, each written by `State::to_compact`
//! and compared with bytes spelled out here as hex. A change that moves one
//! byte the crate writes fails here, whatever else it keeps.
//!
//! The goldens are the version 2 bytes 0.9.0-beta.11 wrote, and they never
//! move: a row a host stored still restores. Versions 3 and 4 are their
//! relations (`version_3_of`, `version_4_of`), spelled whole for the states of
//! the mark `retaken` and of the time `unsaid_at`.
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

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The bytes 0.9.0 wrote for a state no take brought back, by the version 2
/// bytes of the same state: the opening byte `03` and one byte `00` at the end.
fn version_3_of(version_2: &str) -> String {
    assert!(version_2.starts_with("02"));
    format!("03{}00", &version_2[2..])
}

/// The bytes such a state writes now, where no hint un-said its last `seen`:
/// the version 3 bytes with the opening byte `04` and one more `00`.
fn version_4_of(version_2: &str) -> String {
    format!("04{}00", &version_3_of(version_2)[2..])
}

/// The bytes the state writes, against its version 2 golden, which restores
/// the same; a state whose word is not
/// `mined` also restores equal to itself (a mined word restores suspect with
/// its recheck due, `State::from_compact`'s rule, so it is not compared).
fn golden(name: &str, s: &State, version_2: &str) {
    let bytes = s.to_compact();
    assert_eq!(
        hex(&bytes),
        version_4_of(version_2),
        "{name}: the compact bytes moved"
    );
    let restored = State::from_compact(&bytes).unwrap();
    assert!(!restored.retaken(), "{name}");
    for (version, row) in [(2, version_2.to_owned()), (3, version_3_of(version_2))] {
        assert_eq!(
            State::from_compact(&unhex(&row)).unwrap(),
            restored,
            "{name}: version {version}"
        );
    }
    if !matches!(s.word(), Word::Mined(_)) {
        assert_eq!(&restored, s, "{name}");
    }
}

/// A verdict read from an ARC body, so the test builds none by literal.
fn arc(body: &str, source: &str, observed: u64) -> Hint {
    Verdict::from_arc_body(&hash(1), body.as_bytes())
        .unwrap()
        .into_hint(source, observed)
}

/// Every hint status: nine without a verdict, nine with one.
fn every_hint() -> Vec<Hint> {
    let plain = [
        HintStatus::Accepted,
        HintStatus::Seen,
        HintStatus::Mined { height: 900 },
        HintStatus::StaleBlock,
        HintStatus::Rejected {
            reason: "r \u{e9}".into(),
        },
        HintStatus::DoubleSpend {
            competitors: vec![hash(7), "not-an-id".into()],
        },
        HintStatus::DoubleSpend {
            competitors: vec![],
        },
        HintStatus::OrphanMempool,
        HintStatus::Unknown,
        HintStatus::MempoolPresent {
            source: "courier-a".into(),
        },
    ];
    let mut hints: Vec<Hint> = plain
        .into_iter()
        .enumerate()
        .map(|(i, status)| Hint::new(format!("plain-{i}"), status, 100 + i as u64))
        .collect();
    let competitor = hash(7);
    let bodies = [
        r#"{"txStatus":"ACCEPTED_BY_NETWORK"}"#.to_string(),
        r#"{"txStatus":"SEEN_ON_NETWORK","extraInfo":"note"}"#.to_string(),
        r#"{"txStatus":"MINED","blockHeight":900}"#.to_string(),
        r#"{"txStatus":"MINED_IN_STALE_BLOCK","blockHeight":899}"#.to_string(),
        r#"{"txStatus":"REJECTED","extraInfo":"bad script"}"#.to_string(),
        format!(r#"{{"txStatus":"DOUBLE_SPEND_ATTEMPTED","competingTxs":["{competitor}"]}}"#),
        r#"{"txStatus":"SEEN_IN_ORPHAN_MEMPOOL"}"#.to_string(),
        r#"{"txStatus":"UNKNOWN"}"#.to_string(),
    ];
    for (i, body) in bodies.iter().enumerate() {
        hints.push(arc(body, &format!("arc-{i}"), 200 + i as u64));
    }
    // The presence hint is never a broadcaster's reduction; a host may still
    // keep a verdict beside it.
    let mut present = arc(r#"{"txStatus":"SEEN_ON_NETWORK"}"#, "courier", 300);
    present.status = HintStatus::MempoolPresent {
        source: "courier-b".into(),
    };
    hints.push(present);
    hints
}

fn mined_state(h: &mut TestHeaders) -> State {
    let txid = hash(1);
    let p = proof(&txid, 10, 2);
    h.insert(&p, 10);
    let mut s = State::new(&txid);
    step(&mut s, h, Input::Evidence(Evidence::Proof(p)));
    s
}

#[test]
fn every_hint_status_with_and_without_a_verdict_is_held() {
    let hints = every_hint();
    for (code, want) in [
        (0, 2),
        (1, 2),
        (2, 2),
        (3, 2),
        (4, 2),
        (5, 3),
        (6, 2),
        (7, 2),
        (8, 2),
    ] {
        let n = hints
            .iter()
            .filter(|h| match code {
                0 => h.status == HintStatus::Accepted,
                1 => h.status == HintStatus::Seen,
                2 => matches!(h.status, HintStatus::Mined { .. }),
                3 => h.status == HintStatus::StaleBlock,
                4 => matches!(h.status, HintStatus::Rejected { .. }),
                5 => matches!(h.status, HintStatus::DoubleSpend { .. }),
                6 => h.status == HintStatus::OrphanMempool,
                7 => h.status == HintStatus::Unknown,
                _ => matches!(h.status, HintStatus::MempoolPresent { .. }),
            })
            .count();
        assert_eq!(n, want, "status {code}");
    }
    assert_eq!(hints.iter().filter(|h| h.verdict.is_some()).count(), 9);
}

fn unknown_and_no_reask_state() -> State {
    State::new(hash(1))
}

#[test]
fn unknown_and_no_reask() {
    golden(
        "unknown",
        &unknown_and_no_reask_state(),
        "0200000000000000000000000000000000000000000000000000000000000000000100000000000000000000",
    );
}

/// The row 0.9.0-beta.11 wrote for a `built` word after a spend attempt.
const BUILT_WITH_SPEND: &str = concat!(
    "02000000000000000000000000000000000000000000000000000000000000000001010000000001",
    "0600000000",
);

/// That row, restored, its re-ask as it was written. No run writes it now: a
/// spend attempt on a `built` word leaves the state as it was.
fn built_with_spend_state() -> State {
    let s = State::from_compact(&unhex(BUILT_WITH_SPEND)).unwrap();
    assert_eq!(s.word(), &Word::Built);
    assert_eq!(s.reask(), Some(&Reask::Spend));
    s
}

#[test]
fn built_with_spend() {
    golden("built", &built_with_spend_state(), BUILT_WITH_SPEND);
}

fn announced_with_age_state() -> State {
    let h = TestHeaders::default();
    let mut s = State::new(hash(1));
    step(&mut s, &h, Input::Host(HostAction::Build));
    step(&mut s, &h, hint(HintStatus::Accepted, 10));
    step(&mut s, &h, Input::Host(HostAction::Tick(70)));
    assert_eq!(s.word(), &Word::Announced);
    assert_eq!(s.reask(), Some(&Reask::Age));
    s
}

#[test]
fn announced_with_age() {
    golden(
        "announced",
        &announced_with_age_state(),
        concat!(
            "02000000000000000000000000000000000000000000000000000000000000000001020000011073",
            "7475622062726f6164636173746572000a00010a010500000000",
        ),
    );
}

/// The row 0.9.0-beta.11 wrote for a `seen` word with every hint on record:
/// its clock is the time of the last hint heard (300), as every hint moved
/// the clock then.
const SEEN_WITH_EVERY_HINT: &str = concat!(
    "02000000000000000000000000000000000000000000000000000000000000000001030000130763",
    "6f75726965720809636f75726965722d62ac02010f5345454e5f4f4e5f4e4554574f524b00000005",
    "6172632d3707cf010107554e4b4e4f574e000000056172632d3606ce0101165345454e5f494e5f4f",
    "525048414e5f4d454d504f4f4c000000056172632d35050100000000000000000000000000000000",
    "0000000000000000000000000000000007cd010116444f55424c455f5350454e445f415454454d50",
    "54454400000100000000000000000000000000000000000000000000000000000000000000000705",
    "6172632d34040a62616420736372697074cc01010852454a454354454400010a6261642073637269",
    "707400056172632d3303cb0101144d494e45445f494e5f5354414c455f424c4f434b018307000005",
    "6172632d32028407ca0101054d494e45440184070000056172632d3101c901010f5345454e5f4f4e",
    "5f4e4554574f524b0001046e6f746500056172632d3000c801011341434345505445445f42595f4e",
    "4554574f524b00000007706c61696e2d390809636f75726965722d616d0007706c61696e2d38076c",
    "0007706c61696e2d37066b0007706c61696e2d3605006a0007706c61696e2d350502000000000000",
    "00000000000000000000000000000000000000000000000000000701096e6f742d616e2d69646900",
    "07706c61696e2d3404047220c3a9680007706c61696e2d3303670007706c61696e2d320284076600",
    "07706c61696e2d3101650007706c61696e2d3000640001ac020102056172632d3707cf010107554e",
    "4b4e4f574e00000000000000",
);

/// That row, restored. No run writes it now: the same inputs give the same
/// word, hints and re-ask, and a clock at the hint that moved the word (101).
fn seen_with_every_hint_and_a_hint_reask_state() -> State {
    let h = TestHeaders::default();
    let mut now = State::new(hash(1));
    step(&mut now, &h, Input::Host(HostAction::Build));
    for hint in every_hint() {
        step(&mut now, &h, Input::Hint(hint));
    }
    let s = State::from_compact(&unhex(SEEN_WITH_EVERY_HINT)).unwrap();
    assert_eq!(s.word(), &Word::Seen);
    assert_eq!(s.hints().len(), 19);
    assert!(matches!(s.reask(), Some(Reask::Hint(_))));
    assert_eq!(s.last_hint_at(), Some(300));
    assert_eq!(now.word(), s.word());
    assert_eq!(now.hints(), s.hints());
    assert_eq!(now.reask(), s.reask());
    assert_eq!(now.last_hint_at(), Some(101));
    s
}

#[test]
fn seen_with_every_hint_and_a_hint_reask() {
    golden(
        "seen",
        &seen_with_every_hint_and_a_hint_reask_state(),
        SEEN_WITH_EVERY_HINT,
    );
}

fn mined_with_recheck_state() -> State {
    let mut h = TestHeaders::default();
    let mut s = mined_state(&mut h);
    let other = competitor(2, 11, 3);
    h.insert(&other, 11);
    step(&mut s, &h, Input::Evidence(Evidence::Competitor(other)));
    assert!(matches!(s.word(), Word::Mined(_)));
    assert!(s.evidence().is_some());
    assert_eq!(s.reask(), Some(&Reask::Recheck));
    s
}

#[test]
fn mined_with_recheck() {
    golden(
        "mined",
        &mined_with_recheck_state(),
        concat!(
            "02000000000000000000000000000000000000000000000000000000000000000001040100000000",
            "00000000000000000000000000000000000000000000000000000000010a01020006000000000000",
            "00000000000000000000000000000000000000000000000000000101040000000000000000000000",
            "00000000000000000000000000000000000000000002000000000000000000000000000000000000",
            "00000000000000000000000000000a00ff8f6e7ac7aa0bfc98af8be24ed6ae1ab243f64aaa065366",
            "b2215e697fddb64b00ff8f6e7ac7aa0bfc98af8be24ed6ae1ab243f64aaa065366b2215e697fddb6",
            "4b01000000010400000000",
        ),
    );
}

fn mined_suspect_with_fork_state() -> State {
    let mut h = TestHeaders::default();
    let mut s = mined_state(&mut h);
    step(&mut s, &h, Input::Evidence(Evidence::Chain(fork(9))));
    assert!(s.suspect());
    assert_eq!(s.reask(), Some(&Reask::Fork { height: 9 }));
    s
}

#[test]
fn mined_suspect_with_fork() {
    golden(
        "fork",
        &mined_suspect_with_fork_state(),
        concat!(
            "02000000000000000000000000000000000000000000000000000000000000000001040100000000",
            "00000000000000000000000000000000000000000000000000000000010a01020006000000000000",
            "00000000000000000000000000000000000000000000000000000101040000000000000000000000",
            "00000000000000000000000000000000000000000002000000000000000000000000000000000000",
            "00000000000000000000000000000a00ff8f6e7ac7aa0bfc98af8be24ed6ae1ab243f64aaa065366",
            "b2215e697fddb64b00ff8f6e7ac7aa0bfc98af8be24ed6ae1ab243f64aaa065366b2215e697fddb6",
            "4b0101000001010900000000",
        ),
    );
}

fn stale_with_reorg_state() -> State {
    let mut h = TestHeaders::default();
    let mut s = mined_state(&mut h);
    h.move_root(10, 50);
    step(&mut s, &h, Input::Evidence(Evidence::Chain(reorg(10))));
    assert_eq!(s.word(), &Word::Stale);
    assert_eq!(s.reask(), Some(&Reask::Reorg { height: 10 }));
    s
}

#[test]
fn stale_with_reorg() {
    golden(
        "stale",
        &stale_with_reorg_state(),
        concat!(
            "02000000000000000000000000000000000000000000000000000000000000000001050100000000",
            "00000000000000000000000000000000000000000000000000000000010a01020006000000000000",
            "00000000000000000000000000000000000000000000000000000101040000000000000000000000",
            "00000000000000000000000000000000000000000002000000000000000000000000000000000000",
            "00000000000000000000000000000a00ff8f6e7ac7aa0bfc98af8be24ed6ae1ab243f64aaa065366",
            "b2215e697fddb64b00ff8f6e7ac7aa0bfc98af8be24ed6ae1ab243f64aaa065366b2215e697fddb6",
            "4b0100000001000a00000000",
        ),
    );
}

fn rejected_with_proof_failed_state() -> State {
    let h = TestHeaders::default();
    let mut s = State::new(hash(1));
    step(
        &mut s,
        &h,
        Input::Evidence(Evidence::Verdict(NodeVerdict::Rejected {
            reason: "node said no".into(),
        })),
    );
    let wrong = proof(&hash(3), 12, 4);
    assert_eq!(
        s.step(&params(), &h, Input::Evidence(Evidence::Proof(wrong))),
        Err(CheckError::TxidMismatch)
    );
    assert_eq!(s.reask(), Some(&Reask::ProofFailed { height: 12 }));
    s
}

#[test]
fn rejected_with_proof_failed() {
    golden(
        "rejected",
        &rejected_with_proof_failed_state(),
        concat!(
            "02000000000000000000000000000000000000000000000000000000000000000001060c6e6f6465",
            "2073616964206e6f0000000001030c00000000",
        ),
    );
}

fn conflicted_by_ids_and_text_state() -> State {
    let h = TestHeaders::default();
    let mut s = State::new(hash(1));
    step(
        &mut s,
        &h,
        Input::Evidence(Evidence::Verdict(NodeVerdict::Conflicted {
            competitors: vec![hash(8), "Not-An-Id".into()],
        })),
    );
    assert!(matches!(s.word(), Word::Conflicted { .. }));
    s
}

/// A node's `conflicted` verdict puts its competitors on the record with no
/// proof and keeps the word the conflict began from (`Tracker.onVerdict`,
/// for #47): after the re-ask, no instance (`00`), a record of two (`02`:
/// the id of `hash(8)`, then "Not-An-Id" as text, each with no length, no
/// proof and no mark, `000000`), the prior word `unknown` (`0100`) and no
/// measured length (`00`). Before #47 the record and the prior word were
/// held empty, and the bytes ended `000000000000000000`.
#[test]
fn conflicted_by_ids_and_text() {
    golden(
        "conflicted",
        &conflicted_by_ids_and_text_state(),
        concat!(
            "02000000000000000000000000000000000000000000000000000000000000000001070200000000",
            "000000000000000000000000000000000000000000000000000000000801094e6f742d416e2d4964",
            "0000000000000200000000000000000000000000000000000000000000000000000000000000000800",
            "000001094e6f742d416e2d4964000000010000",
        ),
    );
}

fn abandoned_state() -> State {
    let h = TestHeaders::default();
    let mut s = State::new(hash(1));
    step(&mut s, &h, Input::Host(HostAction::Build));
    step(&mut s, &h, Input::Host(HostAction::Abandon));
    assert_eq!(s.word(), &Word::Abandoned);
    s
}

#[test]
fn abandoned() {
    golden(
        "abandoned",
        &abandoned_state(),
        "0200000000000000000000000000000000000000000000000000000000000000000108000000000000000000",
    );
}

/// The bytes of `twin`, a state born from the same txid without its bytes
/// and stepped alike, with its length, before the two closing fields, set to `len`: a
/// measured state writes its measure and nothing else differently, since a
/// record's proof carries no length of its own.
fn twin_with_len(twin: &State, len: &str) -> String {
    let bytes = hex(&twin.to_compact());
    assert!(bytes.ends_with("000000"));
    format!("{}{len}0000", &bytes[..bytes.len() - 6])
}

fn measured_unknown_state() -> State {
    let s = State::measured(&tx_bytes(7, 191));
    assert_eq!(s.tx_len(), Some(191));
    s
}

/// A state born from 191 bytes (GHSA-jjhc-7hvh-c3hm, BRC-237): the length
/// field `01bf01`, `1` and the varint of 191.
#[test]
fn measured_unknown() {
    let s = measured_unknown_state();
    golden("measured unknown", &s, "0200b6e3a84fc06807f96d27157287a75224f798e2f6794a1d30c87e89831119c10900000000000000000001bf01");
    assert_eq!(
        hex(&s.to_compact()),
        twin_with_len(&State::new(s.txid()), "01bf01")
    );
}

fn measured_at_64_state() -> State {
    let h = TestHeaders::default();
    let mut s = State::measured(&tx_bytes(7, 64));
    step(&mut s, &h, Input::Host(HostAction::Build));
    assert_eq!(s.tx_len(), Some(AMBIGUOUS_TX_LEN));
    assert_eq!(s.word(), &Word::Built);
    s
}

/// A state born from 64 bytes and built: it holds no proof, and its length
/// field `0140` is read back (a length of 64 is refused only beside a stored
/// proof).
#[test]
fn measured_at_64() {
    let s = measured_at_64_state();
    golden("measured at 64", &s, "02007f6b1704291f5737873289b74532e49ee69189da7be08ef24ea46c8e777698b70100000000000000000140");
    let mut twin = State::new(s.txid());
    step(
        &mut twin,
        &TestHeaders::default(),
        Input::Host(HostAction::Build),
    );
    assert_eq!(hex(&s.to_compact()), twin_with_len(&twin, "0140"));
}

/// A state born from its txid and mined by a proof built from its 191
/// bytes, which measures it; and its twin, born alike and mined by the same
/// path on a stated length, which does not.
fn mined_measured_by_its_proof_states() -> (State, State) {
    let raw = tx_bytes(7, 191);
    let txid = txid_of(&raw);
    let p = proof_of(&raw, 10, 2);
    let mut h = TestHeaders::default();
    h.insert(&p, 10);
    let mut s = State::new(&txid);
    step(&mut s, &h, Input::Evidence(Evidence::Proof(p)));
    assert_eq!(s.tx_len(), Some(191));
    mined(&s, 10);
    let mut twin = State::new(&txid);
    step(
        &mut twin,
        &h,
        Input::Evidence(Evidence::Proof(proof(&txid, 10, 2))),
    );
    assert_eq!(twin.tx_len(), None);
    (s, twin)
}

/// The measure written by the proof door, and the record beside it, which
/// carries no length: the bytes are the stated twin's but for the last field.
#[test]
fn mined_measured_by_its_proof() {
    let (s, twin) = mined_measured_by_its_proof_states();
    golden(
        "mined measured by its proof",
        &s,
        concat!(
            "0200b6e3a84fc06807f96d27157287a75224f798e2f6794a1d30c87e89831119c109040100b6e3a8",
            "4fc06807f96d27157287a75224f798e2f6794a1d30c87e89831119c1090a0102000600b6e3a84fc0",
            "6807f96d27157287a75224f798e2f6794a1d30c87e89831119c10901040000000000000000000000",
            "00000000000000000000000000000000000000000002000000000000000000000000000000000000",
            "00000000000000000000000000000a00521ffa4666f49e7dec12f90a7fc7070c7bbf044a2ef556f4",
            "92c5e396bc3f71b500521ffa4666f49e7dec12f90a7fc7070c7bbf044a2ef556f492c5e396bc3f71",
            "b5010000000000000001bf01",
        ),
    );
    assert_eq!(hex(&s.to_compact()), twin_with_len(&twin, "01bf01"));
    let restored = State::from_compact(&s.to_compact()).unwrap();
    assert_eq!(restored.tx_len(), Some(191));
    assert_eq!(restored.evidence(), s.evidence());
}

/// The ten states of record with the version 1 bytes each wrote up to and
/// including 0.9.0-beta.10, verbatim. They are the reader's record and never move: a
/// version 1 row a host stored still restores.
type Record = (&'static str, fn() -> State, &'static str);
const VERSION_1: [Record; 10] = [
    (
        "unknown",
        unknown_and_no_reask_state,
        "01000000000000000000000000000000000000000000000000000000000000000001000000000000",
    ),
    (
        "built",
        built_with_spend_state,
        concat!(
            "01000000000000000000000000000000000000000000000000000000000000000001010000000001",
            "06",
        ),
    ),
    (
        "announced",
        announced_with_age_state,
        concat!(
            "01000000000000000000000000000000000000000000000000000000000000000001020000011073",
            "7475622062726f6164636173746572000a00010a0105",
        ),
    ),
    (
        "seen",
        seen_with_every_hint_and_a_hint_reask_state,
        concat!(
            "01000000000000000000000000000000000000000000000000000000000000000001030000130763",
            "6f75726965720809636f75726965722d62ac02010f5345454e5f4f4e5f4e4554574f524b00000005",
            "6172632d3707cf010107554e4b4e4f574e000000056172632d3606ce0101165345454e5f494e5f4f",
            "525048414e5f4d454d504f4f4c000000056172632d35050100000000000000000000000000000000",
            "0000000000000000000000000000000007cd010116444f55424c455f5350454e445f415454454d50",
            "54454400000100000000000000000000000000000000000000000000000000000000000000000705",
            "6172632d34040a62616420736372697074cc01010852454a454354454400010a6261642073637269",
            "707400056172632d3303cb0101144d494e45445f494e5f5354414c455f424c4f434b018307000005",
            "6172632d32028407ca0101054d494e45440184070000056172632d3101c901010f5345454e5f4f4e",
            "5f4e4554574f524b0001046e6f746500056172632d3000c801011341434345505445445f42595f4e",
            "4554574f524b00000007706c61696e2d390809636f75726965722d616d0007706c61696e2d38076c",
            "0007706c61696e2d37066b0007706c61696e2d3605006a0007706c61696e2d350502000000000000",
            "00000000000000000000000000000000000000000000000000000701096e6f742d616e2d69646900",
            "07706c61696e2d3404047220c3a9680007706c61696e2d3303670007706c61696e2d320284076600",
            "07706c61696e2d3101650007706c61696e2d3000640001ac020102056172632d3707cf010107554e",
            "4b4e4f574e000000",
        ),
    ),
    (
        "mined",
        mined_with_recheck_state,
        concat!(
            "01000000000000000000000000000000000000000000000000000000000000000001040100000000",
            "00000000000000000000000000000000000000000000000000000000010a01020006000000000000",
            "00000000000000000000000000000000000000000000000000000101040000000000000000000000",
            "00000000000000000000000000000000000000000002000000000000000000000000000000000000",
            "00000000000000000000000000000a00ff8f6e7ac7aa0bfc98af8be24ed6ae1ab243f64aaa065366",
            "b2215e697fddb64b00ff8f6e7ac7aa0bfc98af8be24ed6ae1ab243f64aaa065366b2215e697fddb6",
            "4b010000000104",
        ),
    ),
    (
        "fork",
        mined_suspect_with_fork_state,
        concat!(
            "01000000000000000000000000000000000000000000000000000000000000000001040100000000",
            "00000000000000000000000000000000000000000000000000000000010a01020006000000000000",
            "00000000000000000000000000000000000000000000000000000101040000000000000000000000",
            "00000000000000000000000000000000000000000002000000000000000000000000000000000000",
            "00000000000000000000000000000a00ff8f6e7ac7aa0bfc98af8be24ed6ae1ab243f64aaa065366",
            "b2215e697fddb64b00ff8f6e7ac7aa0bfc98af8be24ed6ae1ab243f64aaa065366b2215e697fddb6",
            "4b01010000010109",
        ),
    ),
    (
        "stale",
        stale_with_reorg_state,
        concat!(
            "01000000000000000000000000000000000000000000000000000000000000000001050100000000",
            "00000000000000000000000000000000000000000000000000000000010a01020006000000000000",
            "00000000000000000000000000000000000000000000000000000101040000000000000000000000",
            "00000000000000000000000000000000000000000002000000000000000000000000000000000000",
            "00000000000000000000000000000a00ff8f6e7ac7aa0bfc98af8be24ed6ae1ab243f64aaa065366",
            "b2215e697fddb64b00ff8f6e7ac7aa0bfc98af8be24ed6ae1ab243f64aaa065366b2215e697fddb6",
            "4b0100000001000a",
        ),
    ),
    (
        "rejected",
        rejected_with_proof_failed_state,
        concat!(
            "01000000000000000000000000000000000000000000000000000000000000000001060c6e6f6465",
            "2073616964206e6f0000000001030c",
        ),
    ),
    (
        "conflicted",
        conflicted_by_ids_and_text_state,
        concat!(
            "01000000000000000000000000000000000000000000000000000000000000000001070200000000",
            "000000000000000000000000000000000000000000000000000000000801094e6f742d416e2d4964",
            "0000000000",
        ),
    ),
    (
        "abandoned",
        abandoned_state,
        "01000000000000000000000000000000000000000000000000000000000000000001080000000000",
    ),
];

/// The relation of the two versions on a state with no instance, no
/// competitor, no prior word and no measured length: version 2's bytes are
/// version 1's with the opening byte `02` and four bytes `00000000` after the
/// re-ask.
fn version_2_of(version_1: &str) -> String {
    assert!(version_1.starts_with("01"));
    format!("02{}00000000", &version_1[2..])
}

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}

#[test]
fn version_1_bytes_still_restore() {
    for (name, build, v1) in VERSION_1 {
        let built = build();
        let restored = State::from_compact(&unhex(v1)).unwrap();
        if matches!(built.word(), Word::Mined(_)) {
            // `State::from_compact`'s rule: a restored mined word is suspect
            // with its recheck due; every other field is the built state's.
            assert_eq!(restored.word(), built.word(), "{name}");
            assert_eq!(restored.evidence(), built.evidence(), "{name}");
            assert!(restored.suspect(), "{name}");
            assert_eq!(
                restored.reask(),
                built.reask().or(Some(&Reask::Recheck)),
                "{name}"
            );
            assert_eq!(restored.hints(), built.hints(), "{name}");
            assert_eq!(restored.last_hint_at(), built.last_hint_at(), "{name}");
            assert_eq!(restored.txid(), built.txid(), "{name}");
        } else if matches!(built.word(), Word::Conflicted { .. }) {
            // A version 1 row restores with an empty record and no prior
            // word; the state a verdict builds since #47 holds both.
            assert_eq!(restored.word(), built.word(), "{name}");
            assert_eq!(restored.evidence(), built.evidence(), "{name}");
            assert_eq!(restored.hints(), built.hints(), "{name}");
            assert_eq!(restored.reask(), built.reask(), "{name}");
            assert_eq!(restored.suspect(), built.suspect(), "{name}");
            assert_eq!(restored.txid(), built.txid(), "{name}");
            assert_eq!(built.rivals().len(), 2, "{name}");
            assert_eq!(built.prior(), Some(&Word::Unknown), "{name}");
        } else {
            assert_eq!(restored, built, "{name}");
        }
        assert!(restored.handed_to().is_empty(), "{name}");
        assert!(restored.rivals().is_empty(), "{name}");
        assert_eq!(restored.prior(), None, "{name}");
    }
}

#[test]
fn version_2_is_version_1_with_four_empty_fields() {
    for (name, build, v1) in VERSION_1 {
        let built = build();
        // The conflicted state of record holds a record since #47
        // (`conflicted_by_ids_and_text`); its version 1 row holds none.
        if !matches!(built.word(), Word::Conflicted { .. }) {
            let written = version_4_of(&version_2_of(v1));
            assert_eq!(hex(&built.to_compact()), written, "{name}");
        }
        let from_1 = State::from_compact(&unhex(v1)).unwrap();
        let from_2 = State::from_compact(&unhex(&version_2_of(v1))).unwrap();
        assert_eq!(from_2, from_1, "{name}");
        if !matches!(built.word(), Word::Mined(_)) {
            // A version 1 row re-encoded writes the relation.
            let written = version_4_of(&version_2_of(v1));
            assert_eq!(hex(&from_1.to_compact()), written, "{name}");
        }
    }
}

// ---------------------------------------------------------------------------
// The word `handed` (for #56)
// ---------------------------------------------------------------------------

/// The opening of every `handed` golden: version `02`, the txid `hash(1)` in
/// its raw form (`00` and 32 bytes).
fn opening() -> String {
    format!("0200{}", hash(1))
}

fn hand_over(instance: &str, at: u64) -> Input {
    Input::Host(HostAction::HandOver {
        instance: instance.into(),
        at,
    })
}

fn handed_to_one_with_reannounce_state() -> State {
    let h = TestHeaders::default();
    let mut s = State::new(hash(1));
    step(&mut s, &h, hand_over("arc", 5));
    // The age threshold is 60: the oldest hand-over at 5 is due at 65.
    step(&mut s, &h, Input::Host(HostAction::Tick(65)));
    assert_eq!(s.word(), &Word::Handed);
    assert_eq!(s.reask(), Some(&Reask::Reannounce));
    s
}

/// A `handed` word with one instance and the re-announce due: word tag `09`,
/// no evidence, not suspect, no hint, no last hint time, the re-ask `01 07`,
/// one instance (`03` "arc", at `05`), no competitor, no prior word, no
/// measured length.
#[test]
fn handed_to_one_with_reannounce() {
    golden(
        "handed to one with reannounce",
        &handed_to_one_with_reannounce_state(),
        &format!("{}09000000000107010361726305000000", opening()),
    );
}

fn handed_to_two_one_renewed_state() -> State {
    let h = TestHeaders::default();
    let mut s = State::new(hash(1));
    step(&mut s, &h, hand_over("arc", 5));
    step(&mut s, &h, hand_over("taal", 6));
    step(&mut s, &h, hand_over("arc", 9));
    assert_eq!(
        s.handed_to(),
        &[HandedTo::new("arc", 9), HandedTo::new("taal", 6)]
    );
    s
}

/// Two instances, the earlier renewed in its place: "arc" at `09`, then
/// "taal" (`04 7461616c`) at `06`; no re-ask.
#[test]
fn handed_to_two_one_renewed() {
    golden(
        "handed to two, one renewed",
        &handed_to_two_one_renewed_state(),
        &format!("{}090000000000020361726309047461616c06000000", opening()),
    );
}

fn built_after_discharge_state() -> State {
    let h = TestHeaders::default();
    let mut s = State::new(hash(1));
    step(&mut s, &h, hand_over("arc", 5));
    step(
        &mut s,
        &h,
        Input::Host(HostAction::Discharge {
            instance: "arc".into(),
        }),
    );
    assert_eq!(s.word(), &Word::Built);
    s
}

/// A discharge leaves no trace: the bytes are `built_with_spend`'s state's
/// without its re-ask, a state that was only ever built.
#[test]
fn built_after_discharge() {
    let s = built_after_discharge_state();
    golden(
        "built after discharge",
        &s,
        &format!("{}01000000000000000000", opening()),
    );
    let mut built = State::new(hash(1));
    step(
        &mut built,
        &TestHeaders::default(),
        Input::Host(HostAction::Build),
    );
    assert_eq!(s.to_compact(), built.to_compact());
    assert_eq!(s, built);
}

fn refused(name: &str, bytes: &str, why: CompactError) {
    assert_eq!(State::from_compact(&unhex(bytes)), Err(why), "{name}");
}

/// #56's refusals, each spelled as bytes beside the golden it departs from:
/// each byte string the encoder never writes, the length's byte at its end.
#[test]
fn handed_refusals() {
    let malformed = CompactError::Malformed;
    let one = hex(&handed_to_one_with_reannounce_state().to_compact());
    let two = hex(&handed_to_two_one_renewed_state().to_compact());
    let o = opening();
    assert_eq!(
        one,
        version_4_of(&format!("{o}09000000000107010361726305000000"))
    );
    // Under version 1, word tag 9 and re-ask tag 7 do not exist.
    let v1 = format!("01{}", &o[2..]);
    refused(
        "version 1, word tag 9",
        &format!("{v1}090000000000"),
        malformed("word tag"),
    );
    refused(
        "version 1, re-ask tag 7",
        &format!("{v1}00000000000107"),
        malformed("re-ask tag"),
    );
    // Nor re-ask tag 8, which version 2 reads since #47.
    refused(
        "version 1, re-ask tag 8",
        &format!("{v1}0000000000010800"),
        malformed("re-ask tag"),
    );
    // A handed word with no instance.
    refused(
        "handed with no instance",
        &format!("{o}0900000000010700000000"),
        malformed("handed word with no instance"),
    );
    // An instance named twice: "arc" at 9, then "arc" at 6.
    assert!(two.contains("047461616c06"));
    refused(
        "an instance named twice",
        &two.replace("047461616c06", "0361726306"),
        malformed("instance named twice"),
    );
    // Instances beside a word that holds none: the one instance under every
    // other word tag that carries no payload, and under `rejected` with an
    // empty reason.
    for tag in ["00", "01", "02", "03", "05", "08", "0600"] {
        refused(
            &format!("an instance beside word tag {tag}"),
            &format!("{o}{tag}000000000107010361726305000000"),
            malformed("instances beside a word that holds none"),
        );
    }
    // The record of competitors and the prior word hold values since #47:
    // their refusals are `tests/compact.rs`'s
    // `the_record_and_the_prior_word_refusals`.
    // The length's byte is version 2's last: without it the bytes end inside a field.
    refused(
        "no length field",
        &format!("{o}090000000001070103617263050000"),
        CompactError::Truncated,
    );
}

/// One instance written into each of the ten states of record (each of them
/// holds none) is refused beside every word, `conflicted` among them, whose
/// version 1 row holds no prior word. Beside `conflicted` whose prior word
/// is `handed` (`0109`) the instance is the list kept for its return, and
/// there it restores (for #47).
#[test]
fn an_instance_beside_each_word_of_record() {
    for (name, _, v1) in VERSION_1 {
        // The instance after the re-ask, then no competitor, no prior word
        // and no length.
        let with = format!("02{}010361726305000000", &v1[2..]);
        refused(
            name,
            &with,
            CompactError::Malformed("instances beside a word that holds none"),
        );
        if v1[66..].starts_with("07") {
            let handed = format!("02{}01036172630500010900", &v1[2..]);
            let restored = State::from_compact(&unhex(&handed)).unwrap();
            assert_eq!(restored.handed_to(), &[HandedTo::new("arc", 5)], "{name}");
            assert_eq!(restored.prior(), Some(&Word::Handed), "{name}");
            assert_eq!(hex(&restored.to_compact()), version_4_of(&handed), "{name}");
        }
    }
}

// ---------------------------------------------------------------------------
// A version 1 `conflicted` row under the door (for #47): the row the
// published 0.9.0-beta.10 writes holds the word's list and no record.
// ---------------------------------------------------------------------------

/// The version 1 row of `conflicted` of record, as a published release wrote
/// it: the word on `hash(8)` and "Not-An-Id", no record, no prior word.
fn version_1_conflicted() -> (State, Vec<String>) {
    let (_, _, v1) = VERSION_1
        .iter()
        .find(|(name, _, _)| *name == "conflicted")
        .unwrap();
    let restored = State::from_compact(&unhex(v1)).unwrap();
    assert!(restored.rivals().is_empty());
    assert_eq!(restored.prior(), None);
    let listed = vec![hash(8), "Not-An-Id".to_owned()];
    assert_eq!(
        restored.word(),
        &Word::Conflicted {
            competitors: listed.clone()
        }
    );
    (restored, listed)
}

/// Z, a checked competitor at 9; headers that carry its root (`hz`) and the
/// same height with its root moved (`gone`).
fn z_and_its_headers() -> (Proof, TestHeaders, TestHeaders) {
    let z = competitor(3, 9, 3);
    let mut hz = TestHeaders::default();
    hz.insert(&z, 9);
    let mut gone = hz.clone();
    gone.move_root(9, 300);
    gone.tip = 10;
    (z, hz, gone)
}

/// The reader's row. A restored version 1 `conflicted` row, the door on, a
/// checked competitor Z joins and a reorg then removes Z's root. The word's
/// competitors from the published row are put on the record as named when Z
/// joins, so they stand: the word stays `conflicted` on them (Z, gone, leaves
/// the word's list and stays on the record marked), and no
/// `Reask::CompetitorGone` is scheduled. Before the cure the record held Z
/// alone and the word returned to `unknown` with `CompetitorGone`.
#[test]
fn a_version_1_conflicted_row_keeps_its_competitors_under_the_door() {
    let (mut s, listed) = version_1_conflicted();
    let (z, hz, gone) = z_and_its_headers();
    let door = params().with_doors(true);
    s.step(&door, &hz, Input::Evidence(Evidence::Competitor(z.clone())))
        .unwrap();
    let mut joined = vec![z.txid().to_owned()];
    joined.extend(listed.iter().cloned());
    assert_eq!(
        s.word(),
        &Word::Conflicted {
            competitors: joined.clone()
        }
    );
    let ids: Vec<&str> = s.rivals().iter().map(Competitor::txid).collect();
    assert_eq!(ids, joined);
    let proofs: Vec<bool> = s.rivals().iter().map(|r| r.checked().is_some()).collect();
    assert_eq!(proofs, [true, false, false]);
    assert_eq!(s.prior(), None);
    assert_eq!(s.step(&door, &gone, chain_reorg(9)), Ok(()));
    assert_eq!(
        s.word(),
        &Word::Conflicted {
            competitors: listed.clone()
        }
    );
    let marks: Vec<bool> = s.rivals().iter().map(Competitor::gone).collect();
    assert_eq!(marks, [true, false, false]);
    assert_eq!(s.reask(), None);
    assert!(!s.suspect());
    // Nothing the door reads moves it again: the published row's
    // competitors are named, and a named competitor has no root to lose.
    let held = s.clone();
    for input in [
        chain_reorg(0),
        Input::Evidence(Evidence::Recheck),
        Input::Evidence(Evidence::Chain(tip(11, 11))),
    ] {
        s.step(&door, &gone, input).unwrap();
    }
    assert_eq!(s.word(), held.word());
    assert!(!matches!(s.reask(), Some(Reask::CompetitorGone { .. })));
    // The record restores whole from the bytes it writes.
    assert_eq!(State::from_compact(&s.to_compact()).unwrap(), s);
}

/// The same row with the door off: the latch leaves the joined word whole
/// under the reorg, as before the cure.
#[test]
fn a_version_1_conflicted_row_is_latched_with_the_door_off() {
    let (mut s, listed) = version_1_conflicted();
    let (z, hz, gone) = z_and_its_headers();
    s.step(
        &params(),
        &hz,
        Input::Evidence(Evidence::Competitor(z.clone())),
    )
    .unwrap();
    let mut joined = vec![z.txid().to_owned()];
    joined.extend(listed);
    assert_eq!(
        s.word(),
        &Word::Conflicted {
            competitors: joined
        }
    );
    let before = s.clone();
    assert_eq!(s.step(&params(), &gone, chain_reorg(9)), Ok(()));
    assert_eq!(s, before);
}

/// A version 1 `conflicted` row that no competitor joins is never touched:
/// the door on, a reorg, a recheck and a tip leave it as it was restored, its
/// record empty, and it writes back whole (the version 1 row with the
/// opening byte `04` and six empty fields after the re-ask).
#[test]
fn a_version_1_conflicted_row_nothing_joins_never_leaves_and_writes_back_whole() {
    let (restored, _) = version_1_conflicted();
    let written = concat!(
        "04000000000000000000000000000000000000000000000000000000000000000001070200000000",
        "000000000000000000000000000000000000000000000000000000000801094e6f742d416e2d4964",
        "0000000000000000000000",
    );
    assert_eq!(hex(&restored.to_compact()), written);
    let (_, _, gone) = z_and_its_headers();
    let door = params().with_doors(true);
    let mut s = restored.clone();
    for input in [
        chain_reorg(0),
        chain_reorg(9),
        Input::Evidence(Evidence::Recheck),
        Input::Evidence(Evidence::Chain(tip(11, 11))),
    ] {
        assert_eq!(s.step(&door, &gone, input), Ok(()));
    }
    assert_eq!(s, restored);
    assert!(s.rivals().is_empty());
    assert_eq!(hex(&s.to_compact()), written);
}

fn chain_reorg(height: u32) -> Input {
    Input::Evidence(Evidence::Chain(reorg(height)))
}

// ---------------------------------------------------------------------------
// The record of a conflict and the door (for #47)
// ---------------------------------------------------------------------------

/// The competitor of the record goldens: `tx_bytes(2, 191)`, its proof at
/// height 10 built from those bytes (sibling `hash(3)`), its header block
/// `hash(10)`.
fn competitor_x() -> (Proof, TestHeaders) {
    let p = competitor(2, 10, 3);
    let mut h = TestHeaders::default();
    h.insert(&p, 10);
    (p, h)
}

fn conflicted_with_a_checked_competitor_state() -> State {
    let (p, h) = competitor_x();
    let mut s = State::new(hash(1));
    step(&mut s, &h, Input::Host(HostAction::Build));
    step(
        &mut s,
        &h,
        Input::Hint(Hint::new("arc", HintStatus::Accepted, 2)),
    );
    step(&mut s, &h, Input::Evidence(Evidence::Competitor(p)));
    assert_eq!(s.prior(), Some(&Word::Announced));
    assert_eq!(s.rivals()[0].tx_len(), Some(191));
    s
}

fn conflicted_from_handed_state() -> State {
    let (p, h) = competitor_x();
    // The tracked transaction measured at 65 bytes: the state's field is its
    // own, and the competitor's length beside it is the competitor's.
    let mut s = State::measured(&tx_bytes(1, 65));
    step(&mut s, &h, hand_over("arc", 5));
    step(&mut s, &h, Input::Evidence(Evidence::Competitor(p)));
    assert_eq!(s.prior(), Some(&Word::Handed));
    assert_eq!(s.handed_to(), &[HandedTo::new("arc", 5)]);
    assert_eq!((s.tx_len(), s.rivals()[0].tx_len()), (Some(65), Some(191)));
    s
}

fn conflicted_named_by_a_node_state() -> State {
    let (p, h) = competitor_x();
    let mut s = State::new(hash(1));
    step(&mut s, &h, Input::Host(HostAction::Build));
    step(
        &mut s,
        &h,
        Input::Evidence(Evidence::Verdict(NodeVerdict::Conflicted {
            competitors: vec![p.txid().to_owned()],
        })),
    );
    assert_eq!(s.rivals()[0].checked(), None);
    assert_eq!(s.rivals()[0].tx_len(), None);
    s
}

fn returned_with_the_record_marked_state() -> State {
    let mut s = conflicted_with_a_checked_competitor_state();
    let (_, mut h) = competitor_x();
    h.move_root(10, 510);
    let door = params().with_doors(true);
    s.step(&door, &h, Input::Evidence(Evidence::Chain(reorg(10))))
        .unwrap();
    assert_eq!(s.word(), &Word::Announced);
    assert!(s.rivals()[0].gone());
    assert!(matches!(s.reask(), Some(Reask::CompetitorGone { .. })));
    s
}

/// The id of the competitor `tx_bytes(2, 191)` (`00` and its txid).
const X: &str = "0026799f2d2e3c4eff3897459139bc0a02649d75829e7d06be2498fa921604ff09";
/// The id of the root of its proof at 10, the same in its header.
const ROOT: &str = "00f0a67227cc922b25030f8d686492b9eadb5417a867a8c503d1754f1f33d057c7";

/// The competitor's checked proof as the record writes it: its txid; its
/// path (height `0a`, one level of two leaves: offset `00` flags `06` and
/// its txid, offset `01` flags `04` and `hash(3)`); its header's hash
/// (`hash(10)`) and root; its root; its depth `01`.
fn x_checked() -> String {
    [
        X,
        "0a0102",
        "0006",
        X,
        "0104",
        &format!("00{}", hash(3)),
        &format!("00{}", hash(10)),
        ROOT,
        ROOT,
        "01",
    ]
    .concat()
}

/// One competitor on the record: its id, its length (`len`: `00` none, or
/// `01` and a varint), its checked proof (`00` none, or `01` and the proof)
/// and its mark.
fn entry(id: &str, len: &str, checked: Option<&str>, gone: &str) -> String {
    let checked = checked.map_or("00".to_owned(), |c| format!("01{c}"));
    [id, len, &checked, gone].concat()
}

/// The hint "arc" accepted at 2 (`03 617263`, tag `00`, at `02`, no
/// verdict), alone on the list, and its time as the last hint's (`01 02`).
const ARC_ACCEPTED_AT_2: &str = "01036172630002000102";

fn conflicted_with_a_checked_competitor_bytes(len: &str, prior: &str) -> String {
    [
        &opening(),
        &format!("0701{X}"),
        "0000",
        ARC_ACCEPTED_AT_2,
        "00",
        "00",
        "01",
        &entry(X, len, Some(&x_checked()), "00"),
        prior,
        "00",
    ]
    .concat()
}

/// A competitor's proof from its bytes on an `announced` word: word tag `07`
/// with the competitor's id; no evidence, not suspect; the hint and its time;
/// no re-ask, no instance; a record of one (`01`): the competitor's id, its
/// own length 191 (`01 bf01`), its checked proof, standing (`00`); the prior
/// word `announced` (`01 02`); and the tracked transaction's own length
/// field, unmeasured (`00`).
#[test]
fn conflicted_with_a_checked_competitor() {
    golden(
        "conflicted with a checked competitor",
        &conflicted_with_a_checked_competitor_state(),
        &conflicted_with_a_checked_competitor_bytes("01bf01", "0102"),
    );
}

fn conflicted_from_handed_bytes(instances: &str) -> String {
    [
        "0200a52356b689764778ad032561f508391e10c09db85ba9a9c382073c69f9638cb5",
        &format!("0701{X}"),
        "0000",
        "0000",
        "00",
        instances,
        "01",
        &entry(X, "01bf01", Some(&x_checked()), "00"),
        "0109",
        "0141",
    ]
    .concat()
}

/// A `handed` word joined by a competitor: the instance "arc" at `05` kept
/// for the return; the prior word `handed` (`01 09`); and two lengths that
/// are not one: the competitor's 191 on the record (`01 bf01`) and the
/// tracked transaction's own 65 in the last field (`01 41`).
#[test]
fn conflicted_from_handed() {
    golden(
        "conflicted from handed",
        &conflicted_from_handed_state(),
        &conflicted_from_handed_bytes("010361726305"),
    );
}

fn conflicted_named_by_a_node_bytes(record: &str) -> String {
    [
        &opening(),
        &format!("0701{X}"),
        "0000000000",
        "00",
        "01",
        record,
        "0101",
        "00",
    ]
    .concat()
}

/// A node's verdict names the competitor: on the record with no length
/// (`00`), no proof (`00`), standing (`00`); the prior word `built`
/// (`01 01`).
#[test]
fn conflicted_named_by_a_node() {
    golden(
        "conflicted named by a node",
        &conflicted_named_by_a_node_state(),
        &conflicted_named_by_a_node_bytes(&entry(X, "00", None, "00")),
    );
}

/// The return's bytes, whose clock is `clock`: a return empties it (`00`);
/// an earlier release kept the clock of the word before the conflict (`0102`).
fn returned_bytes(clock: &str) -> String {
    let hint = ARC_ACCEPTED_AT_2.strip_suffix("0102").unwrap();
    [
        &opening(),
        "02",
        "0000",
        hint,
        clock,
        &format!("010801{X}"),
        "00",
        "01",
        &entry(X, "01bf01", Some(&x_checked()), "01"),
        "0102",
        "00",
    ]
    .concat()
}

/// The return through the door: word `announced` (`02`); the hint kept; the
/// clock empty; the re-ask `competitor gone` (`01 08`) naming the word's one
/// competitor; the record kept with its competitor marked gone (`01`), its
/// length and its proof as they were; the prior word kept (`01 02`).
#[test]
fn returned_with_the_record_marked() {
    let s = returned_with_the_record_marked_state();
    assert_eq!(s.last_hint_at(), None);
    golden("returned with the record marked", &s, &returned_bytes("00"));
}

/// The same return as 0.9.0 stored it, its clock at 2 kept through the
/// conflict: under version 2 and 3 it loads as the return this release makes,
/// with no clock. So the replacement is refused until a tick has started the
/// clock and one threshold (60) has passed, and that tick leaves the pending
/// `competitor gone` where it stands.
#[test]
fn a_return_stored_by_an_earlier_release_waits_from_its_first_tick() {
    let (p, h) = (params(), TestHeaders::default());
    let tick = |s: &mut State, now| step(s, &h, Input::Host(HostAction::Tick(now)));
    let returned = returned_with_the_record_marked_state();
    let old_clock = returned_bytes("0102");
    // The same row with the word `seen` (`03`), which a later hint left.
    let seen = old_clock.replacen(&format!("{}02", opening()), &format!("{}03", opening()), 1);
    assert_ne!(seen, old_clock);
    for row in [&old_clock, &seen] {
        for row in [row.clone(), version_3_of(row)] {
            let mut s = State::from_compact(&unhex(&row)).unwrap();
            assert!(!s.replacement_allowed(&p, 100), "{row}");
            assert_eq!(s.last_hint_at(), None, "{row}");
            assert_eq!(s.reask(), returned.reask(), "{row}");
            assert_eq!(s.rivals(), returned.rivals(), "{row}");
            tick(&mut s, 100);
            assert_eq!(s.last_hint_at(), Some(100), "{row}");
            assert_eq!(s.reask(), returned.reask(), "{row}");
            assert!(!s.replacement_allowed(&p, 159), "{row}");
            // A `seen` that no hint un-said is refused at every moment.
            let announced = s.word() == &Word::Announced;
            assert_eq!(s.replacement_allowed(&p, 160), announced, "{row}");
            tick(&mut s, 159);
            assert_eq!(s.reask(), returned.reask(), "{row}");
        }
    }
    let loaded = State::from_compact(&unhex(&version_3_of(&old_clock))).unwrap();
    assert_eq!(loaded, returned);
}

/// The same return after a tick of 0.9.0 past the threshold, which wrote `age`
/// over the pending `competitor gone`: its clock is emptied as above, and the
/// `age` the row holds is kept, due at once. The replacement still waits one
/// threshold from the first tick, which leaves the `age` where it stands.
#[test]
fn a_return_stored_with_its_age_keeps_it_and_starts_no_clock() {
    let (p, h) = (params(), TestHeaders::default());
    let gone = format!("010801{X}");
    let v2 = returned_bytes("0102").replacen(&gone, "0105", 1);
    assert!(!v2.contains(&gone));
    for row in [version_3_of(&v2), v2] {
        let mut s = State::from_compact(&unhex(&row)).unwrap();
        assert_eq!(s.word(), &Word::Announced, "{row}");
        assert_eq!(s.last_hint_at(), None, "{row}");
        assert_eq!(s.reask(), Some(&Reask::Age), "{row}");
        assert!(!s.replacement_allowed(&p, 100), "{row}");
        step(&mut s, &h, Input::Host(HostAction::Tick(100)));
        assert_eq!(s.last_hint_at(), Some(100), "{row}");
        assert_eq!(s.reask(), Some(&Reask::Age), "{row}");
        assert!(!s.replacement_allowed(&p, 159), "{row}");
        assert!(s.replacement_allowed(&p, 160), "{row}");
    }
}

/// What the rule above leaves alone: a clock beside no record, a clock beside
/// a competitor that stands, and a version 4 row, whose clock a tick started
/// after the return.
#[test]
fn a_stored_clock_of_no_return_is_kept() {
    for (name, clock) in [("clock of the last hint", 50), ("age beside conflicted", 1)] {
        let (.., row) = VERSION_3.into_iter().find(|r| r.0 == name).unwrap();
        let s = State::from_compact(&unhex(row)).unwrap();
        assert_eq!(s.last_hint_at(), Some(clock), "{name}");
    }
    let started = version_4_of(&returned_bytes("0102"));
    let s = State::from_compact(&unhex(&started)).unwrap();
    assert_eq!(s.last_hint_at(), Some(2));
    assert_eq!(hex(&s.to_compact()), started);
}

/// #47's refusals, each spelled as bytes beside the golden it departs from.
#[test]
fn record_refusals() {
    let malformed = CompactError::Malformed;
    let z = format!("00{}", txid_of(&tx_bytes(3, 191)));
    let tracked = format!("00{}", hash(1));
    for (name, bytes, why) in [
        (
            "a checked proof with no length",
            conflicted_with_a_checked_competitor_bytes("00", "0102"),
            malformed("competitor's proof with no length"),
        ),
        (
            "a competitor's length of 64",
            conflicted_with_a_checked_competitor_bytes("0140", "0102"),
            CompactError::Evidence(CheckError::AmbiguousLength),
        ),
        (
            "a prior word mined",
            conflicted_with_a_checked_competitor_bytes("01bf01", "0104"),
            malformed("prior word"),
        ),
        (
            "a prior word conflicted",
            conflicted_with_a_checked_competitor_bytes("01bf01", "010700"),
            malformed("prior word"),
        ),
        (
            "a length beside no proof",
            conflicted_named_by_a_node_bytes(&entry(X, "01bf01", None, "00")),
            malformed("named competitor with a length"),
        ),
        (
            "a named competitor marked gone",
            conflicted_named_by_a_node_bytes(&entry(X, "00", None, "01")),
            malformed("named competitor marked gone"),
        ),
        (
            "a competitor that is the tracked transaction",
            conflicted_named_by_a_node_bytes(&entry(&tracked, "00", None, "00")),
            CompactError::Evidence(CheckError::TxidMismatch),
        ),
        (
            "a competitor whose proof is another's",
            conflicted_named_by_a_node_bytes(&entry(&z, "01bf01", Some(&x_checked()), "00")),
            CompactError::Evidence(CheckError::TxidMismatch),
        ),
        (
            "conflicted from handed with no instance",
            conflicted_from_handed_bytes("00"),
            malformed("conflicted from handed with no instance"),
        ),
    ] {
        refused(name, &bytes, why);
    }
    // The record with no prior word is read: a restored version 1 row that a
    // competitor joined is such a state (`a_record_with_no_prior_word_...`).
    let no_prior = conflicted_with_a_checked_competitor_bytes("01bf01", "00");
    let s = State::from_compact(&unhex(&no_prior)).unwrap();
    assert_eq!(s.prior(), None);
    assert_eq!(hex(&s.to_compact()), version_4_of(&no_prior));
}

/// A record with no prior word, written by a run: the published version 1
/// `conflicted` row restored, a competitor's proof joined to it (the row's
/// own competitors named on the record), and its bytes read back whole.
#[test]
fn a_record_with_no_prior_word_is_written_by_a_run_and_restores() {
    let (mut s, _) = version_1_conflicted();
    assert_eq!(s.prior(), None);
    let (p, h) = competitor_x();
    s.step(&params(), &h, Input::Evidence(Evidence::Competitor(p)))
        .unwrap();
    assert!(!s.rivals().is_empty());
    assert_eq!(s.prior(), None);
    let bytes = s.to_compact();
    let restored = State::from_compact(&bytes).unwrap();
    assert_eq!(restored, s);
    assert_eq!(restored.to_compact(), bytes);
}

// ---------------------------------------------------------------------------
// Version 3: the mark `retaken`
// ---------------------------------------------------------------------------

/// A payment built, abandoned and then taken, the doors on.
fn retaken_state() -> State {
    let h = TestHeaders::default();
    let mut s = abandoned_state();
    let taken = Hint::new("arc", HintStatus::Accepted, 2);
    s.step(&params().with_doors(true), &h, Input::Hint(taken))
        .unwrap();
    assert_eq!(s.word(), &Word::Announced);
    assert!(s.retaken());
    s
}

/// Word tag `02`; no evidence, not suspect; the take and its time; no re-ask,
/// no instance, no competitor, no prior word, no measured length; and the
/// mark, `01`, the last byte.
fn retaken_bytes() -> String {
    format!(
        "0300{}020000{ARC_ACCEPTED_AT_2}000000000001",
        "0000000000000000000000000000000000000000000000000000000000000001"
    )
}

#[test]
fn retaken_and_not_retaken_at_version_3() {
    let s = retaken_state();
    let version_4 = |v3: &str| format!("04{}00", &v3[2..]);
    assert_eq!(hex(&s.to_compact()), version_4(&retaken_bytes()));
    let restored = State::from_compact(&unhex(&retaken_bytes())).unwrap();
    assert_eq!(restored, s);
    assert!(restored.retaken());
    // A state never brought back, spelled whole.
    let unknown = concat!(
        "03000000000000000000000000000000000000000000000000000000000000000001",
        "0000000000000000000000",
    );
    assert_eq!(hex(&State::new(hash(1)).to_compact()), version_4(unknown));
    assert_eq!(
        State::from_compact(&unhex(unknown)),
        Ok(State::new(hash(1)))
    );
}

/// The same fields under version 2, which has no mark, restore `false`; the
/// two states differ in the mark alone.
#[test]
fn a_version_2_row_restores_not_retaken() {
    let v3 = retaken_bytes();
    let v2 = format!("02{}", &v3[2..v3.len() - 2]);
    let from_2 = State::from_compact(&unhex(&v2)).unwrap();
    assert!(!from_2.retaken());
    assert_ne!(from_2, retaken_state());
    assert_eq!(hex(&from_2.to_compact()), version_4_of(&v2));
    // Version 2 with the mark's byte is over-long.
    refused(
        "version 2 with a mark",
        &format!("02{}", &v3[2..]),
        CompactError::TrailingBytes,
    );
}

#[test]
fn version_3_refusals() {
    let v3 = retaken_bytes();
    for n in 0..v3.len() / 2 {
        refused("a prefix", &v3[..2 * n], CompactError::Truncated);
    }
    refused("over-long", &format!("{v3}00"), CompactError::TrailingBytes);
    refused(
        "a mark that is no flag",
        &format!("{}02", &v3[..v3.len() - 2]),
        CompactError::Malformed("flag"),
    );
    // A version 3 row under the opening byte of version 4 lacks its last field.
    refused(
        "version 4 without its last field",
        &format!("04{}", &v3[2..]),
        CompactError::Truncated,
    );
}

// ---------------------------------------------------------------------------
// Version 4: the time `unsaid_at`
// ---------------------------------------------------------------------------

/// Seen by "a" at 1 and un-said by its accepted word at 100.
fn unsaid_state() -> State {
    let mut s = State::new(hash(1));
    let h = TestHeaders::default();
    step(&mut s, &h, Input::Host(HostAction::Build));
    step(&mut s, &h, Input::Hint(Hint::new("a", HintStatus::Seen, 1)));
    let taken = Hint::new("a", HintStatus::Accepted, 100);
    step(&mut s, &h, Input::Hint(taken));
    assert_eq!((s.word(), s.unsaid_at()), (&Word::Seen, Some(100)));
    s
}

/// Word tag `03`; no evidence, not suspect; the two hints; the clock at 1; no
/// re-ask, no instance, no competitor, no prior word, no measured length, not
/// retaken; and the un-saying's time, `01 64`, the last field.
const UNSAID: &str = concat!(
    "0400",
    "0000000000000000000000000000000000000000000000000000000000000001",
    "030000",
    "0201610064000161010100",
    "0101",
    "000000000000",
    "0164",
);

#[test]
fn unsaid_at_at_version_4() {
    let s = unsaid_state();
    assert_eq!(hex(&s.to_compact()), UNSAID);
    let restored = State::from_compact(&unhex(UNSAID)).unwrap();
    assert_eq!(restored, s);
    // The same row as version 3, which has no such field, restores none: the
    // `seen` it holds still stands to the replacement's guard.
    let v3 = format!("03{}", &UNSAID[2..UNSAID.len() - 4]);
    let from_3 = State::from_compact(&unhex(&v3)).unwrap();
    assert_eq!(from_3.unsaid_at(), None);
    assert_eq!(from_3.hints(), s.hints());
    assert!(s.replacement_allowed(&params(), 160));
    assert!(!from_3.replacement_allowed(&params(), u64::MAX));
}

#[test]
fn version_4_refusals() {
    for n in 0..UNSAID.len() / 2 {
        refused("a prefix", &UNSAID[..2 * n], CompactError::Truncated);
    }
    let long = format!("{UNSAID}00");
    refused("over-long", &long, CompactError::TrailingBytes);
    let open = &UNSAID[..UNSAID.len() - 4];
    let malformed = CompactError::Malformed;
    refused("no flag", &format!("{open}02"), malformed("flag"));
    refused(
        "a time not in its shortest form",
        &format!("{open}018000"),
        malformed("varint not shortest"),
    );
    refused(
        "a later version",
        &format!("05{}", &UNSAID[2..]),
        CompactError::UnknownVersion(5),
    );
}

// ---------------------------------------------------------------------------
// The rows 0.9.0 wrote
// ---------------------------------------------------------------------------

/// The word's name, the re-ask's and the clock a stored row reads back to.
type Stored = (
    &'static str,
    &'static str,
    Option<&'static str>,
    Option<u64>,
    &'static str,
);

/// Rows the machine of 0.9.0 wrote, version 3, each with what it reads back
/// to: its word and its clock as written, and its re-ask as written but for
/// an `age` beside a word other than `announced` and `seen` and a
/// `reannounce` beside a word other than `handed`, which 0.9.0 left there and
/// a load drops.
const VERSION_3: [Stored; 12] = [
    (
        "age beside announced",
        "announced",
        Some("age"),
        Some(1),
        concat!(
            "0300000000000000000000000000000000000000000000000000000000000000000102000001",
            "03617263000100010101050000000000"
        ),
    ),
    (
        "age beside seen",
        "seen",
        Some("age"),
        Some(1),
        concat!(
            "0300000000000000000000000000000000000000000000000000000000000000000103000001",
            "03617263010100010101050000000000"
        ),
    ),
    (
        "age beside conflicted",
        "conflicted",
        None,
        Some(1),
        concat!(
            "0300000000000000000000000000000000000000000000000000000000000000000107010026",
            "799f2d2e3c4eff3897459139bc0a02649d75829e7d06be2498fa921604ff0900000103617263",
            "0001000101010500010026799f2d2e3c4eff3897459139bc0a02649d75829e7d06be2498fa92",
            "1604ff0901bf01010026799f2d2e3c4eff3897459139bc0a02649d75829e7d06be2498fa9216",
            "04ff0964010200060026799f2d2e3c4eff3897459139bc0a02649d75829e7d06be2498fa9216",
            "04ff090104000000000000000000000000000000000000000000000000000000000000000003",
            "00000000000000000000000000000000000000000000000000000000000000006400f0a67227",
            "cc922b25030f8d686492b9eadb5417a867a8c503d1754f1f33d057c700f0a67227cc922b2503",
            "0f8d686492b9eadb5417a867a8c503d1754f1f33d057c7020001020000"
        ),
    ),
    (
        "age beside rejected",
        "rejected",
        None,
        Some(1),
        concat!(
            "0300000000000000000000000000000000000000000000000000000000000000000106017200",
            "000103617263000100010101050000000000"
        ),
    ),
    (
        "reannounce beside handed",
        "handed",
        Some("reannounce"),
        None,
        concat!(
            "0300000000000000000000000000000000000000000000000000000000000000000109000000",
            "00010701036172630100000000"
        ),
    ),
    (
        "reannounce beside announced",
        "announced",
        None,
        Some(62),
        concat!(
            "0300000000000000000000000000000000000000000000000000000000000000000102000001",
            "03617263003e00013e01070000000000"
        ),
    ),
    (
        "reannounce beside built",
        "built",
        None,
        None,
        concat!(
            "0300000000000000000000000000000000000000000000000000000000000000000101000000",
            "0001070000000000"
        ),
    ),
    (
        "reannounce beside conflicted",
        "conflicted",
        None,
        None,
        concat!(
            "0300000000000000000000000000000000000000000000000000000000000000000107010026",
            "799f2d2e3c4eff3897459139bc0a02649d75829e7d06be2498fa921604ff0900000000010701",
            "0361726301010026799f2d2e3c4eff3897459139bc0a02649d75829e7d06be2498fa921604ff",
            "0901bf01010026799f2d2e3c4eff3897459139bc0a02649d75829e7d06be2498fa921604ff09",
            "64010200060026799f2d2e3c4eff3897459139bc0a02649d75829e7d06be2498fa921604ff09",
            "0104000000000000000000000000000000000000000000000000000000000000000003000000",
            "00000000000000000000000000000000000000000000000000000000006400f0a67227cc922b",
            "25030f8d686492b9eadb5417a867a8c503d1754f1f33d057c700f0a67227cc922b25030f8d68",
            "6492b9eadb5417a867a8c503d1754f1f33d057c7020001090000"
        ),
    ),
    (
        "spend beside announced",
        "announced",
        Some("spend"),
        Some(1),
        concat!(
            "0300000000000000000000000000000000000000000000000000000000000000000102000001",
            "03617263000100010101060000000000"
        ),
    ),
    (
        "clock of the last hint",
        "announced",
        None,
        Some(50),
        concat!(
            "0300000000000000000000000000000000000000000000000000000000000000000102000002",
            "03617263003200036172630001000132000000000000"
        ),
    ),
    (
        "seen then accepted",
        "seen",
        None,
        Some(50),
        concat!(
            "0300000000000000000000000000000000000000000000000000000000000000000103000002",
            "03617263003200036172630101000132000000000000"
        ),
    ),
    (
        "mined",
        "mined",
        Some("recheck"),
        Some(1),
        concat!(
            "0300000000000000000000000000000000000000000000000000000000000000000104010000",
            "0000000000000000000000000000000000000000000000000000000000000165010200060000",
            "0000000000000000000000000000000000000000000000000000000000000101040000000000",
            "0000000000000000000000000000000000000000000000000000000400000000000000000000",
            "00000000000000000000000000000000000000000000650074ef78db138fa73ecc32e19cb05d",
            "52d3e624d9e29dc48fd6b3cc3bc4d6b50ff30074ef78db138fa73ecc32e19cb05d52d3e624d9",
            "e29dc48fd6b3cc3bc4d6b50ff3010001036172630001000101000000000000"
        ),
    ),
];

fn name_of(word: &Word) -> &'static str {
    match word {
        Word::Unknown => "unknown",
        Word::Built => "built",
        Word::Handed => "handed",
        Word::Announced => "announced",
        Word::Seen => "seen",
        Word::Mined(_) => "mined",
        Word::Stale => "stale",
        Word::Rejected { .. } => "rejected",
        Word::Conflicted { .. } => "conflicted",
        Word::Abandoned => "abandoned",
    }
}

#[test]
fn a_row_of_0_9_0_reads_back_to_its_word() {
    for (name, word, reask, clock, row) in VERSION_3 {
        let s = State::from_compact(&unhex(row)).unwrap();
        assert_eq!(name_of(s.word()), word, "{name}");
        assert_eq!(s.reask().map(Reask::label), reask, "{name}");
        assert_eq!(s.last_hint_at(), clock, "{name}");
        // What it writes now reads back equal.
        assert_eq!(State::from_compact(&s.to_compact()), Ok(s), "{name}");
    }
}

/// A re-ask `reorg` that 0.9.0 stored after a reorganization from 100 of a
/// word mined above it holds the fork's height. It is read as it was stored,
/// and written back in the same place.
#[test]
fn a_stored_reorg_reads_the_number_it_holds() {
    // Word `stale` (`05`); no evidence, not suspect, no hint, no clock; the
    // re-ask `reorg` (`01 00`) and its height, 100 (`64`).
    let v2 = format!("{}050000000001006400000000", opening());
    let s = State::from_compact(&unhex(&version_3_of(&v2))).unwrap();
    assert_eq!(s.word(), &Word::Stale);
    assert_eq!(s.reask(), Some(&Reask::Reorg { height: 100 }));
    assert_eq!(hex(&s.to_compact()), version_4_of(&v2));
}

/// The rule on load is the same under every version the reader takes: the two
/// re-asks that post are read and dropped beside a word they are not owed on,
/// and a `mined` row then has its recheck due as any other does.
#[test]
fn a_stored_reask_that_posts_is_dropped_beside_another_word() {
    // The word's tag, the byte after the id in a row of `State::new`.
    let fresh = "00".to_owned() + &hash(1);
    let words = [
        ("00", "unknown"),
        ("01", "built"),
        ("02", "announced"),
        ("03", "seen"),
        ("05", "stale"),
        ("0600", "rejected"),
        ("0700", "conflicted"),
        ("08", "abandoned"),
    ];
    for (version, tail) in [
        ("01", ""),
        ("02", "00000000"),
        ("03", "0000000000"),
        ("04", "000000000000"),
    ] {
        for (tag, word) in words {
            for (reask, label) in [("05", "age"), ("06", "spend"), ("07", "reannounce")] {
                if (version, reask) == ("01", "07") {
                    continue; // Version 1 has no such tag.
                }
                // No evidence, not suspect, no hint, no clock, then the re-ask.
                let row = format!("{version}{fresh}{tag}0000000001{reask}{tail}");
                let s = State::from_compact(&unhex(&row)).unwrap();
                assert_eq!(name_of(s.word()), word, "{row}");
                let kept = match label {
                    "age" => matches!(word, "announced" | "seen"),
                    "reannounce" => false,
                    _ => true,
                };
                let want = kept.then_some(label);
                assert_eq!(s.reask().map(Reask::label), want, "{row}");
            }
        }
    }
    let mined = VERSION_3[11].4;
    assert_eq!(
        name_of(State::from_compact(&unhex(mined)).unwrap().word()),
        "mined"
    );
    assert!(mined.ends_with("000000000000"));
    let with_age = format!("{}01050000000000", &mined[..mined.len() - 12]);
    let s = State::from_compact(&unhex(&with_age)).unwrap();
    assert_eq!(s.reask(), Some(&Reask::Recheck));
}

// ---------------------------------------------------------------------------
// The tracked transaction is never its own competitor
// ---------------------------------------------------------------------------

/// A `conflicted` row an earlier release wrote on a list that names the
/// tracked transaction, in either case and under version 1 or 2, is read
/// without that id. A competitor then joins, and the row written after it
/// restores.
#[test]
fn a_conflicted_row_that_lists_itself_is_read_without_itself() {
    let txid = "ab".repeat(32);
    let own = format!("00{txid}");
    let upper = format!("0140{}", hex(txid.to_ascii_uppercase().as_bytes()));
    let other = format!("00{}", hash(8));
    let (x, h) = competitor_x();
    for (opening, end) in [("01", ""), ("02", "00000000")] {
        for own in [&own, &upper] {
            for (list, left) in [
                (format!("0702{own}{other}"), vec![hash(8)]),
                (format!("0701{own}"), vec![]),
            ] {
                let row = format!("{opening}00{txid}{list}0000000000{end}");
                let mut s = State::from_compact(&unhex(&row)).unwrap();
                let word = |ids: Vec<String>| Word::Conflicted { competitors: ids };
                assert_eq!(s.word(), &word(left.clone()), "{row}");
                assert_eq!(State::from_compact(&s.to_compact()), Ok(s.clone()));
                step(&mut s, &h, Input::Evidence(Evidence::Competitor(x.clone())));
                let mut joined = vec![x.txid().to_owned()];
                joined.extend(left);
                assert_eq!(s.word(), &word(joined.clone()), "{row}");
                let ids: Vec<&str> = s.rivals().iter().map(Competitor::txid).collect();
                assert_eq!(ids, joined, "{row}");
                assert_eq!(State::from_compact(&s.to_compact()), Ok(s), "{row}");
            }
        }
    }
}

/// A conflict that names nobody does not hold the word. A node's verdict that
/// names the tracked transaction alone writes `conflicted` with no record; a
/// competitor's checked proof joins; a reorganisation removes its block.
/// Nobody is left standing, so the word returns to the word before the
/// conflict, `announced`, or `unknown` for a row restored from version 1, and
/// `retaken` stays `false`. A verdict that names another holds the word.
#[test]
fn a_conflict_that_names_nobody_returns_when_the_one_that_joined_is_gone() {
    let (z, hz, gone) = z_and_its_headers();
    let door = params().with_doors(true);
    let word = |ids: &[String]| Word::Conflicted {
        competitors: ids.to_vec(),
    };
    let verdict_of = |id: String| {
        let mut s = State::new(hash(1));
        s.step(&door, &hz, Input::Host(HostAction::Build)).unwrap();
        let taken = Hint::new("arc", HintStatus::Accepted, 2);
        s.step(&door, &hz, Input::Hint(taken)).unwrap();
        assert_eq!(s.word(), &Word::Announced);
        let verdict = NodeVerdict::Conflicted {
            competitors: vec![id],
        };
        s.step(&door, &hz, Input::Evidence(Evidence::Verdict(verdict)))
            .unwrap();
        s
    };
    // The version 1 row of `conflicted` on the tracked transaction alone.
    let own = format!("00{}", hash(1));
    let version_1 = State::from_compact(&unhex(&format!("01{own}0701{own}0000000000"))).unwrap();
    let joiner = z.txid().to_owned();

    for (mut s, prior, back) in [
        (verdict_of(hash(1)), Some(Word::Announced), Word::Announced),
        (version_1, None, Word::Unknown),
    ] {
        // The verdict alone: no name, no record, and no header moves it.
        assert_eq!(s.word(), &word(&[]));
        assert!(s.rivals().is_empty());
        assert_eq!(s.prior(), prior.as_ref());
        assert!(!s.retaken());
        let alone = s.clone();
        for input in [chain_reorg(0), Input::Evidence(Evidence::Recheck)] {
            s.step(&door, &gone, input).unwrap();
        }
        assert_eq!(s, alone);

        // The competitor joins: the one name, the one entry.
        let join = Input::Evidence(Evidence::Competitor(z.clone()));
        s.step(&door, &hz, join).unwrap();
        assert_eq!(s.word(), &word(std::slice::from_ref(&joiner)));
        assert_eq!(s.rivals().len(), 1);
        assert_eq!(s.rivals()[0].txid(), joiner);
        assert!(s.rivals()[0].checked().is_some() && s.rivals()[0].standing());
        assert_eq!(s.prior(), prior.as_ref());
        assert!(!s.retaken());

        // Its block is reorganised away: the word returns, unmarked.
        s.step(&door, &gone, chain_reorg(9)).unwrap();
        assert_eq!(s.word(), &back);
        assert_eq!(s.rivals().len(), 1);
        assert!(s.rivals()[0].gone());
        assert_eq!(
            s.reask(),
            Some(&Reask::CompetitorGone {
                competitors: vec![joiner.clone()]
            })
        );
        assert!(!s.retaken());
        assert_eq!(State::from_compact(&s.to_compact()), Ok(s));
    }

    // The same road from a verdict that names another: the word is held.
    let mut held = verdict_of(hash(8));
    let join = Input::Evidence(Evidence::Competitor(z));
    held.step(&door, &hz, join).unwrap();
    held.step(&door, &gone, chain_reorg(9)).unwrap();
    assert_eq!(held.word(), &word(&[hash(8)]));
    assert!(!held.retaken());
}

// ---------------------------------------------------------------------------
// The paths of a stored proof
// ---------------------------------------------------------------------------

/// A state mined on `path` is written and restored; its recheck done, it is
/// the state that wrote the bytes.
fn path_restores(name: &str, path: MerklePath) {
    let p = Proof::with_stated_len(hash(1), STATED_LEN, path).unwrap();
    let mut h = TestHeaders::default();
    h.insert(&p, 10);
    let mut s = State::new(hash(1));
    step(&mut s, &h, Input::Evidence(Evidence::Proof(p.clone())));
    let bytes = s.to_compact();
    let mut restored = State::from_compact(&bytes).unwrap();
    let stored = restored.evidence().unwrap().proof();
    assert_eq!(stored, &p, "{name}");
    assert_eq!(restored.to_compact().len(), bytes.len() + 1, "{name}");
    step(&mut restored, &h, Input::Evidence(Evidence::Recheck));
    assert_eq!(restored, s, "{name}");
    assert_eq!(restored.to_compact(), bytes, "{name}");
}

fn tracked_leaf(offset: u64) -> MerklePathLeaf {
    MerklePathLeaf::new_txid(offset, hash(1).parse().unwrap())
}

fn sibling_leaf(offset: u64, n: u64) -> MerklePathLeaf {
    MerklePathLeaf::new(offset, hash(n).parse().unwrap())
}

#[test]
fn a_path_with_a_duplicate_leaf_restores() {
    let level = vec![tracked_leaf(0), MerklePathLeaf::new_duplicate(1)];
    path_restores("a duplicate", MerklePath::new(10, vec![level]).unwrap());
}

#[test]
fn a_one_leaf_coinbase_path_restores() {
    path_restores(
        "a coinbase alone",
        MerklePath::from_coinbase_txid(hash(1).parse().unwrap(), 10),
    );
}

#[test]
fn a_path_of_several_levels_restores() {
    let levels = vec![
        vec![tracked_leaf(2), sibling_leaf(3, 5)],
        vec![sibling_leaf(0, 6)],
        vec![sibling_leaf(1, 7)],
    ];
    path_restores("three levels", MerklePath::new(10, levels).unwrap());
}
