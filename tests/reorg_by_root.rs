//! The reorg rule by the root: the ruling (5) of 2026-10-20 19:4xZ
//! (bsv-stack-lean docs/RULINGS-2026-10-12.md). A `mined` word is `stale`
//! when, and only when, its stored proof's root is not the active header's
//! root at its height in the host's headers. A reorg or an invalidation names
//! the words to recheck; the recheck is a header read, never a fetch.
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

/// One mined word per height, each checked against `h`.
fn tracker_at(h: &mut TestHeaders, heights: &[u32]) -> Tracker {
    let mut tracker = Tracker::new(params());
    for &height in heights {
        let txid = hash(u64::from(height));
        let p = proof(&txid, height, 7);
        h.insert(&p, u64::from(height));
        tracker
            .apply(&txid, h, Input::Evidence(Evidence::Proof(p)))
            .unwrap();
    }
    tracker
}

#[test]
fn a_reorg_whose_new_branch_moves_the_root_makes_the_word_stale() {
    let mut h = TestHeaders::default();
    let mut tracker = tracker_at(&mut h, &[100]);
    let saved = tracker.get(&hash(100)).unwrap().evidence().cloned();
    h.move_root(100, 300);
    let updates = tracker.on_chain(&h, reorg(99));
    assert_eq!(updates.len(), 1);
    assert_eq!(updates[0].result, Ok(()));
    assert_eq!(updates[0].reask, Some(Reask::Reorg { height: 100 }));
    let s = tracker.get(&hash(100)).unwrap();
    assert_eq!(s.word(), &Word::Stale);
    assert!(!s.suspect());
    assert_eq!(s.evidence(), saved.as_ref());
}

/// `Tracker.recheck` under `Tracker.onReorg`: the re-ask names the height the
/// stored proof stopped holding at, the word's own, and never the fork's.
#[test]
fn a_reorg_from_below_re_asks_at_the_words_own_height() {
    let mut h = TestHeaders::default();
    let mut tracker = tracker_at(&mut h, &[105]);
    h.move_root(105, 300);
    let updates = tracker.on_chain(&h, reorg(100));
    assert_eq!(updates.len(), 1);
    assert_eq!(updates[0].reask, Some(Reask::Reorg { height: 105 }));
    let s = tracker.get(&hash(105)).unwrap();
    assert_eq!(s.word(), &Word::Stale);
    assert_eq!(s.reask(), updates[0].reask.as_ref());
    assert_eq!(s.evidence().unwrap().height(), 105);
}

#[test]
fn a_reorg_whose_active_header_still_carries_the_root_moves_nothing() {
    // The repair row's shape (bsv-stack-lean DECISIONS-2026-10-19 item 5): a
    // reorg at or below the words whose headers still carry their roots.
    for fork_height in [90, 100] {
        let mut h = TestHeaders::default();
        let mut tracker = tracker_at(&mut h, &[100, 101, 105]);
        let before: Vec<State> = [100, 101, 105]
            .iter()
            .map(|&n| tracker.get(&hash(n)).unwrap().clone())
            .collect();
        let updates = tracker.on_chain(&h, reorg(fork_height));
        assert_eq!(updates.len(), 3);
        for (update, old) in updates.iter().zip(&before) {
            assert_eq!(update.result, Ok(()));
            assert_eq!(update.reask, None);
            let s = tracker.get(&update.txid).unwrap();
            assert_eq!(s, old);
            assert!(!s.suspect());
            mined(s, old.word().height().unwrap());
        }
        // Nothing went stale, so the same event selects the same words again.
        assert_eq!(tracker.on_chain(&h, reorg(fork_height)).len(), 3);
    }
}

#[test]
fn a_reorg_clears_a_standing_fork_mark_when_the_root_holds() {
    let mut h = TestHeaders::default();
    let mut tracker = tracker_at(&mut h, &[100]);
    tracker.on_chain(&h, fork(100));
    assert!(tracker.get(&hash(100)).unwrap().suspect());
    let updates = tracker.on_chain(&h, reorg(100));
    assert_eq!(updates[0].reask, None);
    let s = tracker.get(&hash(100)).unwrap();
    assert!(!s.suspect());
    mined(s, 100);
}

#[test]
fn a_reorg_with_no_header_at_the_height_keeps_the_word_and_fails_closed() {
    let mut h = TestHeaders::default();
    let mut tracker = tracker_at(&mut h, &[100]);
    let kept = h.headers.remove(&100).unwrap();
    let updates = tracker.on_chain(&h, reorg(100));
    assert_eq!(updates[0].result, Err(CheckError::Unavailable(100)));
    assert_eq!(updates[0].reask, Some(Reask::Recheck));
    let s = tracker.get(&hash(100)).unwrap();
    mined(s, 100);
    // Suspect until the headers answer: not served, and the next tip rechecks it.
    assert!(s.suspect());
    h.headers.insert(100, kept);
    let updates = tracker.on_chain(&h, tip(101, 101));
    assert_eq!(updates.len(), 1);
    assert_eq!(updates[0].reask, None);
    let s = tracker.get(&hash(100)).unwrap();
    assert!(!s.suspect());
    mined(s, 100);
}

#[test]
fn a_word_below_the_fork_is_untouched() {
    let mut h = TestHeaders::default();
    let mut tracker = tracker_at(&mut h, &[98, 100]);
    let below = tracker.get(&hash(98)).unwrap().clone();
    // Even a moved root below the fork is not the reorg's to recheck.
    h.move_root(98, 298);
    h.move_root(100, 300);
    let updates = tracker.on_chain(&h, reorg(99));
    assert_eq!(
        updates.iter().map(|u| u.txid.clone()).collect::<Vec<_>>(),
        [hash(100)]
    );
    assert_eq!(tracker.get(&hash(98)).unwrap(), &below);

    // One state alone: the arm's own bound.
    let mut s = below.clone();
    step(&mut s, &h, Input::Evidence(Evidence::Chain(reorg(99))));
    assert_eq!(s, below);
}

#[test]
fn an_invalidation_of_the_checked_header_rechecks_by_the_root() {
    // The root moved: stale, re-asked at the word's height.
    let mut h = TestHeaders::default();
    let mut tracker = tracker_at(&mut h, &[100]);
    h.move_root(100, 300);
    let updates = tracker.on_chain(
        &h,
        ChainEvent::Invalidated {
            block_hash: hash(100),
        },
    );
    assert_eq!(updates.len(), 1);
    assert_eq!(updates[0].reask, Some(Reask::Reorg { height: 100 }));
    assert_eq!(tracker.get(&hash(100)).unwrap().word(), &Word::Stale);

    // The same root still active at the height: the word stands.
    let mut h = TestHeaders::default();
    let mut tracker = tracker_at(&mut h, &[100]);
    let before = tracker.get(&hash(100)).unwrap().clone();
    let updates = tracker.on_chain(
        &h,
        ChainEvent::Invalidated {
            block_hash: hash(100),
        },
    );
    assert_eq!(updates.len(), 1);
    assert_eq!(updates[0].result, Ok(()));
    assert_eq!(updates[0].reask, None);
    assert_eq!(tracker.get(&hash(100)).unwrap(), &before);

    // Another block's invalidation does not select the word.
    let mut s = before.clone();
    h.move_root(100, 300);
    step(
        &mut s,
        &h,
        Input::Evidence(Evidence::Chain(ChainEvent::Invalidated {
            block_hash: hash(1),
        })),
    );
    assert_eq!(s, before);
}

#[test]
fn a_mempool_presence_over_built_and_over_announced_reads_announced() {
    // The ruling (2) of 2026-10-20 19:4xZ (bsv-stack-lean docs/RULINGS-2026-10-12.md).
    let h = TestHeaders::default();
    let present = hint(
        HintStatus::MempoolPresent {
            source: "courier".into(),
        },
        5,
    );
    let mut built = State::new(hash(1));
    step(&mut built, &h, Input::Host(HostAction::Build));
    step(&mut built, &h, present.clone());
    assert_eq!(built.word(), &Word::Announced);
    assert_eq!(built.reask(), None);

    let mut announced = State::new(hash(1));
    step(&mut announced, &h, Input::Host(HostAction::Build));
    step(&mut announced, &h, hint(HintStatus::Accepted, 0));
    step(&mut announced, &h, present);
    assert_eq!(announced.word(), &Word::Announced);
    assert_eq!(announced.reask(), None);
    // The same word either way.
    assert_eq!(built.word(), announced.word());
}

/// The latch's outputs over a registry that holds a `mined` word at 100, a
/// `conflicted` word whose competitor's proof is at 104, and a `conflicted`
/// word a node named: every chain event the feed carries, with the blocks at
/// 100 and 104 replaced before the reorg. The updates of each event and the states
/// after the last.
fn latch_outputs(params: Params) -> (Vec<Vec<ChainUpdate>>, Vec<State>) {
    let mut h = TestHeaders::default();
    let mut tracker = Tracker::new(params);
    let own = proof(&hash(100), 100, 7);
    h.insert(&own, 100);
    tracker
        .apply(&hash(100), &h, Input::Evidence(Evidence::Proof(own)))
        .unwrap();
    let rival = competitor(2, 104, 7);
    h.insert(&rival, 104);
    tracker
        .apply(&hash(1), &h, Input::Host(HostAction::Build))
        .unwrap();
    tracker
        .apply(&hash(1), &h, hint(HintStatus::Accepted, 1))
        .unwrap();
    tracker
        .apply(&hash(1), &h, Input::Evidence(Evidence::Competitor(rival)))
        .unwrap();
    tracker
        .apply(
            &hash(3),
            &h,
            Input::Evidence(Evidence::Verdict(NodeVerdict::Conflicted {
                competitors: vec![hash(4)],
            })),
        )
        .unwrap();
    let block = h.headers[&104].hash.clone();
    let mut updates = vec![
        tracker.on_chain(&h, fork(100)),
        tracker.on_chain(&h, split(100)),
        tracker.on_chain(&h, split_resolved(100)),
        tracker.on_chain(&h, tip(104, 104)),
        tracker.on_chain(&h, ChainEvent::Invalidated { block_hash: block }),
    ];
    h.move_root(100, 300);
    h.move_root(104, 304);
    updates.push(tracker.on_chain(&h, reorg(99)));
    updates.push(tracker.on_chain(&h, tip(105, 105)));
    let states = [hash(100), hash(1), hash(3)]
        .iter()
        .map(|t| tracker.get(t).unwrap().clone())
        .collect();
    (updates, states)
}

#[test]
fn the_latch_selects_no_conflicted_word_and_moves_none() {
    let (updates, states) = latch_outputs(params());
    // An event names the mined word alone, never a conflicted one: the
    // resolved split clears the fork's mark, so the tip names nothing, and
    // the invalidated block is the competitor's.
    let named: Vec<Vec<&str>> = updates
        .iter()
        .map(|u| u.iter().map(|c| c.txid.as_str()).collect())
        .collect();
    let mined_word = hash(100);
    let m = mined_word.as_str();
    assert_eq!(
        named,
        [vec![m], vec![m], vec![m], vec![], vec![], vec![m], vec![]]
    );
    assert_eq!(states[0].word(), &Word::Stale);
    assert_eq!(states[0].reask(), Some(&Reask::Reorg { height: 100 }));
    assert_eq!(
        states[1].word(),
        &Word::Conflicted {
            competitors: vec![competitor(2, 104, 7).txid().to_owned()]
        }
    );
    assert!(!states[1].suspect());
    assert_eq!(states[1].reask(), None);
    assert_eq!(
        states[2].word(),
        &Word::Conflicted {
            competitors: vec![hash(4)]
        }
    );
}

#[test]
fn the_latch_outputs_are_the_same_with_the_mode_named_off() {
    assert_eq!(
        latch_outputs(params().with_doors(false)),
        latch_outputs(params())
    );
}

/// The same registry under the door (`Tracker.conflictReask`): an event names
/// the conflicted word whose standing competitor's proof is at or above its
/// height, or was checked against its block, after the mined word; a
/// conflicted word a node named is never selected; the reorg that removes the
/// competitor's block returns the word.
#[test]
fn the_door_selects_the_conflicted_words_its_competitors_name() {
    let (updates, states) = latch_outputs(params().with_doors(true));
    let named: Vec<Vec<&str>> = updates
        .iter()
        .map(|u| u.iter().map(|c| c.txid.as_str()).collect())
        .collect();
    let (mined_word, rival_word) = (hash(100), hash(1));
    let (m, r) = (mined_word.as_str(), rival_word.as_str());
    assert_eq!(
        named,
        [
            vec![m, r],
            vec![m, r],
            vec![m, r],
            vec![],
            vec![r],
            vec![m, r],
            vec![]
        ]
    );
    assert!(updates.iter().flatten().all(|u| u.result.is_ok()));
    assert_eq!(states[0].word(), &Word::Stale);
    assert_eq!(states[1].word(), &Word::Announced);
    assert_eq!(
        states[1].reask(),
        Some(&Reask::CompetitorGone {
            competitors: vec![competitor(2, 104, 7).txid().to_owned()]
        })
    );
    assert_eq!(
        updates[5][1].reask,
        states[1].reask().cloned(),
        "the update carries the re-ask"
    );
    assert_eq!(
        states[2].word(),
        &Word::Conflicted {
            competitors: vec![hash(4)]
        }
    );
}

/// Headers that count their reads.
struct Counted<'a> {
    inner: &'a TestHeaders,
    reads: std::cell::Cell<usize>,
}
impl Headers for Counted<'_> {
    fn header_at(&self, height: u32) -> Result<Option<Header>, HeaderError> {
        self.reads.set(self.reads.get() + 1);
        self.inner.header_at(height)
    }
    fn tip_height(&self) -> Result<u32, HeaderError> {
        self.inner.tip_height()
    }
}

/// `Tracker.conflictReads`: a reorg reads one header per standing competitor
/// that carries a proof on each selected word, none for a word the selection
/// does not name, and none for a competitor a node named.
#[test]
fn the_door_reads_one_header_per_standing_competitor_with_a_proof() {
    let mut h = TestHeaders::default();
    let (x, z, low) = (
        competitor(2, 104, 7),
        competitor(3, 105, 7),
        competitor(5, 90, 7),
    );
    for p in [&x, &z, &low] {
        h.insert(p, u64::from(p.height()));
    }
    let mut tracker = Tracker::new(params().with_doors(true));
    for p in [&x, &z] {
        tracker
            .apply(
                &hash(1),
                &h,
                Input::Evidence(Evidence::Competitor(p.clone())),
            )
            .unwrap();
    }
    tracker
        .apply(
            &hash(1),
            &h,
            Input::Evidence(Evidence::Verdict(NodeVerdict::Conflicted {
                competitors: vec![hash(4)],
            })),
        )
        .unwrap();
    // A conflicted word whose one competitor is below the fork height.
    tracker
        .apply(&hash(6), &h, Input::Evidence(Evidence::Competitor(low)))
        .unwrap();
    let counted = Counted {
        inner: &h,
        reads: std::cell::Cell::new(0),
    };
    let updates = tracker.on_chain(&counted, reorg(100));
    assert_eq!(updates.len(), 1);
    assert_eq!(updates[0].txid, hash(1));
    assert_eq!(counted.reads.get(), 2);
    assert_eq!(
        tracker.get(&hash(1)).unwrap().word(),
        &Word::Conflicted {
            competitors: vec![hash(4), z.txid().to_owned(), x.txid().to_owned()]
        }
    );
}
