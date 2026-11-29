//! The compact bytes pinned (bsv-stack-lean #92; the make-room pull request
//! of the rulings of 2026-11-17, the stack's 28.8.1 (c)): fixed states that
//! between them hold every word, a checked proof, every hint status with and
//! without a verdict and every re-ask, each written by `State::to_compact`
//! and compared with bytes spelled out here as hex. A change that moves one
//! byte the crate writes fails here, whatever else it keeps.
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

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The bytes the state writes, against the golden; a state whose word is not
/// `mined` also restores equal to itself (a mined word restores suspect with
/// its recheck due, `State::from_compact`'s rule, so it is not compared).
fn golden(name: &str, s: &State, expected: &str) {
    let bytes = s.to_compact();
    assert_eq!(hex(&bytes), expected, "{name}: the compact bytes moved");
    let restored = State::from_compact(&bytes).unwrap();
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

fn built_with_spend_state() -> State {
    let h = TestHeaders::default();
    let mut s = State::new(hash(1));
    step(&mut s, &h, Input::Host(HostAction::Build));
    step(&mut s, &h, Input::Host(HostAction::SpendAttempt));
    assert_eq!(s.reask(), Some(&Reask::Spend));
    s
}

#[test]
fn built_with_spend() {
    golden(
        "built",
        &built_with_spend_state(),
        concat!(
            "02000000000000000000000000000000000000000000000000000000000000000001010000000001",
            "0600000000",
        ),
    );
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

fn seen_with_every_hint_and_a_hint_reask_state() -> State {
    let h = TestHeaders::default();
    let mut s = State::new(hash(1));
    step(&mut s, &h, Input::Host(HostAction::Build));
    for hint in every_hint() {
        step(&mut s, &h, Input::Hint(hint));
    }
    assert_eq!(s.word(), &Word::Seen);
    assert_eq!(s.hints().len(), 19);
    assert!(matches!(s.reask(), Some(Reask::Hint(_))));
    s
}

#[test]
fn seen_with_every_hint_and_a_hint_reask() {
    golden(
        "seen",
        &seen_with_every_hint_and_a_hint_reask_state(),
        concat!(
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
        ),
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
    assert_eq!(s.reask(), Some(&Reask::Reorg { fork_height: 10 }));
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
/// and stepped alike, with the last field, the length, set to `len`: a
/// measured state writes its measure and nothing else differently, since a
/// record's proof carries no length of its own.
fn twin_with_len(twin: &State, len: &str) -> String {
    let bytes = hex(&twin.to_compact());
    assert!(bytes.ends_with("00"));
    format!("{}{len}", &bytes[..bytes.len() - 2])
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

/// The ten states of record with the version 1 bytes each wrote up to
/// 0.9.0-beta.11, verbatim. They are the reader's record and never move: a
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
            assert_eq!(hex(&built.to_compact()), version_2_of(v1), "{name}");
        }
        let from_1 = State::from_compact(&unhex(v1)).unwrap();
        let from_2 = State::from_compact(&unhex(&version_2_of(v1))).unwrap();
        assert_eq!(from_2, from_1, "{name}");
        if !matches!(built.word(), Word::Mined(_)) {
            // A version 1 row re-encoded writes the relation.
            assert_eq!(hex(&from_1.to_compact()), version_2_of(v1), "{name}");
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
    assert_eq!(one, format!("{o}09000000000107010361726305000000"));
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
    // The length's byte is the last: without it the bytes end inside a field.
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
            assert_eq!(hex(&restored.to_compact()), handed, "{name}");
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
    let door = params().with_recheck_conflicted(true);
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
/// record empty, and it writes back the bytes the base wrote for it (the
/// version 1 row with the opening byte `02` and four empty fields after the
/// re-ask).
#[test]
fn a_version_1_conflicted_row_nothing_joins_never_leaves_and_writes_back_whole() {
    let (restored, _) = version_1_conflicted();
    let written = concat!(
        "02000000000000000000000000000000000000000000000000000000000000000001070200000000",
        "000000000000000000000000000000000000000000000000000000000801094e6f742d416e2d4964",
        "000000000000000000",
    );
    assert_eq!(hex(&restored.to_compact()), written);
    let (_, _, gone) = z_and_its_headers();
    let door = params().with_recheck_conflicted(true);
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
