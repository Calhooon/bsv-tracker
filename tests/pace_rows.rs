//! `pace::next_act` against the wallet library's shared rows,
//! `tests/vectors/pace/reoffer_pace_vectors.json`: a copy of
//! `tests/vectors/reoffer_pace_vectors.json` of Calhooon/bsv-wallet-toolbox-rs
//! at commit `1b46fc5def3d1b2d377e0a376ccd51956cbf6b61`, pinned by its sha256.
// The lint bar binds the library; a test may unwrap, and its fixtures fail loudly
// (bsv-stack-lean #134).
#![allow(clippy::pedantic, clippy::unwrap_used, clippy::panic)]
use bsv_tracker::pace::*;
use serde_json::{json, Value};
use std::time::Duration;

const ROWS: &str = include_str!("vectors/pace/reoffer_pace_vectors.json");
const SHA256: &str = "7e70b0ee7e7407969b39d818a0511f6e309b64dd7742b7d7ef868b38afefb016";

fn file() -> Value {
    serde_json::from_str(ROWS).unwrap()
}

#[test]
fn the_copy_is_the_file_named() {
    let digest = bsv_rs::primitives::hash::sha256(ROWS.as_bytes());
    let digest: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(digest, SHA256);
}

#[test]
fn next_act_answers_every_shared_row() {
    let file = file();
    let rows = file["rows"].as_array().unwrap();
    assert_eq!(Some(rows.len() as u64), file["row_count"].as_u64());
    for row in rows {
        let number = |key: &str| row[key].as_u64().unwrap_or_else(|| panic!("{key}: {row}"));
        let count = |key: &str| u32::try_from(number(key)).unwrap();
        let pace = OfferPace::new(
            Duration::from_secs(number("threshold_seconds")),
            Duration::from_secs(number("cap_seconds")),
            count("ends_after"),
        )
        .unwrap();
        let whose = match row["whose"].as_str().unwrap() {
            "own" => Whose::Own,
            "received" => Whose::Received,
            other => panic!("{other}"),
        };
        let standing = match row["standing"].as_str().unwrap() {
            "untaken" => Standing::Untaken {
                offers_nobody_took: count("offers_nobody_took"),
            },
            "taken" => Standing::Taken {
                pushes: row["instance_pushes"].as_bool().unwrap(),
                blocks_since_take: count("blocks_since_take"),
                reasks_made: count("reasks_made"),
            },
            other => panic!("{other}"),
        };
        let (does, wait) = match next_act(&pace, whose, standing) {
            NextAct::OfferAgain { wait } => ("offer_again", Some(wait)),
            NextAct::ReadStatusAtNextBlockOrReask { wait } => {
                ("read_status_at_next_block_or_reask", Some(wait))
            }
            NextAct::Reask { wait } => ("reask", Some(wait)),
            NextAct::EndHold => ("end_hold", None),
        };
        let answer = json!({ "does": does, "wait_seconds": wait.map(|w| w.as_secs()) });
        assert_eq!(answer, row["next"], "{}", row["name"]);
    }
}

#[test]
fn the_defaults_are_the_shared_files() {
    let pace = OfferPace::default();
    let ours = json!({
        "threshold_seconds": pace.threshold().as_secs(),
        "cap_seconds": pace.cap().as_secs(),
        "ends_after": pace.received_offers(),
        "opening_blocks": OPENING_BLOCKS,
    });
    assert_eq!(ours, file()["defaults"]);
}

/// A wait under one second is refused by the name of the figure; one second
/// is taken, and no count of acts carries a wait past the cap.
#[test]
fn a_wait_under_one_second_is_refused() {
    let (second, day) = (Duration::from_secs(1), Duration::from_secs(86_400));
    for short in [Duration::ZERO, Duration::from_millis(999)] {
        let threshold = OfferPace::new(short, day, 8);
        assert_eq!(threshold, Err(PaceError::Threshold(short)));
        let cap = OfferPace::new(day, short, 8);
        assert_eq!(cap, Err(PaceError::Cap(short)));
    }
    let pace = OfferPace::new(second, day, 8).unwrap();
    let taken = Standing::Taken {
        pushes: true,
        blocks_since_take: u32::MAX,
        reasks_made: u32::MAX,
    };
    let act = next_act(&pace, Whose::Received, taken);
    assert_eq!(act, NextAct::Reask { wait: day });
}
