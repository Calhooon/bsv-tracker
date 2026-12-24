use crate::{
    ChainEvent, CheckError, CheckedProof, Hash, Headers, Height, Input, Params, Reask, State, TxId,
    Word,
};
use std::collections::{BTreeMap, BTreeSet};

/// A named result of an event on one affected transaction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChainUpdate {
    /// The transaction selected by an index, never by a chain scan.
    pub txid: TxId,
    /// The transition's result. The updated state's re-ask survives an error.
    pub result: Result<(), CheckError>,
    /// The next host action after the event.
    pub reask: Option<Reask>,
}

/// A host's tracked transactions, with indexes for targeted chain events.
/// Hints, ages and spend attempts name one transaction. A tip uses only the
/// suspect set; reorgs, forks and splits use only the relevant mined height
/// range, and under [`Params::recheck_conflicted`] the range of the
/// `conflicted` words' standing competitors too.
#[derive(Clone, Debug)]
pub struct Tracker {
    params: Params,
    states: BTreeMap<TxId, State>,
    mined: BTreeMap<Height, BTreeSet<TxId>>,
    headers: BTreeMap<Hash, BTreeSet<TxId>>,
    suspect: BTreeSet<TxId>,
    /// The `conflicted` words by the heights of their standing competitors
    /// that carry a proof.
    rival_heights: BTreeMap<Height, BTreeSet<TxId>>,
    /// The `conflicted` words by the headers their standing competitors'
    /// proofs were checked against.
    rival_headers: BTreeMap<Hash, BTreeSet<TxId>>,
}

#[derive(Debug, PartialEq, Eq)]
struct Index {
    height: Option<Height>,
    header: Option<Hash>,
    suspect: bool,
    rival_heights: BTreeSet<Height>,
    rival_headers: BTreeSet<Hash>,
}
impl Index {
    fn of(state: &State) -> Self {
        let standing = || {
            state
                .rivals()
                .iter()
                .filter(|r| matches!(state.word(), Word::Conflicted { .. }) && r.standing())
                .filter_map(|r| r.checked())
        };
        Self {
            height: state.word().height(),
            header: match state.word() {
                Word::Mined(m) => Some(m.checked().header().hash.clone()),
                _ => None,
            },
            suspect: state.suspect(),
            rival_heights: standing().map(CheckedProof::height).collect(),
            rival_headers: standing().map(|c| c.header().hash.clone()).collect(),
        }
    }
}

impl Tracker {
    /// An empty host registry with explicit age parameters.
    #[must_use]
    pub fn new(params: Params) -> Self {
        Self {
            params,
            states: BTreeMap::new(),
            mined: BTreeMap::new(),
            headers: BTreeMap::new(),
            suspect: BTreeSet::new(),
            rival_heights: BTreeMap::new(),
            rival_headers: BTreeMap::new(),
        }
    }
    /// Begin tracking one transaction; repeating this does not erase its state.
    pub fn track(&mut self, txid: impl Into<TxId>) -> &State {
        let txid = txid.into().to_ascii_lowercase();
        self.states
            .entry(txid.clone())
            .or_insert_with(|| State::new(txid))
    }
    /// Begin tracking one transaction from its serialized bytes, or hand the
    /// bytes of one already tracked. The txid is the hash of the bytes, which
    /// the crate computes and does not decode: the host compares the returned
    /// state's [`State::txid`] with the txid it expects.
    ///
    /// A txid not tracked is born measured ([`State::measured`]): its word is
    /// `Unknown` and no index moves. A tracked txid gains its measure as by
    /// [`State::measure`], through the indexes, so they follow a word that
    /// moves; repeating this with the same bytes does not erase its state.
    /// A state whose [`State::tx_len`] is
    /// [`AMBIGUOUS_TX_LEN`](crate::AMBIGUOUS_TX_LEN) takes no proof: a
    /// transaction of exactly 64 bytes is never taken as proven by a merkle
    /// path.
    ///
    /// Ahead of the Lean, as [`State::measure`] is.
    ///
    /// ```
    /// use bsv_tracker::{Params, Tracker, AMBIGUOUS_TX_LEN};
    /// let mut tracker = Tracker::new(Params::new(60, 1));
    /// let raw_tx = [0x5a_u8; 191];
    /// let state = tracker.track_bytes(&raw_tx).unwrap();
    /// assert_eq!(state.tx_len(), Some(191));
    /// assert_ne!(state.tx_len(), Some(AMBIGUOUS_TX_LEN));
    /// ```
    ///
    /// # Errors
    ///
    /// The faults of [`State::measure`] for a tracked txid:
    /// [`CheckError::LengthMismatch`] with the state left whole, and
    /// [`CheckError::AmbiguousLength`] when the measure was taken, is 64
    /// bytes, and unsaid a proof the state held (the fault road of
    /// [`State::measure`]: the state has moved, and [`Tracker::get`] reads
    /// it). A txid not tracked never fails.
    pub fn track_bytes(&mut self, tx_bytes: &[u8]) -> Result<&State, CheckError> {
        let (txid, len) = crate::evidence::digest(tx_bytes);
        if self.states.contains_key(&txid) {
            self.apply_transition(&txid, |_, state| state.measure(tx_bytes))?;
        } else {
            self.states
                .insert(txid.clone(), State::born(txid.clone(), Some(len)));
        }
        Ok(&self.states[&txid])
    }
    /// Hold a state restored by [`State::from_compact`] and index it as a
    /// transition would; a restored `mined` word joins the suspect set, so the
    /// next tip rechecks it. The state it replaces, if the txid was tracked.
    ///
    /// A measure the tracker holds is never lost to the swap. When the state
    /// it replaces holds [`State::tx_len`] and the restored row carries no
    /// length, the measure is carried across, with [`State::measure`]'s
    /// rules: off 64 bytes nothing else moves.
    ///
    /// # The fault road
    ///
    /// A transaction of exactly 64 bytes is never taken as proven by a merkle
    /// path. When the held measure is
    /// [`AMBIGUOUS_TX_LEN`](crate::AMBIGUOUS_TX_LEN) and the restored row
    /// holds a proof, the proof is unsaid AND the fault is returned: the row
    /// is held measured, with its record dropped and a `Mined` or `Stale`
    /// word read as `Unknown` ([`State::measure`]'s fault road), and the call
    /// answers `Err(`[`CheckError::AmbiguousLength`]`)`; the replaced state,
    /// which held no proof, is not returned. It is reached only when the row
    /// took its proof on a length its host stated, or before the crate
    /// measured a transaction. The Lean's machine has no such step.
    ///
    /// # Errors
    ///
    /// [`CheckError::AmbiguousLength`] on the fault road above, the restored
    /// row held; [`CheckError::LengthMismatch`] when the restored row carries
    /// another measure than the one the tracker holds, nothing moved.
    ///
    /// Both roads drop a value. On `AmbiguousLength` the row is swapped in
    /// and unsaid, and the replaced state is dropped: it held no proof, but
    /// it may hold hints, a hand-over, a re-ask or a word another input
    /// wrote. On `LengthMismatch` nothing moved, and the row passed in is
    /// dropped. A host that wants either value clones it before the call.
    pub fn restore(&mut self, mut state: State) -> Result<Option<State>, CheckError> {
        let txid = state.txid().to_owned();
        let held = self.states.get(&txid).map(State::tx_len);
        let mut fault = Ok(());
        if let Some(Some(measured)) = held {
            match state.tx_len() {
                Some(offered) if offered != measured => {
                    return Err(CheckError::LengthMismatch { measured, offered });
                }
                Some(_) => {}
                None => fault = state.take_len(measured),
            }
        }
        let mut previous = None;
        // The transition only swaps the state; it cannot fail.
        let _ = self.apply_transition(&txid, |_, slot| {
            previous = Some(std::mem::replace(slot, state));
            Ok(())
        });
        fault.map(|()| previous.filter(|_| held.is_some()))
    }
    /// An immutable state, or none when the host does not track this txid.
    #[must_use]
    pub fn get(&self, txid: &str) -> Option<&State> {
        self.states.get(&txid.to_ascii_lowercase())
    }
    /// Number of transactions this host tracks.
    #[must_use]
    pub fn len(&self) -> usize {
        self.states.len()
    }
    /// Whether the registry is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.states.is_empty()
    }
    /// Apply an input to one transaction and maintain the event indexes,
    /// including after a failed proof or header lookup.
    ///
    /// # Errors
    ///
    /// The [`CheckError`] of [`State::step`] for that transaction.
    pub fn apply<H: Headers + ?Sized>(
        &mut self,
        txid: &str,
        headers: &H,
        input: Input,
    ) -> Result<(), CheckError> {
        self.apply_transition(txid, |params, state| state.step(params, headers, input))
    }
    fn apply_transition(
        &mut self,
        txid: &str,
        transition: impl FnOnce(&Params, &mut State) -> Result<(), CheckError>,
    ) -> Result<(), CheckError> {
        let txid = txid.to_ascii_lowercase();
        let state = self
            .states
            .entry(txid.clone())
            .or_insert_with(|| State::new(&txid));
        let old = Index::of(state);
        let result = transition(&self.params, state);
        let new = Index::of(state);
        if old != new {
            if let Some(h) = old.height {
                remove_index(&mut self.mined, &h, &txid);
            }
            if let Some(hash) = old.header {
                remove_index(&mut self.headers, &hash, &txid);
            }
            self.suspect.remove(&txid);
            for h in &old.rival_heights {
                remove_index(&mut self.rival_heights, h, &txid);
            }
            for hash in &old.rival_headers {
                remove_index(&mut self.rival_headers, hash, &txid);
            }
            for &h in &new.rival_heights {
                self.rival_heights
                    .entry(h)
                    .or_default()
                    .insert(txid.clone());
            }
            for hash in new.rival_headers {
                self.rival_headers
                    .entry(hash)
                    .or_default()
                    .insert(txid.clone());
            }
            if let Some(h) = new.height {
                self.mined.entry(h).or_default().insert(txid.clone());
            }
            if let Some(hash) = new.header {
                self.headers.entry(hash).or_default().insert(txid.clone());
            }
            if new.suspect {
                self.suspect.insert(txid);
            }
        }
        result
    }
    /// Deliver an evidence event only to the set it names. The output contains
    /// every selected txid and each fault for the host to report.
    ///
    /// The selection is the bound of the recheck, never the stale mark: a
    /// reorg names the mined words at or above its fork height and an
    /// invalidation the words checked against its block, and each is rechecked
    /// against `headers` by its stored root. Only a word whose root moved
    /// comes back with [`Reask::Reorg`]; a host fetches proofs for those
    /// alone, a few a pass, the pacing being the host's.
    ///
    /// Under [`Params::recheck_conflicted`] the selection also names, after
    /// the `mined` words and with no txid twice, the `conflicted` words with
    /// a standing competitor at or above a reorg's, a fork's or a split's
    /// height, and those whose standing competitor was checked against an
    /// invalidated block (`Tracker.conflictReask`): the recheck is bounded by
    /// those words, never by the chain. Each runs the door
    /// ([`State::step`], "The two machines"). With the mode off the selection
    /// and every output are the latch's.
    ///
    /// An invalidation's hash is looked up in lower case, as the indexes hold
    /// it, so an event a host builds by hand in upper case selects its words.
    // By reference would break the public API; a later minor (bsv-stack-lean #134).
    #[allow(clippy::needless_pass_by_value)]
    pub fn on_chain<H: Headers + ?Sized>(
        &mut self,
        headers: &H,
        event: ChainEvent,
    ) -> Vec<ChainUpdate> {
        let mut targets: Vec<TxId> = match &event {
            ChainEvent::Fork { height, .. } => self.at_or_above(*height),
            ChainEvent::Reorg { fork_height, .. }
            | ChainEvent::Split { fork_height, .. }
            | ChainEvent::SplitResolved { fork_height, .. } => self.at_or_above(*fork_height),
            ChainEvent::Invalidated { block_hash } => self
                .headers
                .get(&block_hash.to_ascii_lowercase())
                .map(|ids| ids.iter().cloned().collect())
                .unwrap_or_default(),
            ChainEvent::Tip { .. } => self.suspect.iter().cloned().collect(),
            ChainEvent::Frozen { .. } | ChainEvent::TipAge { .. } => vec![],
        };
        if self.params.recheck_conflicted {
            let conflicted: BTreeSet<TxId> = match &event {
                ChainEvent::Fork { height, .. }
                | ChainEvent::Reorg {
                    fork_height: height,
                    ..
                }
                | ChainEvent::Split {
                    fork_height: height,
                    ..
                }
                | ChainEvent::SplitResolved {
                    fork_height: height,
                    ..
                } => self
                    .rival_heights
                    .range(*height..)
                    .flat_map(|(_, ids)| ids.iter().cloned())
                    .collect(),
                ChainEvent::Invalidated { block_hash } => self
                    .rival_headers
                    .get(&block_hash.to_ascii_lowercase())
                    .cloned()
                    .unwrap_or_default(),
                _ => BTreeSet::new(),
            };
            let mut selected: BTreeSet<TxId> = targets.iter().cloned().collect();
            for txid in conflicted {
                if selected.insert(txid.clone()) {
                    targets.push(txid);
                }
            }
        }
        targets
            .into_iter()
            .map(|txid| {
                let result = self.apply_transition(&txid, |params, state| {
                    state.chain_step(params, headers, &event)
                });
                let reask = self.states[&txid].reask().cloned();
                ChainUpdate {
                    txid,
                    result,
                    reask,
                }
            })
            .collect()
    }
    fn at_or_above(&self, height: Height) -> Vec<TxId> {
        self.mined
            .range(height..)
            .flat_map(|(_, ids)| ids.iter().cloned())
            .collect()
    }
}

fn remove_index<K: Ord>(index: &mut BTreeMap<K, BTreeSet<TxId>>, key: &K, txid: &str) {
    if let Some(ids) = index.get_mut(key) {
        ids.remove(txid);
        if ids.is_empty() {
            index.remove(key);
        }
    }
}
