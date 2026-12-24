//! Wire witnesses from rust-chaintracks@a62f9ed docs/CHAIN-EVENTS.md:265-285,
//! and the two version-2 split kinds in the shape of chaintracks-cloudflare@v0.4.1
//! docs/SPLITS.md:75-83 and migrations/0010_rung_tips.sql (key order).
//! JSON field order is not a schema rule. The short examples and both split
//! kinds also match byte for byte; the four header-bearing examples use JSON
//! value equality.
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
use serde_json::{json, Value};

fn round_trip(wire: &str, byte_equal: bool) {
    let wire = wire.trim_end();
    let event = decode_envelope(wire.as_bytes()).expect("the pinned envelope must decode");
    let direct: ChainEvent = serde_json::from_str(wire).expect("ChainEvent serde must gate v:1");
    assert_eq!(direct, event);
    let envelope: ChainEnvelope = serde_json::from_str(wire).expect("typed envelope must decode");
    let wire_version = serde_json::from_str::<Value>(wire).unwrap()["v"].as_u64();
    assert_eq!(Some(envelope.version()), wire_version);
    assert_eq!(envelope.version(), event.version());
    assert_eq!(envelope.event(), &event);
    let encoded = serde_json::to_string(&envelope).unwrap();
    assert_eq!(serde_json::to_string(&event).unwrap(), encoded);
    assert_eq!(decode_envelope(encoded.as_bytes()), Ok(event.clone()));
    assert_eq!(envelope.into_event(), event);
    if byte_equal {
        assert_eq!(encoded, wire);
    } else {
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&encoded).unwrap(),
            serde_json::from_str::<serde_json::Value>(wire).unwrap()
        );
    }
}

#[test]
fn pinned_tip_round_trip() {
    round_trip(include_str!("vectors/chain_events/tip.json"), false);
}

#[test]
fn pinned_fork_round_trip() {
    round_trip(include_str!("vectors/chain_events/fork.json"), false);
}

#[test]
fn pinned_reorg_round_trip() {
    round_trip(include_str!("vectors/chain_events/reorg.json"), false);
}

#[test]
fn pinned_invalidated_round_trip() {
    round_trip(include_str!("vectors/chain_events/invalidated.json"), true);
}

#[test]
fn pinned_frozen_round_trip() {
    round_trip(include_str!("vectors/chain_events/frozen.json"), true);
}

#[test]
fn pinned_tip_age_round_trip() {
    round_trip(include_str!("vectors/chain_events/tip_age.json"), false);
}

#[test]
fn pinned_split_round_trip() {
    round_trip(include_str!("vectors/chain_events/split.json"), true);
}

#[test]
fn pinned_split_resolved_round_trip() {
    round_trip(
        include_str!("vectors/chain_events/split_resolved.json"),
        true,
    );
}

#[test]
fn future_kind_and_version_are_typed_host_faults() {
    // A host reports the Err and delivers no event. The version gate precedes
    // even an unknown kind or a malformed known-version body, in either order.
    for (wire, expected) in [
        (
            r#"{"v":1,"kind":"futureKind"}"#,
            DecodeError::UnknownKind("futureKind".into()),
        ),
        (r#"{"kind":"tip","v":3}"#, DecodeError::UnknownVersion(3)),
        (
            r#"{"v":3,"kind":"futureKind"}"#,
            DecodeError::UnknownVersion(3),
        ),
        (r#"{"kind":"split","v":3}"#, DecodeError::UnknownVersion(3)),
        (r#"{"v":0,"kind":"tip"}"#, DecodeError::UnknownVersion(0)),
        // Each version carries only its own kinds, whatever the body.
        (
            r#"{"v":2,"kind":"futureKind"}"#,
            DecodeError::UnknownKind("futureKind".into()),
        ),
        (
            r#"{"kind":"tip","v":2}"#,
            DecodeError::UnknownKind("tip".into()),
        ),
        (
            r#"{"v":2,"kind":"invalidated","blockHash":"00"}"#,
            DecodeError::UnknownKind("invalidated".into()),
        ),
        (
            r#"{"v":1,"kind":"split"}"#,
            DecodeError::UnknownKind("split".into()),
        ),
        (
            r#"{"v":1,"kind":"splitResolved","key":"split:00","forkHeight":1}"#,
            DecodeError::UnknownKind("splitResolved".into()),
        ),
    ] {
        assert_eq!(decode_envelope(wire.as_bytes()), Err(expected.clone()));
        let direct = serde_json::from_str::<ChainEvent>(wire).unwrap_err();
        let envelope = serde_json::from_str::<ChainEnvelope>(wire).unwrap_err();
        assert!(direct.to_string().contains(&expected.to_string()));
        assert!(envelope.to_string().contains(&expected.to_string()));
    }
}

fn rejects_shape(value: &Value) {
    let wire = serde_json::to_vec(value).unwrap();
    assert!(
        matches!(
            decode_envelope(&wire),
            Err(DecodeError::UnknownShape { .. })
        ),
        "malformed envelope was accepted: {value}"
    );
    assert!(serde_json::from_slice::<ChainEvent>(&wire).is_err());
    assert!(serde_json::from_slice::<ChainEnvelope>(&wire).is_err());
}

#[test]
fn known_shapes_refuse_legacy_fields_and_malformed_headers() {
    let tip: Value = serde_json::from_str(include_str!("vectors/chain_events/tip.json")).unwrap();
    let fork: Value = serde_json::from_str(include_str!("vectors/chain_events/fork.json")).unwrap();
    let reorg: Value =
        serde_json::from_str(include_str!("vectors/chain_events/reorg.json")).unwrap();
    let frozen: Value =
        serde_json::from_str(include_str!("vectors/chain_events/frozen.json")).unwrap();
    for legacy in [
        json!({"v": 1, "kind": "tip", "height": 102, "hash": hash(1)}),
        json!({"v": 1, "kind": "fork", "height": 101, "competingTips": [hash(1), hash(2)], "depth": 1}),
        json!({"v": 1, "kind": "reorg", "forkHeight": 101, "depth": 1, "deactivated": [hash(1)], "newTip": hash(2)}),
        json!({"v": 1, "kind": "frozen", "outpoint": format!("{}:0", hash(1))}),
        json!({"v": 1, "kind": "tipAge", "seconds": 600}),
    ] {
        rejects_shape(&legacy);
    }
    for field in [
        "version",
        "previousHash",
        "merkleRoot",
        "time",
        "bits",
        "nonce",
        "height",
        "hash",
        "chainWork",
    ] {
        let mut missing = tip.clone();
        missing["header"].as_object_mut().unwrap().remove(field);
        rejects_shape(&missing);
    }
    for field in ["version", "time", "bits", "nonce", "height"] {
        let mut overflow = tip.clone();
        overflow["header"][field] = json!(u64::from(u32::MAX) + 1);
        rejects_shape(&overflow);
    }
    for field in ["previousHash", "merkleRoot", "hash", "chainWork"] {
        let mut malformed = tip.clone();
        malformed["header"][field] = json!("z".repeat(64));
        rejects_shape(&malformed);
    }
    let mut missing_version = tip.clone();
    missing_version.as_object_mut().unwrap().remove("v");
    rejects_shape(&missing_version);
    let mut malformed_version = tip.clone();
    malformed_version["v"] = json!("1");
    rejects_shape(&malformed_version);
    let mut malformed_kind = tip.clone();
    malformed_kind["kind"] = json!(null);
    rejects_shape(&malformed_kind);
    let mut extra = tip.clone();
    extra["header"]["isActive"] = json!(true);
    rejects_shape(&extra);
    let mut extra = tip.clone();
    extra["cursor"] = json!("42");
    rejects_shape(&extra);
    for field in ["height", "hash", "time"] {
        let mut inconsistent = tip.clone();
        inconsistent[field] = if field == "hash" {
            json!(hash(0))
        } else {
            json!(0)
        };
        rejects_shape(&inconsistent);
    }
    let mut wrong_count = fork.clone();
    wrong_count["competingTips"].as_array_mut().unwrap().pop();
    rejects_shape(&wrong_count);
    let mut wrong_count = fork.clone();
    wrong_count["competingTips"]
        .as_array_mut()
        .unwrap()
        .push(fork["competingTips"][0].clone());
    rejects_shape(&wrong_count);
    let mut repeated_tip = fork.clone();
    repeated_tip["competingTips"][1] = fork["competingTips"][0].clone();
    rejects_shape(&repeated_tip);
    let mut wrong_depth = reorg.clone();
    wrong_depth["depth"] = json!(2);
    rejects_shape(&wrong_depth);
    let mut wrong_boundary = reorg.clone();
    wrong_boundary["forkHeight"] = json!(100);
    rejects_shape(&wrong_boundary);
    let mut old_name = reorg.clone();
    let removed = old_name
        .as_object_mut()
        .unwrap()
        .remove("deactivatedHeaders")
        .unwrap();
    old_name["deactivated"] = removed;
    rejects_shape(&old_name);
    let mut malformed_outpoint = frozen.clone();
    malformed_outpoint["outpoint"]["vout"] = json!(-1);
    rejects_shape(&malformed_outpoint);
    let mut extra = frozen.clone();
    extra["outpoint"]["height"] = json!(101);
    rejects_shape(&extra);
}

#[test]
fn pinned_reorg_keeps_the_inclusive_height_routing_and_evidence_record() {
    let event = decode_envelope(include_bytes!("vectors/chain_events/reorg.json")).unwrap();
    let ChainEvent::Reorg {
        fork_height,
        deactivated_headers,
        new_tip,
        ..
    } = &event
    else {
        panic!("expected the pinned reorg");
    };
    assert_eq!(*fork_height, 101);
    assert_eq!(
        deactivated_headers
            .iter()
            .map(|h| h.height)
            .collect::<Vec<_>>(),
        [101]
    );
    assert_eq!(new_tip.height, 102);
    let mut headers = TestHeaders::default();
    let mut tracker = Tracker::new(params());
    let mut saved = Vec::new();
    for height in 100..=102 {
        let txid = hash(u64::from(height));
        let proof = proof(&txid, height, 1);
        headers.insert(&proof, u64::from(height));
        tracker
            .apply(&txid, &headers, Input::Evidence(Evidence::Proof(proof)))
            .unwrap();
        saved.push(tracker.get(&txid).unwrap().evidence().cloned());
    }
    // The ruling (5) of 2026-10-20 19:4xZ (bsv-stack-lean docs/RULINGS-2026-10-12.md):
    // a `mined` word is `stale` when, and only when, its stored proof's root is
    // not the active header's root at its height. The pinned reorg deactivates
    // 101 and its new tip is 102, so the host's headers carry new roots there;
    // the height routing stays the bound of the recheck.
    headers.move_root(101, 201);
    headers.move_root(102, 202);
    let updates = tracker.on_chain(&headers, event.clone());
    assert_eq!(
        updates.iter().map(|u| u.txid.clone()).collect::<Vec<_>>(),
        [hash(101), hash(102)]
    );
    for update in &updates {
        assert_eq!(update.result, Ok(()));
        assert_eq!(update.reask, Some(Reask::Reorg { fork_height: 101 }));
        assert_eq!(tracker.get(&update.txid).unwrap().word(), &Word::Stale);
    }
    for (index, height) in (100..=102).enumerate() {
        assert_eq!(
            tracker.get(&hash(height)).unwrap().evidence(),
            saved[index].as_ref()
        );
    }
    mined(tracker.get(&hash(100)).unwrap(), 100);
    assert_eq!(tracker.get(&hash(100)).unwrap().reask(), None);
    assert!(tracker.on_chain(&headers, event).is_empty());
}

#[test]
fn pinned_tip_header_cannot_bypass_the_checked_snapshot() {
    let tip = decode_envelope(include_bytes!("vectors/chain_events/tip.json")).unwrap();
    let fork = decode_envelope(include_bytes!("vectors/chain_events/fork.json")).unwrap();
    let txid = hash(1);
    let proof = proof(&txid, 101, 2);
    let mut headers = TestHeaders::default();
    let mut tracker = Tracker::new(params());
    tracker.track(&txid);
    assert!(tracker.on_chain(&headers, tip.clone()).is_empty());
    assert_eq!(tracker.get(&txid).unwrap().word(), &Word::Unknown);
    headers.insert(&proof, 101);
    tracker
        .apply(&txid, &headers, Input::Evidence(Evidence::Proof(proof)))
        .unwrap();
    let saved = tracker.get(&txid).unwrap().evidence().cloned();
    assert_eq!(tracker.on_chain(&headers, fork).len(), 1);
    headers.fault = true;
    let updates = tracker.on_chain(&headers, tip);
    assert_eq!(updates.len(), 1);
    assert!(matches!(updates[0].result, Err(CheckError::Headers(_))));
    assert_eq!(updates[0].reask, Some(Reask::Recheck));
    mined(tracker.get(&txid).unwrap(), 101);
    assert!(tracker.get(&txid).unwrap().suspect());
    assert_eq!(tracker.get(&txid).unwrap().evidence(), saved.as_ref());
}

#[test]
fn version_one_kinds_under_version_two_are_refused_with_valid_bodies() {
    for name in ["tip", "fork", "reorg", "invalidated", "frozen", "tip_age"] {
        let wire = std::fs::read_to_string(format!(
            "{}/tests/vectors/chain_events/{name}.json",
            env!("CARGO_MANIFEST_DIR")
        ))
        .unwrap();
        let mut value: Value = serde_json::from_str(&wire).unwrap();
        let kind = value["kind"].as_str().unwrap().to_owned();
        value["v"] = json!(2);
        let bytes = serde_json::to_vec(&value).unwrap();
        assert_eq!(decode_envelope(&bytes), Err(DecodeError::UnknownKind(kind)));
    }
    for name in ["split", "split_resolved"] {
        let wire = std::fs::read_to_string(format!(
            "{}/tests/vectors/chain_events/{name}.json",
            env!("CARGO_MANIFEST_DIR")
        ))
        .unwrap();
        let mut value: Value = serde_json::from_str(&wire).unwrap();
        let kind = value["kind"].as_str().unwrap().to_owned();
        value["v"] = json!(1);
        let bytes = serde_json::to_vec(&value).unwrap();
        assert_eq!(decode_envelope(&bytes), Err(DecodeError::UnknownKind(kind)));
    }
}

#[test]
fn split_shapes_mirror_the_emitter_relationship_checks() {
    // chaintracks-cloudflare@v0.4.1 src/events.rs:157-161,210-232.
    let split: Value =
        serde_json::from_str(include_str!("vectors/chain_events/split.json")).unwrap();
    let resolved: Value =
        serde_json::from_str(include_str!("vectors/chain_events/split_resolved.json")).unwrap();
    let mut cases: Vec<Value> = vec![];
    let mut with = |base: &Value, change: &dyn Fn(&mut Value)| {
        let mut value = base.clone();
        change(&mut value);
        cases.push(value);
    };
    for base in [&split, &resolved] {
        with(base, &|v| v["key"] = json!(hash(1)));
        with(base, &|v| v["key"] = json!(format!("fork:{}", hash(1))));
        with(base, &|v| v["key"] = json!("split:abc"));
        with(base, &|v| {
            v["key"] = json!(format!("split:{}", "z".repeat(64)))
        });
        with(base, &|v| v["forkHeight"] = json!(0));
        with(base, &|v| v["forkHeight"] = json!(-1));
        with(base, &|v| v["forkHeight"] = json!(u64::from(u32::MAX) + 1));
        with(base, &|v| v["forkHeight"] = json!(i64::from(i32::MAX) + 1));
        with(base, &|v| {
            v.as_object_mut().unwrap().remove("forkHeight");
        });
        with(base, &|v| {
            v.as_object_mut().unwrap().remove("key");
        });
        with(base, &|v| v["fork_height"] = json!(965_876));
        with(base, &|v| v["cursor"] = json!("42"));
    }
    with(&resolved, &|v| v["tips"] = split["tips"].clone());
    with(&split, &|v| {
        v.as_object_mut().unwrap().remove("tips");
    });
    with(&split, &|v| {
        v["tips"].as_array_mut().unwrap().pop();
    });
    with(&split, &|v| {
        let first = v["tips"][0].clone();
        v["tips"].as_array_mut().unwrap().push(first);
    });
    with(&split, &|v| {
        v["tips"][1]["hash"] = v["tips"][0]["hash"].clone()
    });
    with(&split, &|v| v["tips"][1]["height"] = json!(965_875));
    with(&split, &|v| {
        v["tips"][0]["height"] = json!(i64::from(i32::MAX) + 1)
    });
    with(&split, &|v| v["tips"][0]["hash"] = json!("ab"));
    with(&split, &|v| v["tips"][0]["chainWork"] = json!("c4"));
    with(&split, &|v| v["tips"][0]["rungs"] = json!([]));
    with(&split, &|v| {
        v["tips"][0]["rungs"] = json!(["woc", "bitails"])
    });
    with(&split, &|v| v["tips"][0]["rungs"] = json!(["woc", "woc"]));
    with(&split, &|v| v["tips"][0]["rungs"] = json!(["", "woc"]));
    with(&split, &|v| {
        v["tips"][1]["rungs"] = json!(["arcade", "woc"])
    });
    with(&split, &|v| {
        v["tips"][0].as_object_mut().unwrap().remove("chainWork");
    });
    with(&split, &|v| {
        v["tips"][0]["chain_work"] = v["tips"][0]["chainWork"].clone()
    });
    with(&split, &|v| v["tips"][0]["isActive"] = json!(true));
    for case in &cases {
        rejects_shape(case);
    }
    // The boundaries the emitter admits: a tip at the fork height itself.
    let mut at_fork = split.clone();
    at_fork["tips"][1]["height"] = json!(965_876);
    assert!(decode_envelope(&serde_json::to_vec(&at_fork).unwrap()).is_ok());
}

/// Upper-cases every other run of 64 hex digits of a pinned event, the first
/// one when `upper`, so one hash is written in two cases in one body.
fn mix_cases(wire: &str, mut upper: bool) -> String {
    let mut out = String::new();
    let mut rest = wire;
    while !rest.is_empty() {
        let run = rest.bytes().take_while(u8::is_ascii_hexdigit).count();
        if run == 64 {
            if upper {
                out.push_str(&rest[..64].to_ascii_uppercase());
            } else {
                out.push_str(&rest[..64]);
            }
            upper = !upper;
            rest = &rest[64..];
        } else {
            out.push_str(&rest[..run.max(1)]);
            rest = &rest[run.max(1)..];
        }
    }
    out
}

/// The event with its cumulative works lowercased: they are kept as sent.
fn works_lowered(event: &ChainEvent) -> Value {
    fn walk(v: &mut Value) {
        match v {
            Value::Object(o) => {
                for (name, v) in o.iter_mut() {
                    match v {
                        Value::String(s) if name == "chainWork" => s.make_ascii_lowercase(),
                        v => walk(v),
                    }
                }
            }
            Value::Array(a) => a.iter_mut().for_each(walk),
            _ => {}
        }
    }
    let mut v = serde_json::to_value(event).unwrap();
    walk(&mut v);
    v
}

/// Issue 28: every hash, root and txid is lowercased as it is decoded, before
/// the fields are compared, so an event that mixes cases is the event.
#[test]
fn an_event_that_mixes_cases_decodes_as_its_lowercase_form() {
    for wire in [
        include_str!("vectors/chain_events/tip.json"),
        include_str!("vectors/chain_events/fork.json"),
        include_str!("vectors/chain_events/reorg.json"),
        include_str!("vectors/chain_events/invalidated.json"),
        include_str!("vectors/chain_events/frozen.json"),
        include_str!("vectors/chain_events/tip_age.json"),
        include_str!("vectors/chain_events/split.json"),
        include_str!("vectors/chain_events/split_resolved.json"),
    ] {
        let plain = decode_envelope(wire.as_bytes()).unwrap();
        assert_ne!(mix_cases(wire, true), wire);
        // Both phases, so each field is upper in one of the two.
        for body in [mix_cases(wire, true), mix_cases(wire, false)] {
            let event = decode_envelope(body.as_bytes()).unwrap();
            assert_eq!(works_lowered(&event), works_lowered(&plain), "{body}");
        }
    }
}

/// The comparisons run on the lowered text: two tips that are one hash in two
/// cases are one tip, and a tip whose hash is another is still refused.
#[test]
fn a_hash_in_another_case_is_the_same_hash_and_never_a_second_tip() {
    let tip: Value = serde_json::from_str(include_str!("vectors/chain_events/tip.json")).unwrap();
    let mut upper = tip.clone();
    upper["hash"] = json!(tip["hash"].as_str().unwrap().to_ascii_uppercase());
    assert_eq!(
        decode_envelope(upper.to_string().as_bytes()),
        decode_envelope(tip.to_string().as_bytes())
    );
    let mut other = tip.clone();
    other["hash"] = json!("AB".repeat(32));
    rejects_shape(&other);

    for wire in [
        include_str!("vectors/chain_events/fork.json"),
        include_str!("vectors/chain_events/split.json"),
    ] {
        let mut one: Value = serde_json::from_str(wire).unwrap();
        let field = if one["kind"] == "fork" {
            "competingTips"
        } else {
            "tips"
        };
        one[field][1]["hash"] = json!(one[field][0]["hash"].as_str().unwrap().to_ascii_uppercase());
        rejects_shape(&one);
    }
    // The prefix of a split's key is no hash: it is never lowered into shape.
    let mut key: Value =
        serde_json::from_str(include_str!("vectors/chain_events/split_resolved.json")).unwrap();
    key["key"] = json!(key["key"].as_str().unwrap().to_ascii_uppercase());
    rejects_shape(&key);
}

/// The block of an invalidation in every pair of cases: as the host's headers
/// write its hash, and as an event does, decoded from the feed and built by
/// hand (which no decoder lowercases).
fn invalidations_in_any_case() -> Vec<(String, ChainEvent)> {
    let block = "ab".repeat(32);
    let mut out = vec![];
    for held in [block.clone(), block.to_ascii_uppercase()] {
        for fed in [block.clone(), block.to_ascii_uppercase()] {
            let row = json!({"v": 1, "kind": "invalidated", "blockHash": fed});
            let decoded = decode_envelope(row.to_string().as_bytes()).unwrap();
            out.push((held.clone(), decoded));
            out.push((held.clone(), ChainEvent::Invalidated { block_hash: fed }));
        }
    }
    out
}

/// An invalidation finds the word checked against its block whatever case the
/// host's headers and the event write the block's hash in: by the tracker's
/// index, and by a state stepped alone.
#[test]
fn an_invalidation_finds_its_block_in_any_case() {
    for (held, event) in invalidations_in_any_case() {
        let txid = hash(1);
        let p = proof(&txid, 10, 2);
        let mut h = TestHeaders::default();
        h.insert(&p, 10);
        h.headers.get_mut(&10).unwrap().hash.clone_from(&held);
        let mut t = Tracker::new(params());
        t.apply(&txid, &h, Input::Evidence(Evidence::Proof(p)))
            .unwrap();
        let mut alone = t.get(&txid).unwrap().clone();
        mined(&alone, 10);
        h.move_root(10, 11);
        step(
            &mut alone,
            &h,
            Input::Evidence(Evidence::Chain(event.clone())),
        );
        assert_eq!(alone.word(), &Word::Stale, "alone: {held} {event:?}");
        let updates = t.on_chain(&h, event.clone());
        assert_eq!(updates.len(), 1, "tracker: {held} {event:?}");
        assert_eq!(t.get(&txid).unwrap().word(), &Word::Stale);
    }
}

/// The same for a competitor's block under the recheck of `conflicted`.
#[test]
fn an_invalidation_finds_a_competitors_block_in_any_case() {
    let door = params().with_recheck_conflicted(true);
    for (held, event) in invalidations_in_any_case() {
        let txid = hash(1);
        let rival = competitor(7, 10, 2);
        let mut h = TestHeaders::default();
        h.insert(&rival, 10);
        h.headers.get_mut(&10).unwrap().hash.clone_from(&held);
        let mut t = Tracker::new(door.clone());
        t.apply(&txid, &h, Input::Evidence(Evidence::Competitor(rival)))
            .unwrap();
        let mut alone = t.get(&txid).unwrap().clone();
        assert!(matches!(alone.word(), Word::Conflicted { .. }));
        h.move_root(10, 11);
        alone
            .step(&door, &h, Input::Evidence(Evidence::Chain(event.clone())))
            .unwrap();
        assert_eq!(alone.word(), &Word::Unknown, "alone: {held} {event:?}");
        let updates = t.on_chain(&h, event.clone());
        assert_eq!(updates.len(), 1, "tracker: {held} {event:?}");
        assert_eq!(t.get(&txid).unwrap().word(), &Word::Unknown);
    }
}

/// The header at `height` with its root in upper case: the same block, as a
/// host's other header source may write it.
fn upper_root(h: &mut TestHeaders, height: u32) {
    let root = &mut h.headers.get_mut(&height).unwrap().merkle_root;
    let upper = root.to_ascii_uppercase();
    assert_ne!(*root, upper);
    *root = upper;
}

/// A proof checks against a header whose root is in upper case, and the
/// record keeps the root in lower case, so its row restores.
#[test]
fn a_proof_checks_against_a_root_in_any_case() {
    let txid = hash(1);
    let p = proof(&txid, 10, 2);
    let mut h = TestHeaders::default();
    h.insert(&p, 10);
    upper_root(&mut h, 10);
    let root = p.root().unwrap();
    assert_eq!(h.check(p.clone()).unwrap().header().merkle_root, root);
    let mut s = State::new(&txid);
    step(&mut s, &h, Input::Evidence(Evidence::Proof(p)));
    mined(&s, 10);
    mined(&State::from_compact(&s.to_compact()).unwrap(), 10);
}

/// A recheck that reads the same root in upper case leaves the word `mined`.
#[test]
fn a_recheck_reads_a_root_in_any_case() {
    let txid = hash(1);
    let p = proof(&txid, 10, 2);
    let mut h = TestHeaders::default();
    h.insert(&p, 10);
    let mut s = State::new(&txid);
    step(&mut s, &h, Input::Evidence(Evidence::Proof(p)));
    upper_root(&mut h, 10);
    step(&mut s, &h, Input::Evidence(Evidence::Recheck));
    mined(&s, 10);
}

/// A competitor whose root the headers still carry, in upper case, is not
/// gone: the word stays `conflicted`.
#[test]
fn a_competitor_whose_root_is_in_another_case_still_stands() {
    let door = params().with_recheck_conflicted(true);
    let rival = competitor(7, 10, 2);
    let mut h = TestHeaders::default();
    h.insert(&rival, 10);
    let mut s = State::new(hash(1));
    s.step(&door, &h, Input::Evidence(Evidence::Competitor(rival)))
        .unwrap();
    upper_root(&mut h, 10);
    s.step(&door, &h, Input::Evidence(Evidence::Recheck))
        .unwrap();
    assert!(matches!(s.word(), Word::Conflicted { .. }), "{s:?}");
    assert!(s.rivals()[0].standing());
}

/// The spend guard passes a word whose root the headers carry in upper case.
#[test]
fn the_spend_guard_reads_a_root_in_any_case() {
    let txid = hash(1);
    let p = proof(&txid, 10, 2);
    let mut h = TestHeaders::default();
    h.insert(&p, 10);
    let mut s = State::new(&txid);
    step(&mut s, &h, Input::Evidence(Evidence::Proof(p)));
    upper_root(&mut h, 10);
    let ds = doubts::Doubts::cold(10);
    assert_eq!(
        doubts::spendable_eff(&params(), &h, &ds, None, &s),
        Ok(true)
    );
}

/// The builder's test passes a path whose root the headers carry in upper
/// case.
#[test]
fn the_builders_test_reads_a_root_in_any_case() {
    let p = proof(&hash(1), 10, 2);
    let mut h = TestHeaders::default();
    h.insert(&p, 10);
    h.tip = 11;
    upper_root(&mut h, 10);
    let ds = doubts::Doubts::cold(11);
    assert_eq!(doubts::may_enter(&h, &ds, &p), Ok(true));
}

/// A split a host builds by hand with its whole key in upper case, the prefix
/// too, is closed by the feed's `splitResolved` row, and the other way about.
#[test]
fn a_split_key_built_by_hand_closes_in_any_case() {
    let upper = |event: ChainEvent| match event {
        ChainEvent::Split {
            key,
            fork_height,
            tips,
        } => ChainEvent::Split {
            key: key.to_ascii_uppercase(),
            fork_height,
            tips,
        },
        ChainEvent::SplitResolved { key, fork_height } => ChainEvent::SplitResolved {
            key: key.to_ascii_uppercase(),
            fork_height,
        },
        other => other,
    };
    let open = decode_envelope(include_bytes!("vectors/chain_events/split.json")).unwrap();
    let close =
        decode_envelope(include_bytes!("vectors/chain_events/split_resolved.json")).unwrap();
    let cold = doubts::Doubts::cold(1);
    for (open, close) in [
        (open.clone(), close.clone()),
        (upper(open.clone()), close.clone()),
        (open, upper(close)),
    ] {
        let held = doubts::raw(&open, &cold);
        assert_eq!(held.splits().len(), 1);
        assert!(doubts::raw(&close, &held).splits().is_empty(), "{open:?}");
    }
}
