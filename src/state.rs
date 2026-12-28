use crate::evidence::Len;
use crate::{
    ChainEvent, CheckError, CheckedProof, CompactError, Headers, Height, Hint, HintStatus, Proof,
    Timestamp, TxId, AMBIGUOUS_TX_LEN,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::sync::Arc;

/// Inclusion backed by an immutable checked capability; height is derived.
///
/// ```compile_fail
/// use bsv_tracker::Word;
/// let _ = Word::Mined { height: 100 };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mined {
    checked: Arc<CheckedProof>,
}
impl Mined {
    /// The height of the checked proof. It cannot differ from the evidence.
    #[must_use]
    pub fn height(&self) -> Height {
        self.checked.height()
    }
    /// The checked capability behind the word.
    #[must_use]
    pub fn checked(&self) -> &CheckedProof {
        &self.checked
    }
}
/// The ten words, mirrored from `Tracker.Word` (bsv-stack-lean
/// `lean/Tracker.lean`). `Mined` needs an unforgeable checked proof.
///
/// Three tiers: the host's (`Unknown`, `Built`, `Handed`, `Abandoned`,
/// written by the host's own acts), the hint tier (`Announced`, `Seen`,
/// written by a broadcaster's word and claiming nothing of the chain) and the
/// chain tier (`Mined`, `Stale`, `Rejected`, `Conflicted`, written only on
/// evidence).
///
/// `Word` is not `#[non_exhaustive]`, on purpose: a word is a decision each
/// host makes about what it may do, so a new word breaks every exhaustive
/// match on it outside this crate until the host names it. `Handed`, the
/// tenth, did so: a match over the nine words of 0.9.0-beta.10 no longer
/// compiles.
///
/// ```compile_fail,E0004
/// use bsv_tracker::Word;
/// fn label(word: &Word) -> &'static str {
///     match word {
///         Word::Unknown => "unknown",
///         Word::Built => "built",
///         Word::Announced => "announced",
///         Word::Seen => "seen",
///         Word::Mined(_) => "mined",
///         Word::Stale => "stale",
///         Word::Rejected { .. } => "rejected",
///         Word::Conflicted { .. } => "conflicted",
///         Word::Abandoned => "abandoned",
///     }
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Word {
    /// Tracked, with no claim from any tier.
    Unknown,
    /// The host built the transaction.
    Built,
    /// The bytes left the host's hands for one or more named instances and
    /// none has answered: written by the host's own act
    /// [`HostAction::HandOver`] before the post leaves, never at a timeout. It
    /// claims nothing about the chain and nothing about any instance; the
    /// instances stand beside it in [`State::handed_to`]. A host that feeds
    /// no hand-over never sees it. `Tracker.Word.handed`.
    Handed,
    /// A broadcaster accepted the transaction.
    Announced,
    /// A broadcaster reports the transaction seen on the network.
    Seen,
    /// Included, backed by a checked proof against the active headers.
    Mined(Mined),
    /// Was mined in a block that left the active chain.
    Stale,
    /// The host's trusted node rejected the transaction.
    Rejected {
        /// The node's reason.
        reason: String,
    },
    /// A competing transaction is mined or named by the host's trusted node.
    Conflicted {
        /// The competing txids, the most recent at the front.
        competitors: Vec<TxId>,
    },
    /// The host abandoned the transaction before any broadcaster accepted it.
    Abandoned,
}
impl Word {
    /// `Tracker.Word.chain`, ignoring the host and hint tiers.
    #[must_use]
    pub fn chain(&self) -> Option<&Self> {
        match self {
            Self::Mined(_) | Self::Stale | Self::Rejected { .. } | Self::Conflicted { .. } => {
                Some(self)
            }
            _ => None,
        }
    }
    /// A height only when this is an evidenced mined word.
    #[must_use]
    pub fn height(&self) -> Option<Height> {
        if let Self::Mined(m) = self {
            Some(m.height())
        } else {
            None
        }
    }
}
/// A verdict explicitly supplied by the host's trusted node, never a broadcaster.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NodeVerdict {
    /// The node rejected the transaction.
    Rejected {
        /// The node's reason.
        reason: String,
    },
    /// The node names competing transactions.
    Conflicted {
        /// The competing txids the node names. A competitor is another
        /// transaction: the tracked one's own id, in any case, is dropped,
        /// and a verdict that then names nobody still writes `conflicted`.
        competitors: Vec<TxId>,
    },
}
/// The inputs that may write a chain word.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Evidence {
    /// A proof of this transaction's inclusion. A transaction of exactly 64
    /// bytes is never taken as proven by a merkle path, so the door reads a
    /// length beside the txid: the state's own measure
    /// ([`State::tx_len`]) when it holds one, against which a proof of
    /// another length is refused ([`CheckError::LengthMismatch`]); else the
    /// proof's, where a proof built from bytes ([`Proof::new`]) measures the
    /// state and a stated one ([`Proof::with_stated_len`]) is taken on the
    /// host's word. A state measured at 64 bytes takes no proof
    /// ([`CheckError::AmbiguousLength`]), and an unmeasured state refuses a
    /// proof taken out of a record, which carries no length
    /// ([`CheckError::Unmeasured`]).
    Proof(Proof),
    /// A proof of a competing transaction's inclusion.
    ///
    /// The hash of the competitor's bytes is the crate's check: the proof is
    /// built from the competitor's own bytes ([`Proof::new`]), so its txid
    /// is their hash and its length is theirs, and any other proof is
    /// refused ([`CheckError::Unmeasured`]). The spend of our input stays the
    /// host's: the host offers a proof here only when those bytes spend an
    /// input of the tracked transaction, which the crate cannot see. A
    /// competitor is another transaction: a proof whose txid is the tracked
    /// one is refused ([`CheckError::TxidMismatch`]), for every host and in
    /// either mode, and goes to [`Evidence::Proof`] instead. The competitor
    /// is judged by its own length, never by the tracked transaction's
    /// measure. A competitor known only by someone's word is a hint or a
    /// node's verdict, never this. A host that replays its inputs keeps the
    /// competitor's bytes, since no stated length replaces them here.
    ///
    /// A checked competitor goes on the record of the conflict
    /// ([`State::rivals`]) with its proof and its length, and the word held
    /// when the conflict began is kept ([`State::prior`]): the recheck of
    /// `conflicted` ([`Params::doors`]) reads both.
    /// `Tracker.onCompetitor`.
    Competitor(Proof),
    /// A chain event from the host's header feed.
    Chain(ChainEvent),
    /// A verdict from the host's trusted node.
    Verdict(NodeVerdict),
    /// Recheck a mined word against the current headers.
    Recheck,
}
/// One instance the bytes were handed to and that has not been discharged,
/// with the host's time of its hand-over: one pair of the Lean's
/// `State.handedTo : List (String × Nat)`.
///
/// A host stores the list ([`State::handed_to`]) by this serde form,
/// `{"instance":"arcade","at":1700000000}`, and reads it back by it, never by
/// a hand map. `#[non_exhaustive]`: build one with [`HandedTo::new`].
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HandedTo {
    /// The instance's name, as the host's [`HostAction::HandOver`] gave it;
    /// a [`HostAction::Discharge`] is compared with it, never with a hint's
    /// `source`.
    pub instance: String,
    /// The host's time of the instance's latest hand-over.
    pub at: Timestamp,
}
impl HandedTo {
    /// One instance and the time of its hand-over.
    pub fn new(instance: impl Into<String>, at: Timestamp) -> Self {
        Self {
            instance: instance.into(),
            at,
        }
    }
}
/// A competitor on the record of a conflict (`Tracker.Competitor`): its txid,
/// its measured length, the proof the host's headers confirmed when the word
/// was written with the header it was checked against (or none for a
/// competitor a node's verdict named, which no root rechecks), and whether a
/// recheck found its root gone.
///
/// The fields are private: a competitor is written by the crate's doors
/// alone ([`Evidence::Competitor`], [`NodeVerdict::Conflicted`]) and read by
/// [`State::rivals`]. It has no serde form, since a checked proof has none
/// (bytes are not a check); a host stores the inputs that built it, or the
/// whole state by [`State::to_compact`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Competitor {
    txid: TxId,
    tx_len: Option<u64>,
    checked: Option<Arc<CheckedProof>>,
    gone: bool,
}
impl Competitor {
    /// A competitor a node's verdict named: no proof, no length.
    fn named(txid: TxId) -> Self {
        Self {
            txid,
            tx_len: None,
            checked: None,
            gone: false,
        }
    }
    /// A competitor on the record, as the compact form restores it.
    pub(crate) fn restored(
        txid: TxId,
        tx_len: Option<u64>,
        checked: Option<CheckedProof>,
        gone: bool,
    ) -> Self {
        Self {
            txid,
            tx_len,
            checked: checked.map(Arc::new),
            gone,
        }
    }
    /// The competing transaction.
    #[must_use]
    pub fn txid(&self) -> &str {
        &self.txid
    }
    /// The competitor's own length in bytes, measured from the bytes its
    /// proof was built from: `Some` for a competitor entered by a proof
    /// (never [`AMBIGUOUS_TX_LEN`]), `None` for one a node's verdict named.
    /// It is the competitor's alone and never the tracked transaction's
    /// measure ([`State::tx_len`]). Ahead of the Lean: the field's name there
    /// will be `Competitor.txLen`.
    #[must_use]
    pub fn tx_len(&self) -> Option<u64> {
        self.tx_len
    }
    /// The competitor's checked proof and the header it was checked against,
    /// or `None` for a competitor a node's verdict named.
    #[must_use]
    pub fn checked(&self) -> Option<&CheckedProof> {
        self.checked.as_deref()
    }
    /// Whether a recheck found the competitor's root gone from the host's
    /// headers at its height. Once marked, it stays marked.
    #[must_use]
    pub fn gone(&self) -> bool {
        self.gone
    }
    /// Whether no recheck has found the competitor's root gone
    /// (`Tracker.Competitor.standing`).
    #[must_use]
    pub fn standing(&self) -> bool {
        !self.gone
    }
}
/// Acts supplied by the host, including its clock and spend guard.
///
/// `#[non_exhaustive]` (bsv-stack-lean `docs/DECISIONS-2026-10-19.md`
/// 28.8.1 (c)): a later minor may add an act, so a host's match outside this
/// crate carries a wildcard arm.
///
/// ```compile_fail,E0004
/// use bsv_tracker::HostAction;
/// fn kind(action: &HostAction) -> u8 {
///     match action {
///         HostAction::Build => 0,
///         HostAction::Abandon => 1,
///         HostAction::SpendAttempt => 2,
///         HostAction::Tick(_) => 3,
///     }
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum HostAction {
    /// The host built the transaction.
    Build,
    /// The host abandons the transaction.
    Abandon,
    /// The host is about to spend an output of the transaction. It writes
    /// [`Reask::Spend`] on a `Mined` or a `Conflicted` word, where a recheck
    /// has something to re-read, and leaves every other state as it was.
    SpendAttempt,
    /// The host's clock reads this time. On an `Announced` or `Seen` word with
    /// no clock ([`State::last_hint_at`]) it starts the clock and asks
    /// nothing; else it writes [`Reask::Age`], or [`Reask::Reannounce`] on a
    /// `Handed` word, where one age threshold has passed.
    Tick(Timestamp),
    /// The bytes are about to leave for the named instance, at the host's
    /// time `at`: fed, and its result stored, before the post leaves. From
    /// `Unknown`, `Built` and `Handed` it writes `Handed` with the instance on
    /// [`State::handed_to`] (added, or its time renewed in its place) and
    /// clears a pending [`Reask::Reannounce`]; an `Abandoned` state is left
    /// whole (an abandoned template is never announced); on any other word it
    /// writes no word and only clears a pending `Reannounce`.
    /// `Tracker.HostAction.handOver`.
    HandOver {
        /// The instance the bytes are handed to.
        instance: String,
        /// The host's time of the post.
        at: Timestamp,
    },
    /// The host's reduction found that the named instance answered and keeps
    /// nothing: from `Handed` the instance leaves the list, and the word
    /// returns to `Built` when the list is empty. Every other word is
    /// untouched: one instance's refusal does not unsay another's take.
    /// `Tracker.HostAction.discharge`.
    Discharge {
        /// The instance, compared with the hand-over's `instance`.
        instance: String,
    },
    /// The end of a received payment's hold: `Unknown`, `Built` and `Handed`
    /// read `Abandoned`, the list emptied and a pending
    /// [`Reask::Reannounce`] cleared; every other word is untouched. The crate
    /// cannot see where a transaction came from: this is the act of a payment
    /// the host received, never of a transaction of its own.
    /// `Tracker.HostAction.endHold`.
    EndHold,
}
/// One input to `Tracker.step`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Input {
    /// Evidence that may write a chain word.
    Evidence(Evidence),
    /// A broadcaster's hint, which never writes a chain word.
    Hint(Hint),
    /// An act of the host.
    Host(HostAction),
}
/// A value for the host to execute; the crate never fetches anything.
///
/// `#[non_exhaustive]` (bsv-stack-lean `docs/DECISIONS-2026-10-19.md`
/// 28.8.1 (c)): a later minor may add a kind, so a host's match outside this
/// crate carries a wildcard arm. A re-ask of a kind the host does not name is
/// kept and surfaced by [`Reask::label`], never dropped by a wildcard arm.
///
/// ```compile_fail,E0004
/// use bsv_tracker::Reask;
/// fn kind(reask: &Reask) -> u8 {
///     match reask {
///         Reask::Reorg { .. } => 0,
///         Reask::Fork { .. } => 1,
///         Reask::Hint(_) => 2,
///         Reask::ProofFailed { .. } => 3,
///         Reask::Recheck => 4,
///         Reask::Age => 5,
///         Reask::Spend => 6,
///     }
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Reask {
    /// The root moved: the active header at the mined height no longer
    /// carries the stored proof's root, so the word is stale; fetch a fresh
    /// proof. After a chain event a host fetches only for these, a few a pass;
    /// the pacing is the host's.
    Reorg {
        /// The reorg's fork height when a reorg's recheck found the root
        /// moved; otherwise the mined height (an invalidation, a recheck).
        fork_height: Height,
    },
    /// A fork, or a version-2 split, at or below the mined height; the word
    /// is suspect. A split reuses this re-ask with its `forkHeight`: the host's
    /// act, a recheck at its depth rule, is the same for both.
    Fork {
        /// The height at which the branches diverge (a split's `fork_height`).
        height: Height,
    },
    /// A hint that disagrees with the word; reconcile it.
    Hint(Hint),
    /// A proof or competitor proof failed its check.
    ProofFailed {
        /// The height the failed proof named.
        height: Height,
    },
    /// Recheck the mined word against the current headers.
    Recheck,
    /// An `Announced` or `Seen` word whose clock ([`State::last_hint_at`]) is
    /// one age threshold old. The host carries it out as one act: it asks for
    /// the proof by the transaction's id, then posts the bytes once to each
    /// instance it names, unless the ask brought a path of this transaction
    /// that checks against its headers. It stands beside those two words and
    /// no other. `Tracker.Reask.age`.
    Age,
    /// The host is about to spend; recheck before it does. Written on a
    /// `Mined` or a `Conflicted` word alone.
    Spend,
    /// A `Handed` word whose oldest hand-over is one age threshold old: post
    /// the bytes again to each instance of [`State::handed_to`]. Never a proof
    /// request, and never [`Reask::Age`]. It stands beside `Handed` and no
    /// other word: the next [`HostAction::HandOver`] clears it, and so does
    /// every input that takes the word out of `Handed`.
    /// `Tracker.Reask.reannounce`.
    Reannounce,
    /// Every competitor's root is gone from the host's headers: the
    /// `conflicted` word has returned to the word held before the conflict
    /// ([`State::prior`]). Fetch the tracked transaction's proof and the
    /// named competitors' proofs again. Written only under
    /// [`Params::doors`]. `Tracker.Reask.competitorGone`.
    CompetitorGone {
        /// The competitors the `conflicted` word named before it returned.
        competitors: Vec<TxId>,
    },
}
impl Reask {
    /// Every kind's word, in declaration order, which is the order of the
    /// compact form's re-ask tags (tag `i` is `LABELS[i]`). A word never
    /// changes and is never reused; a later minor only appends.
    pub const LABELS: &'static [&'static str] = &[
        "reorg",
        "fork",
        "hint",
        "proof_failed",
        "recheck",
        "age",
        "spend",
        "reannounce",
        "competitor_gone",
    ];
    /// The kind's stable word, the payload not in it: `reorg` for
    /// `Reorg { fork_height: 10 }`, `hint` for any `Hint(_)`.
    #[must_use]
    pub fn label(&self) -> &'static str {
        match self {
            Self::Reorg { .. } => "reorg",
            Self::Fork { .. } => "fork",
            Self::Hint(_) => "hint",
            Self::ProofFailed { .. } => "proof_failed",
            Self::Recheck => "recheck",
            Self::Age => "age",
            Self::Spend => "spend",
            Self::Reannounce => "reannounce",
            Self::CompetitorGone { .. } => "competitor_gone",
        }
    }
}
/// The host's parameters: one host, one set for an act.
///
/// `#[non_exhaustive]`: build them with [`Params::new`], which takes what a
/// host must say (the age threshold and the spend depth) and defaults the
/// rest; set a later field by assignment or by its `with_` method. A later
/// minor adds a field with a default here and breaks no host.
///
/// ```compile_fail,E0639
/// let _ = bsv_tracker::Params { age_threshold: 60, spend_depth: 1, bound: None, versions: vec![1, 2] };
/// ```
///
/// ```
/// let params = bsv_tracker::Params::new(60, 1).with_bound(Some(4));
/// assert_eq!((params.spend_depth, params.bound), (1, Some(4)));
/// assert_eq!(params.versions, [1, 2]);
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Params {
    /// Seconds after which an announced or seen word is re-asked, counted
    /// from its clock ([`State::last_hint_at`]).
    pub age_threshold: Timestamp,
    /// The feed's named number: the most split keys the header service's
    /// contract says it can have open at once, as the host was told it.
    /// `None` until the feed names one, and `None` is no check: the host of
    /// today, row for row.
    ///
    /// With a number, a host whose open keys pass it after any row treats the
    /// feed as out of its contract: [`doubts::step_checked`] and
    /// [`doubts::run_checked`] answer [`doubts::Checked::Out`]. The number is
    /// the host's own and is never read from a snapshot or a feed row: a check
    /// against a number the checked party sends checks nothing. The tracker's
    /// reducer does not read it. The stack's `StartParams.bound`
    /// (`lean/Headers/Host.lean` section 12).
    ///
    /// [`doubts::step_checked`]: crate::doubts::step_checked
    /// [`doubts::run_checked`]: crate::doubts::run_checked
    /// [`doubts::Checked::Out`]: crate::doubts::Checked::Out
    pub bound: Option<u32>,
    /// The depth a `mined` word must have before a coin of the transaction is
    /// spendable with no application rule: the block at its height counts
    /// one, each height above it to the tip one more. The host sets it once,
    /// when it builds its parameters, and [`doubts::spendable_eff`] and
    /// [`doubts::spendable_c`] read it:
    /// it is never a number a caller passes per call. No floor is applied
    /// here: a depth of 0 passes a `mined` word whose root the headers carry
    /// even under an open split, as the Lean's guard does; a host's floor of
    /// 1 is the host's. The tracker's reducer does not read it. The stack's
    /// `Params.spendDepth` (`lean/Tracker.lean`).
    ///
    /// [`doubts::spendable_eff`]: crate::doubts::spendable_eff
    /// [`doubts::spendable_c`]: crate::doubts::spendable_c
    pub spend_depth: u64,
    /// The row versions the host's decoder reads, against which a served
    /// snapshot's folding decoder is checked ([`doubts::accepts`]). Defaults
    /// to [`Params::VERSIONS`], the versions [`decode_envelope`] reads. The
    /// stack's `StartParams.versions` (`lean/Headers/Host.lean` section 12).
    ///
    /// [`doubts::accepts`]: crate::doubts::accepts
    /// [`decode_envelope`]: crate::decode_envelope
    pub versions: Vec<u64>,
    /// Which of the two machines the host runs: one switch for two doors.
    ///
    /// `false`, the default, is the latch (`Tracker.step`): a dead word stays
    /// dead. A `conflicted` word stays under every chain event and recheck
    /// and leaves only by its own checked proof or a node's `rejected`; an
    /// `abandoned` word stays under every hint.
    ///
    /// `true` is the machine with the doors (`Tracker.stepRecheck`), the
    /// latch on every input but these:
    ///
    /// - **The conflict's door.** A chain event that names a standing
    ///   competitor on a `conflicted` word's record ([`State::rivals`]), and
    ///   an executed [`Evidence::Recheck`] on that word, read the host's
    ///   header at each standing competitor's height. When every competitor's
    ///   root is gone, the word returns to the word held before the conflict
    ///   ([`State::prior`]), a `seen` as `announced`, with
    ///   [`Reask::CompetitorGone`]; a competitor a node's verdict named never
    ///   leaves this way.
    /// - **The take's door.** A hint that a broadcaster or a courier holds
    ///   the transaction ([`HintStatus::Accepted`],
    ///   [`HintStatus::MempoolPresent`], [`HintStatus::Seen`]) moves an
    ///   `abandoned` word as it moves a `built` one, to `announced` or
    ///   `seen`, and marks the state [`State::retaken`]. No other hint and no
    ///   hand-over moves `abandoned`, and no take moves `rejected` or
    ///   `conflicted`.
    ///
    /// **What a host owes when it turns the doors on**, three things:
    ///
    /// - It delivers a take to an `abandoned` row, so it loads that row when
    ///   a hint names it.
    /// - When a word comes back it locks the transaction's free inputs again,
    ///   in the same write that stores the word: after a take, and after
    ///   every return from a conflict to a word that is neither `abandoned`
    ///   nor `rejected`, which [`State::retaken`] does not mark. An input
    ///   another live action has taken meanwhile stays with that action; if
    ///   that action ends without being mined, the input passes to the
    ///   transaction that came back while that one is live, with no moment in
    ///   between when it is free.
    /// - While another live action holds one of its inputs, it does not offer
    ///   the change of a transaction that reads [`State::retaken`], or of one
    ///   that came back from a conflict: [`State::rivals`] is not empty and
    ///   the word is neither `conflicted` nor `mined`.
    ///
    /// "Another action" is any user's in the store, not only the same user's.
    ///
    /// The host never posts an ended transaction again by itself, and starts
    /// no timer on it but the askings for its own proof that the changelog's
    /// Hosts list names; it still carries out any re-ask the machine writes
    /// there (a claimed block asks for the proof). A host that cannot do all
    /// of it leaves the doors off.
    pub doors: bool,
}
impl Params {
    /// The row versions [`decode_envelope`](crate::decode_envelope) reads: 1,
    /// and 2 for the split kinds.
    pub const VERSIONS: [u64; 2] = [1, 2];

    /// The parameters a host must say: the age threshold, in the clock's
    /// seconds, and the spend depth. The feed's named number is absent (no
    /// check, today's host), the row versions are [`Params::VERSIONS`] and
    /// the machine is the latch ([`Params::doors`] is `false`).
    #[must_use]
    pub fn new(age_threshold: Timestamp, spend_depth: u64) -> Self {
        Self {
            age_threshold,
            bound: None,
            spend_depth,
            versions: Self::VERSIONS.to_vec(),
            doors: false,
        }
    }

    /// The same parameters with the feed's named number `bound`.
    #[must_use]
    pub fn with_bound(mut self, bound: Option<u32>) -> Self {
        self.bound = bound;
        self
    }

    /// The same parameters with the spend depth `spend_depth`.
    #[must_use]
    pub fn with_spend_depth(mut self, spend_depth: u64) -> Self {
        self.spend_depth = spend_depth;
        self
    }

    /// The same parameters with the row versions `versions`.
    #[must_use]
    pub fn with_versions(mut self, versions: Vec<u64>) -> Self {
        self.versions = versions;
        self
    }

    /// The same parameters with the machine [`Params::doors`] names: `true`
    /// for the machine with the doors, `false` for the latch.
    #[must_use]
    pub fn with_doors(mut self, doors: bool) -> Self {
        self.doors = doors;
        self
    }
}
/// The complete private state of one transaction.
///
/// Two states are equal when every field is, the measured length
/// ([`State::tx_len`]) among them: a measured state and an unmeasured one are
/// not equal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct State {
    txid: TxId,
    word: Word,
    evidence: Option<Arc<CheckedProof>>,
    suspect: bool,
    hints: Vec<Hint>,
    last_hint_at: Option<Timestamp>,
    reask: Option<Reask>,
    handed_to: Vec<HandedTo>,
    rivals: Vec<Competitor>,
    prior: Option<Word>,
    tx_len: Option<u64>,
    retaken: bool,
    unsaid_at: Option<Timestamp>,
}
impl State {
    /// Birth with no chain claim or stored evidence, as in `Tracker.State.init`.
    /// A state born from a txid is unmeasured: [`State::tx_len`] reads `None`
    /// until the host hands the transaction's bytes ([`State::measure`]).
    pub fn new(txid: impl Into<TxId>) -> Self {
        Self::born(txid.into().to_ascii_lowercase(), None)
    }
    /// Birth from the transaction's serialized bytes: the txid is their hash
    /// (the double SHA-256, reversed, as 64 lowercase hex digits),
    /// [`State::tx_len`] is their count, and the word is `Unknown` with no
    /// stored evidence. The bytes are hashed and counted, never decoded, and
    /// this never fails: any bytes hash to some txid, and the host compares
    /// [`State::txid`] with the txid it expects.
    ///
    /// A transaction of exactly 64 bytes is never taken as proven by a merkle
    /// path: a state measured at [`AMBIGUOUS_TX_LEN`] is tracked like any
    /// other and takes no proof, so it never reads `mined`.
    ///
    /// Ahead of the Lean: bsv-stack-lean `lean/Tracker.lean` at `9a727a64`
    /// has no measured birth yet (`State.init` with the field `txLen` set is
    /// its mirror when it lands).
    ///
    /// ```
    /// use bsv_tracker::{State, Word, AMBIGUOUS_TX_LEN};
    /// let state = State::measured(&[0x5a; 64]);
    /// assert_eq!(state.tx_len(), Some(AMBIGUOUS_TX_LEN));
    /// assert_eq!(state.word(), &Word::Unknown);
    /// ```
    #[must_use]
    pub fn measured(tx_bytes: &[u8]) -> Self {
        let (txid, len) = crate::evidence::digest(tx_bytes);
        Self::born(txid, Some(len))
    }
    /// A birth: the txid already in its lowercase form.
    pub(crate) fn born(txid: TxId, tx_len: Option<u64>) -> Self {
        Self {
            txid,
            word: Word::Unknown,
            evidence: None,
            suspect: false,
            hints: vec![],
            last_hint_at: None,
            reask: None,
            handed_to: vec![],
            rivals: vec![],
            prior: None,
            tx_len,
            retaken: false,
            unsaid_at: None,
        }
    }
    /// The host's tracked transaction.
    #[must_use]
    pub fn txid(&self) -> &str {
        &self.txid
    }
    /// The current word. It is immutable outside the transition function.
    #[must_use]
    pub fn word(&self) -> &Word {
        &self.word
    }
    /// The retained record, including when the word has become stale.
    #[must_use]
    pub fn evidence(&self) -> Option<&CheckedProof> {
        self.evidence.as_deref()
    }
    /// Whether an unresolved fork requires a header recheck before acting.
    #[must_use]
    pub fn suspect(&self) -> bool {
        self.suspect
    }
    /// Observations in newest received order, matching the Lean list.
    #[must_use]
    pub fn hints(&self) -> &[Hint] {
        &self.hints
    }
    /// The age clock (`Tracker.State.lastHintAt`): the time of the hint that
    /// last moved the word. A hint that leaves the word where it was restarts
    /// nothing, whatever it says and however often it is heard. A return from
    /// a conflict empties it, and a tick that finds an `Announced` or `Seen`
    /// word with no clock starts it at its own time. The name is older than
    /// the rule and is kept.
    #[must_use]
    pub fn last_hint_at(&self) -> Option<Timestamp> {
        self.last_hint_at
    }
    /// The time of the hint that last un-said `seen`
    /// (`Tracker.State.unsaidAt`): some instance's newest word was `seen`
    /// before it, and after it no instance's is. `None` until such a hint,
    /// and nothing but such a hint writes it. The age re-ask never reads it;
    /// [`State::replacement_allowed`] does.
    #[must_use]
    pub fn unsaid_at(&self) -> Option<Timestamp> {
        self.unsaid_at
    }
    /// Whether the host may open a replacement spend of this transaction's
    /// inputs at `now` (`Broadcaster.replacementAllowed`). All three hold:
    ///
    /// - the word is `Announced` or `Seen` and its clock
    ///   ([`State::last_hint_at`]) is one age threshold old;
    /// - no instance's newest word is `seen`;
    /// - the last un-saying ([`State::unsaid_at`]) is one age threshold old,
    ///   or there is none and the word is not `Seen`. A `Seen` word with none
    ///   is a `seen` that still stands, whatever hints the state holds, and
    ///   is refused at every moment.
    ///
    /// It answers from the state alone and moves nothing. A return from a
    /// conflict empties the clock, so it answers `false` until a tick has
    /// started the clock and one threshold has passed since. So does a row
    /// an earlier release stored after such a return, whose clock
    /// [`State::from_compact`] empties.
    #[must_use]
    pub fn replacement_allowed(&self, params: &Params, now: Timestamp) -> bool {
        self.age_due(params, now)
            && !seen_stands(&self.hints)
            && match self.unsaid_at {
                Some(_) => aged(self.unsaid_at, params, now),
                None => self.word != Word::Seen,
            }
    }
    /// The next re-ask, which the host must execute and feed back. There is
    /// one slot and it holds the newest: a host carries out a pending re-ask
    /// before it feeds the next input, since a step may replace it.
    #[must_use]
    pub fn reask(&self) -> Option<&Reask> {
        self.reask.as_ref()
    }
    /// The instances the bytes were handed to and not discharged, each with
    /// the time of its hand-over, in the order of each instance's earliest
    /// hand-over (`Tracker.State.handedTo`). Not empty while the word is
    /// [`Word::Handed`] (`handedNamed_run`); emptied by evidence that writes
    /// `Mined` or `Rejected`, by a hint that raises the word and by
    /// [`HostAction::EndHold`]; kept under a `Conflicted` word that was
    /// `Handed`. A host stores it by [`HandedTo`]'s serde form.
    #[must_use]
    pub fn handed_to(&self) -> &[HandedTo] {
        &self.handed_to
    }
    /// The record of the conflict (`Tracker.State.rivals`), the newest at the
    /// front: each competitor a checked competitor's proof or a node's
    /// `conflicted` verdict put on it, beside and never in
    /// [`State::evidence`]. A conflict that begins starts its own record; a
    /// later competitor joins it while the word is `conflicted`. Kept, with
    /// its marks, after the word leaves `conflicted`.
    #[must_use]
    pub fn rivals(&self) -> &[Competitor] {
        &self.rivals
    }
    /// The word held when the conflict began (`Tracker.State.prior`), or
    /// `None` before any conflict. Never `Mined` and never `Conflicted`. The
    /// latch reads it nowhere; under [`Params::doors`] a
    /// conflict whose every competitor's root is gone returns to it, a
    /// `Seen` as `Announced`.
    #[must_use]
    pub fn prior(&self) -> Option<&Word> {
        self.prior.as_ref()
    }
    /// Whether a take ever brought this transaction back from `abandoned`
    /// (`Tracker.State.retaken`). The take's door ([`Params::doors`]) alone
    /// writes it, and nothing clears it: with the doors off it is `false`
    /// for good.
    ///
    /// The host's offer reads it: while the transaction was `abandoned` its
    /// inputs were free, so another live action, any user's in the store, may
    /// hold one now, and until that action is dead or this one is mined, the
    /// change of this transaction is not offered. The host locks the inputs
    /// that are still free again, in the same write that stores the word. It
    /// owes both for a word that came back from a conflict too, which this
    /// mark does not show ([`Params::doors`] has the whole list). It is of
    /// the hint tier, as the word it comes with: two hosts with the same
    /// evidence may differ in it.
    ///
    /// The compact form keeps it. A host that stores inputs and replays them
    /// instead stores an end ([`HostAction::Abandon`],
    /// [`HostAction::EndHold`]) in its order among the takes: a replay
    /// without the end reads `false` here, with no other sign.
    #[must_use]
    pub fn retaken(&self) -> bool {
        self.retaken
    }
    /// The transaction's measured length in bytes, or `None` where the host
    /// never handed the bytes. It is written only from bytes the crate hashed
    /// to this state's txid ([`State::measured`], [`State::measure`],
    /// [`Tracker::track_bytes`](crate::Tracker::track_bytes)), never from a
    /// length a host states, and once written it does not change.
    ///
    /// A transaction of exactly 64 bytes is never taken as proven by a merkle
    /// path: a state that reads `Some(AMBIGUOUS_TX_LEN)` takes no proof, and
    /// its host asks none for it.
    ///
    /// Ahead of the Lean: the field's name there is `State.txLen`, which
    /// bsv-stack-lean `lean/Tracker.lean` at `9a727a64` does not hold yet.
    #[must_use]
    pub fn tx_len(&self) -> Option<u64> {
        self.tx_len
    }
    /// Hand the transaction's serialized bytes to a state born without them,
    /// so that it holds its measured length ([`State::tx_len`]). The bytes
    /// are hashed and counted, never decoded.
    ///
    /// - Bytes that hash to another txid: [`CheckError::TxidMismatch`], the
    ///   state left whole (no re-ask is written: this is not a proof).
    /// - A state already measured at the same length: `Ok`, nothing moves.
    /// - A state already measured at another length:
    ///   [`CheckError::LengthMismatch`], the state left whole.
    /// - An unmeasured state: the length is written. Off 64 bytes nothing
    ///   else moves, whatever the word.
    ///
    /// # The fault road
    ///
    /// A transaction of exactly 64 bytes is never taken as proven by a merkle
    /// path. When the measure taken here is [`AMBIGUOUS_TX_LEN`] and the
    /// state held a proof, the proof is unsaid AND the fault is returned: the
    /// length is written, the stored record is dropped ([`State::evidence`]
    /// reads `None`), a `Mined` or `Stale` word reads `Unknown` with the
    /// suspect mark and the re-ask cleared, any other word keeps its word and
    /// its re-ask, and the call answers
    /// `Err(`[`CheckError::AmbiguousLength`]`)`. So this one fault, from this
    /// call, means the state has moved; the other two leave it whole.
    ///
    /// This is a fault, never a transition a host may lean on. It is reached
    /// only when the state took its proof unmeasured (a state born from a
    /// txid, or a row restored from version 1 bytes) and the bytes handed
    /// later are 64 long. The Lean's machine has no such step: there the
    /// length a host gives for a transaction is a hypothesis (the host's
    /// statement is true), and this is what the crate does when that
    /// hypothesis is found broken.
    ///
    /// Ahead of the Lean: bsv-stack-lean `lean/Tracker.lean` at `9a727a64`
    /// has no measure yet.
    ///
    /// # Errors
    ///
    /// [`CheckError::TxidMismatch`], [`CheckError::LengthMismatch`] and, on
    /// the fault road above, [`CheckError::AmbiguousLength`].
    pub fn measure(&mut self, tx_bytes: &[u8]) -> Result<(), CheckError> {
        let (txid, len) = crate::evidence::digest(tx_bytes);
        if txid != self.txid {
            return Err(CheckError::TxidMismatch);
        }
        self.take_len(len)
    }

    /// The arms of [`State::measure`] after the txid: a length measured from
    /// bytes of this transaction, or held for it by a
    /// [`Tracker`](crate::Tracker) across a restore.
    pub(crate) fn take_len(&mut self, len: u64) -> Result<(), CheckError> {
        match self.tx_len {
            Some(held) if held == len => return Ok(()),
            Some(held) => {
                return Err(CheckError::LengthMismatch {
                    measured: held,
                    offered: len,
                })
            }
            None => self.tx_len = Some(len),
        }
        if len == AMBIGUOUS_TX_LEN && self.holds_a_proof() {
            self.unsay();
            return Err(CheckError::AmbiguousLength);
        }
        Ok(())
    }

    /// Whether a proof was taken for this transaction and still shows: a
    /// stored record, or a word only a proof writes. The record is the
    /// tracked transaction's own wherever it sits; a competitor's proof is
    /// never kept on it, so a `conflicted` word written by a competitor's
    /// proof holds none of ours.
    fn holds_a_proof(&self) -> bool {
        self.evidence.is_some() || matches!(self.word, Word::Mined(_) | Word::Stale)
    }

    /// Unsay a proof taken for a transaction measured at 64 bytes: the record
    /// is dropped; a `Mined` or `Stale` word reads `Unknown`, its mark and
    /// its re-ask cleared; any other word keeps its word and its re-ask.
    fn unsay(&mut self) {
        self.evidence = None;
        if matches!(self.word, Word::Mined(_) | Word::Stale) {
            self.word = Word::Unknown;
            self.suspect = false;
            self.reask = None;
        }
    }
    /// The compact byte form (bsv-stack-lean #92), version 4: a version byte,
    /// the txid, the word, the evidence, the suspect mark, the hints, the last
    /// hint time, the re-ask, the instances of [`State::handed_to`], the
    /// record of a conflict ([`State::rivals`]), the word held when it began
    /// ([`State::prior`]), the measured length ([`State::tx_len`]), the mark
    /// of [`State::retaken`] and [`State::unsaid_at`]. The layout is in the
    /// source of `src/compact.rs`; the version byte changes when the layout does, so a later release tells an
    /// earlier layout from its own rather than misreading it.
    #[must_use]
    pub fn to_compact(&self) -> Vec<u8> {
        crate::compact::encode(&crate::compact::Fields {
            txid: &self.txid,
            word: &self.word,
            evidence: self.evidence.as_deref(),
            suspect: self.suspect,
            hints: &self.hints,
            last_hint_at: self.last_hint_at,
            reask: self.reask.as_ref(),
            handed_to: &self.handed_to,
            rivals: &self.rivals,
            prior: self.prior.as_ref(),
            tx_len: self.tx_len,
            retaken: self.retaken,
            unsaid_at: self.unsaid_at,
        })
    }
    /// Restore a state from [`State::to_compact`]'s bytes.
    ///
    /// The rule: a restored `mined` word is still suspect until its proof is
    /// re-checked against the host's headers. [`CheckedProof`] has no
    /// deserializer, because bytes are not a check: the chain may have moved
    /// while the state was stored. So the stored proof comes back as the
    /// record (its path reduces for this txid to the stored root, which equals
    /// the stored header's root), the word comes back `mined` on that record,
    /// and the state is marked [`suspect`](State::suspect) with
    /// [`Reask::Recheck`] due when no other re-ask was pending. A
    /// [`Tracker`](crate::Tracker) holding it rechecks it on the next tip,
    /// as it does any suspect word; a host holding the state alone feeds
    /// [`Evidence::Recheck`] before it serves the inclusion.
    ///
    /// The record of a conflict and the prior word return exactly: a
    /// competitor's checked proof comes back as its record, held together
    /// but not checked against any headers, and its competitor is not marked
    /// suspect. A host under [`Params::doors`] that wants the
    /// record read against today's headers feeds [`Evidence::Recheck`]. A
    /// version 1 row restores with an empty record and no prior word, which
    /// alone never leaves `conflicted` by a recheck; a competitor or a
    /// verdict that joins it puts the row's own competitors on the record as
    /// named, so they never leave either. A row that names nobody (its list
    /// empty once read without the tracked transaction) has none to put
    /// there: if a competitor's checked proof joins it and that block is then
    /// reorganised away, the word returns to `unknown` under
    /// [`Params::doors`], with [`State::retaken`] unmoved, and the host locks
    /// the transaction's free inputs again in the same write.
    ///
    /// The tracked transaction is never its own competitor: where a stored
    /// `conflicted` word lists the state's own txid, in any case, the list
    /// is read without it. A row whose record holds that txid too, as an
    /// earlier prerelease wrote from a node's verdict that named the
    /// transaction itself, is refused.
    ///
    /// [`State::retaken`] returns from a row of version 3 or later; a row of
    /// version 1 or 2 was written before the take's door and restores
    /// `false`. [`State::unsaid_at`] returns from a version 4 row; an earlier
    /// row restores `None`, so a `seen` word it held is a `seen` that still
    /// stands to [`State::replacement_allowed`].
    ///
    /// A stored [`Reask::Age`] beside any word but `announced` and `seen` is
    /// dropped, and so is a stored [`Reask::Reannounce`] beside any word but
    /// `handed`, from a row of any version: an earlier release left them
    /// there, and no step writes them there now.
    ///
    /// The clock ([`State::last_hint_at`]) of an `announced` or `seen` word
    /// whose record is not empty and holds nobody standing is emptied, from a
    /// row of version 1 to 3: the word came back from a conflict, and an
    /// earlier release kept the clock through that return. The next tick
    /// starts it.
    ///
    /// The measured length returns as it was written: a row of version 2 or
    /// later restores [`State::tx_len`], and a version 1 row restores
    /// unmeasured.
    /// A `mined` row of version 1 was written before the crate measured a
    /// transaction; it restores `mined` as before and nothing more is asked
    /// of it, and a host that later hands its bytes meets
    /// [`State::measure`]'s rules.
    ///
    /// Every other field returns exactly: a state this release wrote restores
    /// equal to itself where its word is not `mined`, or where it was already
    /// suspect with a re-ask pending, and a restored state writes bytes that
    /// restore equal to it.
    ///
    /// # Errors
    ///
    /// [`CompactError::UnknownVersion`] for a version this crate does not
    /// read (it reads 1 to 4; a version 1 row restores with no instance),
    /// [`CompactError::Truncated`], [`CompactError::TrailingBytes`] and
    /// [`CompactError::Malformed`] for bytes the encoder never writes (a
    /// `mined` word with no stored proof among them), and
    /// [`CompactError::Evidence`] for a stored proof that does not hold
    /// together, or that stands beside a measured length of 64 bytes
    /// ([`CheckError::AmbiguousLength`]); and for a competitor on the record
    /// that is the tracked transaction or whose proof is another's
    /// ([`CheckError::TxidMismatch`]), that holds a length of 64, or whose
    /// stored proof does not hold together.
    pub fn from_compact(bytes: &[u8]) -> Result<Self, CompactError> {
        let parts = crate::compact::decode(bytes)?;
        let evidence = parts.evidence.map(Arc::new);
        let mined = parts.word.is_none();
        let word = if let Some(word) = parts.word {
            word
        } else {
            let checked = evidence
                .as_ref()
                .ok_or(CompactError::Malformed("mined word with no stored proof"))?;
            Word::Mined(Mined {
                checked: Arc::clone(checked),
            })
        };
        let mut state = Self {
            txid: parts.txid,
            word,
            evidence,
            suspect: parts.suspect,
            hints: parts.hints,
            last_hint_at: parts.last_hint_at,
            reask: parts.reask,
            handed_to: parts.handed_to,
            rivals: parts.rivals,
            prior: parts.prior,
            tx_len: parts.tx_len,
            retaken: parts.retaken,
            unsaid_at: parts.unsaid_at,
        };
        // An earlier release left the two acts that post beside words they
        // are not owed on: dropped here, before the recheck of `mined`.
        if !state.in_hint_tier() && state.reask == Some(Reask::Age) {
            state.reask = None;
        }
        if state.word != Word::Handed {
            state.clear_reannounce();
        }
        // An earlier release kept the clock through a return from a conflict,
        // which `recheck_conflict` empties: the record it leaves, not empty
        // and nobody on it standing, is the mark.
        if parts.version < 4
            && state.in_hint_tier()
            && !state.rivals.is_empty()
            && !state.rivals.iter().any(Competitor::standing)
        {
            state.last_hint_at = None;
        }
        if mined {
            state.suspect = true;
            state.reask.get_or_insert(Reask::Recheck);
        }
        Ok(state)
    }
    /// Execute one Lean transition. Proof and header failures retain the word
    /// and record the re-ask before returning an error to the host.
    ///
    /// A transaction of exactly 64 bytes is never taken as proven by a merkle
    /// path: a state measured at [`AMBIGUOUS_TX_LEN`] ([`State::tx_len`])
    /// answers every [`Evidence::Proof`] for its txid with
    /// [`CheckError::AmbiguousLength`] and is left whole, with no re-ask
    /// written (a re-ask is an order to fetch, and no fetch helps). Any other
    /// measured state takes a proof of its own length alone; an unmeasured
    /// state is measured by a proof built from bytes, takes a stated one on
    /// the host's word, and refuses a record's proof, which carries no
    /// length. A competitor's proof is judged by the competitor's own
    /// length, read from its bytes.
    ///
    /// # Errors
    ///
    /// The [`CheckError`] of a proof, competitor, chain event or recheck whose
    /// check fails; the word is kept and the re-ask recorded.
    /// [`CheckError::AmbiguousLength`] for a proof offered to a state
    /// measured at 64 bytes; nothing is recorded.
    /// [`CheckError::LengthMismatch`] for a proof of another length than the
    /// state's measure, and [`CheckError::Unmeasured`] for a proof with no
    /// length an unmeasured state can read or a competitor's proof not built
    /// from its bytes: the word and the record kept, the re-ask recorded.
    ///
    /// # The two machines
    ///
    /// [`Params::doors`] names the machine. Off, the default, it is the latch
    /// (`Tracker.step`): a `Conflicted` word stays as it is under every chain
    /// event and recheck, and an `Abandoned` word under every hint. On, it is
    /// the machine with the doors (`Tracker.stepRecheck`), and every input
    /// neither door takes is the latch's step.
    ///
    /// The take's door: an `Abandoned` word meeting a hint that a broadcaster
    /// or a courier holds the transaction ([`HintStatus::Accepted`],
    /// [`HintStatus::MempoolPresent`], [`HintStatus::Seen`]) reads what that
    /// hint gives a `Built` word, the hint is recorded as any hint is, and
    /// [`State::retaken`] is `true` from then on. Nothing else moves.
    ///
    /// The conflict's door: a `Conflicted` word meeting an
    /// [`Evidence::Chain`] or an [`Evidence::Recheck`] goes through the
    /// recheck of the conflict.
    /// The recheck reads the host's header at the height of each standing
    /// competitor that carries a proof, one read each, and nothing more: a
    /// header there with another root than the competitor's marks it gone,
    /// and no header (or a headers fault) is not gone (fail closed). Every
    /// competitor gone: the word returns to the word held before the
    /// conflict ([`State::prior`]), a `Seen` as `Announced`, with
    /// [`Reask::CompetitorGone`] naming the word's competitors, the record
    /// kept with its marks, the suspect mark cleared, the age clock emptied
    /// ([`State::last_hint_at`]), and the instances kept only when the word
    /// returned to is `Handed`. A standing competitor
    /// unanswered: `Conflicted` on the standing ones with [`Reask::Recheck`],
    /// the suspect mark as it was, and the fault of the unanswered competitor
    /// nearest the front ([`CheckError::Unavailable`] or
    /// [`CheckError::Headers`]). Else `Conflicted` on the standing ones, the
    /// marks cleared. An empty record (a `Conflicted` row restored from
    /// version 1 bytes) is never read and never leaves this way, nor does a
    /// competitor a node's verdict named, which has no root to lose.
    ///
    /// What starts the recheck is a row of the feed, never a timer: a reorg
    /// at or below a standing competitor's height, an invalidation of the
    /// header a competitor was checked against, and a tip on a word a fork
    /// (or a split) at or below one marked suspect; a resolved split at or
    /// below one rechecks a marked word, as it does a `Mined` one.
    pub fn step<H: Headers + ?Sized>(
        &mut self,
        params: &Params,
        headers: &H,
        input: Input,
    ) -> Result<(), CheckError> {
        if params.doors && matches!(self.word, Word::Conflicted { .. }) {
            match &input {
                Input::Evidence(Evidence::Chain(event)) => {
                    return self.on_chain_conflict(headers, event);
                }
                Input::Evidence(Evidence::Recheck) => return self.recheck_conflict(headers),
                _ => {}
            }
        }
        // `Tracker.onTakeBack`: here and never in `on_hint`, which the latch
        // shares. A host of the latch does not lock the coins of a word that
        // comes back, and would offer them twice.
        if params.doors && self.word == Word::Abandoned {
            if let Input::Hint(hint) = &input {
                if hint.status.is_take() {
                    self.word = Word::Built;
                    self.on_hint(hint.clone());
                    self.retaken = true;
                    return Ok(());
                }
            }
        }
        match input {
            Input::Hint(hint) => self.on_hint(hint),
            Input::Host(action) => self.on_host(params, &action),
            Input::Evidence(Evidence::Proof(proof)) => self.on_proof(headers, proof)?,
            Input::Evidence(Evidence::Competitor(proof)) => self.on_competitor(headers, proof)?,
            Input::Evidence(Evidence::Chain(event)) => self.on_chain(headers, &event)?,
            Input::Evidence(Evidence::Verdict(verdict)) => self.on_verdict(verdict),
            Input::Evidence(Evidence::Recheck) => self.recheck(headers, None)?,
        }
        Ok(())
    }

    fn on_hint(&mut self, hint: Hint) {
        let before = self.word.clone();
        match (&self.word, &hint.status) {
            // A node we did not broadcast through holds the bytes, so someone
            // announced it; the chain has no author (ruling (2), bsv-stack-lean
            // docs/RULINGS-2026-10-12.md, 2026-10-20 19:4xZ).
            (
                Word::Built | Word::Handed,
                HintStatus::Accepted | HintStatus::MempoolPresent { .. },
            ) => {
                self.word = Word::Announced;
            }
            (Word::Built | Word::Handed | Word::Announced, HintStatus::Seen) => {
                self.word = Word::Seen;
            }
            _ => {}
        }
        // A hint that moves the word empties the list (`Tracker.onHint`): a
        // take is not unsaid by another instance's silence. One that takes a
        // `Handed` word clears a pending `Reannounce`: an instance holds the
        // bytes. It starts the age clock too; a hint that leaves the word
        // where it was restarts nothing (`Tracker.NoUnmovingHintsDelay`).
        if self.word != before {
            self.handed_to.clear();
            self.clear_reannounce();
            self.last_hint_at = Some(hint.observed);
        }
        if !agrees(&self.word, &hint.status) {
            self.reask = Some(Reask::Hint(hint.clone()));
        }
        // `Tracker.unsaysLastSeen`: the last standing `seen` un-said.
        let (stood, observed) = (seen_stands(&self.hints), hint.observed);
        self.hints.insert(0, hint);
        if stood && !seen_stands(&self.hints) {
            self.unsaid_at = Some(observed);
        }
    }

    fn on_host(&mut self, params: &Params, action: &HostAction) {
        match action {
            HostAction::Build if self.word == Word::Unknown => self.word = Word::Built,
            HostAction::Abandon if matches!(self.word, Word::Unknown | Word::Built) => {
                self.word = Word::Abandoned;
            }
            // `Tracker.onSpendAttempt`: the two words whose recheck has
            // something to re-read. On any other the ask would have no act
            // and would replace the one that is pending.
            HostAction::SpendAttempt
                if matches!(self.word, Word::Mined(_) | Word::Conflicted { .. }) =>
            {
                self.reask = Some(Reask::Spend);
            }
            HostAction::Tick(now) => self.on_tick(params, *now),
            HostAction::HandOver { instance, at } => self.on_hand_over(instance, *at),
            HostAction::Discharge { instance } => self.on_discharge(instance),
            HostAction::EndHold => {
                if matches!(self.word, Word::Unknown | Word::Built | Word::Handed) {
                    self.word = Word::Abandoned;
                    self.handed_to.clear();
                    self.clear_reannounce();
                }
            }
            _ => {}
        }
    }

    /// `Tracker.onTick`. An `Announced` or `Seen` word with no clock (a
    /// return from a conflict, a row a host's merge wrote) takes the tick's
    /// time and no re-ask; a set clock never moves. What a tick writes
    /// replaces the pending re-ask and never waits for it.
    fn on_tick(&mut self, params: &Params, now: Timestamp) {
        if self.in_hint_tier() && self.last_hint_at.is_none() {
            self.last_hint_at = Some(now);
        } else if self.age_due(params, now) {
            self.reask = Some(Reask::Age);
        } else if self.handed_due(params, now) {
            self.reask = Some(Reask::Reannounce);
        }
    }

    /// A word a broadcaster's word wrote: `Announced` or `Seen`.
    fn in_hint_tier(&self) -> bool {
        matches!(self.word, Word::Announced | Word::Seen)
    }

    /// `Tracker.ageDue`: an `Announced` or `Seen` word whose clock is one age
    /// threshold old at `now`. A word with no clock is not due.
    fn age_due(&self, params: &Params, now: Timestamp) -> bool {
        self.in_hint_tier() && aged(self.last_hint_at, params, now)
    }

    /// `Tracker.onHandOver`.
    fn on_hand_over(&mut self, instance: &str, at: Timestamp) {
        match self.word {
            Word::Abandoned => {}
            Word::Unknown | Word::Built | Word::Handed => {
                self.word = Word::Handed;
                renew(&mut self.handed_to, instance, at);
                self.clear_reannounce();
            }
            _ => self.clear_reannounce(),
        }
    }

    /// `Tracker.onDischarge`.
    fn on_discharge(&mut self, instance: &str) {
        if self.word == Word::Handed {
            self.handed_to.retain(|h| h.instance != instance);
            if self.handed_to.is_empty() {
                self.word = Word::Built;
                self.clear_reannounce();
            }
        }
    }

    /// `Tracker.clearAge` and `Tracker.clearReannounce`: evidence took the
    /// word out of the host's and the hint tiers and writes no re-ask of its
    /// own. The two acts that post go with the word they were owed on; every
    /// other pending re-ask stays.
    fn clear_posts(&mut self) {
        if matches!(self.reask, Some(Reask::Age | Reask::Reannounce)) {
            self.reask = None;
        }
    }

    /// `Tracker.clearReannounce`.
    fn clear_reannounce(&mut self) {
        if self.reask == Some(Reask::Reannounce) {
            self.reask = None;
        }
    }

    /// `Tracker.oldestHandOver`.
    fn oldest_hand_over(&self) -> Option<Timestamp> {
        self.handed_to.iter().map(|h| h.at).min()
    }

    /// `Tracker.handedDue`: a `Handed` word whose oldest hand-over plus the
    /// age threshold is at most `now`.
    fn handed_due(&self, params: &Params, now: Timestamp) -> bool {
        self.word == Word::Handed && aged(self.oldest_hand_over(), params, now)
    }

    fn on_proof<H: Headers + ?Sized>(
        &mut self,
        headers: &H,
        proof: Proof,
    ) -> Result<(), CheckError> {
        let height = proof.height();
        if proof.txid() != self.txid {
            self.reask = Some(Reask::ProofFailed { height });
            return Err(CheckError::TxidMismatch);
        }
        // A transaction of exactly 64 bytes is never taken as proven by a
        // merkle path: the state is left whole.
        if self.tx_len == Some(AMBIGUOUS_TX_LEN) {
            return Err(CheckError::AmbiguousLength);
        }
        // The length: the state's measure when it holds one, else the
        // proof's. No proof carries 64, by its constructors.
        match (self.tx_len, proof.length()) {
            (Some(measured), Some(Len::Measured(offered) | Len::Stated(offered)))
                if offered != measured =>
            {
                self.reask = Some(Reask::ProofFailed { height });
                return Err(CheckError::LengthMismatch { measured, offered });
            }
            (None, None) => {
                self.reask = Some(Reask::ProofFailed { height });
                return Err(CheckError::Unmeasured);
            }
            (None, Some(Len::Measured(len))) => self.tx_len = Some(len),
            (Some(_), _) | (None, Some(Len::Stated(_))) => {}
        }
        match crate::evidence::check_snapshot(headers, proof) {
            Ok(checked) => {
                let checked = Arc::new(checked);
                self.word = Word::Mined(Mined {
                    checked: Arc::clone(&checked),
                });
                self.evidence = Some(checked);
                self.suspect = false;
                self.reask = None;
                self.handed_to.clear();
                Ok(())
            }
            Err(error) => {
                self.reask = Some(Reask::ProofFailed { height });
                Err(error)
            }
        }
    }

    /// `Tracker.onCompetitor`, in order: the tracked txid itself is refused
    /// (a competitor is another transaction); then the competitor's own
    /// length, read from its bytes and never the tracked transaction's
    /// measure; then the header check. A checked competitor clears a pending
    /// `Age` or `Reannounce`, writes `Conflicted` with itself at the front
    /// and goes on the record with its proof and length, the word of this
    /// moment kept as the prior word when the conflict begins, unless the
    /// word is `Mined`, whose proof is re-asked instead. The list of
    /// instances is untouched.
    fn on_competitor<H: Headers + ?Sized>(
        &mut self,
        headers: &H,
        proof: Proof,
    ) -> Result<(), CheckError> {
        let height = proof.height();
        let competitor = proof.txid().to_owned();
        if competitor == self.txid {
            self.reask = Some(Reask::ProofFailed { height });
            return Err(CheckError::TxidMismatch);
        }
        let Some(Len::Measured(tx_len)) = proof.length() else {
            self.reask = Some(Reask::ProofFailed { height });
            return Err(CheckError::Unmeasured);
        };
        match crate::evidence::check_snapshot(headers, proof) {
            Ok(checked) => {
                if matches!(self.word, Word::Mined(_)) {
                    self.reask = Some(Reask::Recheck);
                    return Ok(());
                }
                let entry = Competitor {
                    txid: competitor.clone(),
                    tx_len: Some(tx_len),
                    checked: Some(Arc::new(checked)),
                    gone: false,
                };
                if let Word::Conflicted { competitors } = &mut self.word {
                    name_the_unrecorded(&self.txid, competitors, &mut self.rivals);
                    competitors.insert(0, competitor);
                    self.rivals.insert(0, entry);
                } else {
                    let before = std::mem::replace(
                        &mut self.word,
                        Word::Conflicted {
                            competitors: vec![competitor],
                        },
                    );
                    self.rivals = vec![entry];
                    self.prior = Some(before);
                }
                self.clear_posts();
                Ok(())
            }
            Err(error) => {
                self.reask = Some(Reask::ProofFailed { height });
                Err(error)
            }
        }
    }

    /// The local recheck: the stored proof's root against the active header's
    /// root at the word's height, a header read and never a fetch. Equal, the
    /// word stands and the marks clear; different, the word is stale with
    /// [`Reask::Reorg`] at `fork_height` (the word's height when none is
    /// given); no header, the word stands with [`Reask::Recheck`].
    fn recheck<H: Headers + ?Sized>(
        &mut self,
        headers: &H,
        fork_height: Option<Height>,
    ) -> Result<(), CheckError> {
        let Word::Mined(mined) = &self.word else {
            return Ok(());
        };
        let height = mined.height();
        let answer = headers.header_at(height);
        match answer {
            Ok(Some(header)) if header.carries(mined.checked().root()) => {
                self.suspect = false;
                self.reask = None;
            }
            Ok(Some(_)) => self.stale(fork_height.unwrap_or(height)),
            Ok(None) => {
                self.reask = Some(Reask::Recheck);
                return Err(CheckError::Unavailable(height));
            }
            Err(error) => {
                self.reask = Some(Reask::Recheck);
                return Err(CheckError::Headers(error));
            }
        }
        Ok(())
    }

    fn stale(&mut self, fork_height: Height) {
        self.word = Word::Stale;
        self.suspect = false;
        self.reask = Some(Reask::Reorg { fork_height });
    }

    /// A chain event names the words to recheck; only the headers move one.
    ///
    /// The rule by the root (ruling (5), bsv-stack-lean
    /// docs/RULINGS-2026-10-12.md, 2026-10-20 19:4xZ): a `mined` word is
    /// `stale` when, and only when, its stored proof's root is not the active
    /// header's root at its height in the host's headers. A reorg at or below
    /// the word's height and an invalidation of its checked header both run
    /// the local recheck; the event's numbers are the bound of that recheck,
    /// never the stale mark. The word is suspect while the recheck is open, so
    /// a missing header leaves it suspect with [`Reask::Recheck`] (fail
    /// closed) and the next tip rechecks it. A fork or a split marks the word
    /// suspect with [`Reask::Fork`]; a resolved split and a tip recheck the
    /// suspect words.
    pub(crate) fn on_chain<H: Headers + ?Sized>(
        &mut self,
        headers: &H,
        event: &ChainEvent,
    ) -> Result<(), CheckError> {
        match event {
            ChainEvent::Tip { .. } if self.suspect => self.recheck(headers, None)?,
            ChainEvent::Fork { height, .. } if self.word.height().is_some_and(|h| *height <= h) => {
                self.suspect = true;
                self.reask = Some(Reask::Fork { height: *height });
            }
            ChainEvent::Reorg { fork_height, .. }
                if self.word.height().is_some_and(|h| *fork_height <= h) =>
            {
                self.suspect = true;
                self.recheck(headers, Some(*fork_height))?;
            }
            // A split is an observation, not a reorg: the service still answers
            // its most-work chain and depth is the host's (bsv-stack-lean
            // docs/RULINGS-2026-10-12.md:323-329, 2026-10-16 19:3xZ). It writes no word.
            ChainEvent::Split { fork_height, .. }
                if self.word.height().is_some_and(|h| *fork_height <= h) =>
            {
                self.suspect = true;
                self.reask = Some(Reask::Fork {
                    height: *fork_height,
                });
            }
            // A resolved split moves a word only through the checked snapshot.
            ChainEvent::SplitResolved { fork_height, .. }
                if self.suspect && self.word.height().is_some_and(|h| *fork_height <= h) =>
            {
                self.recheck(headers, None)?;
            }
            ChainEvent::Invalidated { block_hash } if self.checked_against(block_hash) => {
                self.suspect = true;
                self.recheck(headers, None)?;
            }
            _ => {}
        }
        Ok(())
    }

    /// A chain event, through the machine `params` names: the door for a
    /// `Conflicted` word under [`Params::doors`], else the
    /// latch's [`State::on_chain`]. What [`Tracker::on_chain`](crate::Tracker::on_chain)
    /// runs on each word it selects.
    pub(crate) fn chain_step<H: Headers + ?Sized>(
        &mut self,
        params: &Params,
        headers: &H,
        event: &ChainEvent,
    ) -> Result<(), CheckError> {
        if params.doors && matches!(self.word, Word::Conflicted { .. }) {
            self.on_chain_conflict(headers, event)
        } else {
            self.on_chain(headers, event)
        }
    }

    /// `Tracker.onChainConflict`: the feed on a `Conflicted` word, as it is
    /// on a `Mined` one. A reorg at or below a standing competitor's height
    /// marks the word and rechecks it; an invalidation of a standing
    /// competitor's checked header marks and rechecks; a fork at or below
    /// one marks it with [`Reask::Fork`] and waits; a tip rechecks a marked
    /// word and reads nothing for an unmarked one. The crate's split is a
    /// fork, and its resolved split a tip of a marked word at or below a
    /// standing competitor, as for `Mined` (the stack's `ChainEvent` has no
    /// split).
    fn on_chain_conflict<H: Headers + ?Sized>(
        &mut self,
        headers: &H,
        event: &ChainEvent,
    ) -> Result<(), CheckError> {
        match event {
            ChainEvent::Tip { .. } if self.suspect => self.recheck_conflict(headers),
            ChainEvent::Fork { height, .. }
            | ChainEvent::Split {
                fork_height: height,
                ..
            } if self.rival_at_or_above(*height) => {
                self.suspect = true;
                self.reask = Some(Reask::Fork { height: *height });
                Ok(())
            }
            ChainEvent::Reorg { fork_height, .. } if self.rival_at_or_above(*fork_height) => {
                self.suspect = true;
                self.recheck_conflict(headers)
            }
            ChainEvent::SplitResolved { fork_height, .. }
                if self.suspect && self.rival_at_or_above(*fork_height) =>
            {
                self.recheck_conflict(headers)
            }
            ChainEvent::Invalidated { block_hash } if self.rival_checked_against(block_hash) => {
                self.suspect = true;
                self.recheck_conflict(headers)
            }
            _ => Ok(()),
        }
    }

    /// `Tracker.recheckConflict`: see [`State::step`], "The two machines".
    /// `Tracker.rootGone` is the header read here: a header at the
    /// competitor's height whose root is not the competitor's stored root.
    fn recheck_conflict<H: Headers + ?Sized>(&mut self, headers: &H) -> Result<(), CheckError> {
        let Word::Conflicted { competitors } = &self.word else {
            return Ok(());
        };
        if self.rivals.is_empty() {
            return Ok(());
        }
        let competitors = competitors.clone();
        let mut fault = None;
        for rival in self.rivals.iter_mut().filter(|r| r.standing()) {
            let Some(checked) = &rival.checked else {
                continue;
            };
            let height = checked.height();
            match headers.header_at(height) {
                Ok(Some(header)) => {
                    if !header.carries(checked.root()) {
                        rival.gone = true;
                    }
                }
                Ok(None) => {
                    fault.get_or_insert(CheckError::Unavailable(height));
                }
                Err(error) => {
                    fault.get_or_insert(CheckError::Headers(error));
                }
            }
        }
        let standing: Vec<TxId> = self
            .rivals
            .iter()
            .filter(|r| r.standing())
            .map(|r| r.txid.clone())
            .collect();
        if standing.is_empty() {
            self.word = leave_word(self.prior.as_ref());
            if self.word != Word::Handed {
                self.handed_to.clear();
            }
            self.reask = Some(Reask::CompetitorGone { competitors });
            self.suspect = false;
            // This door has no time of its own: the next tick starts the clock.
            self.last_hint_at = None;
            return Ok(());
        }
        self.word = Word::Conflicted {
            competitors: standing,
        };
        if let Some(fault) = fault {
            self.reask = Some(Reask::Recheck);
            return Err(fault);
        }
        self.suspect = false;
        self.reask = None;
        Ok(())
    }

    /// `Tracker.rivalAtOrAbove`: a standing competitor with a proof at or
    /// above `height`.
    fn rival_at_or_above(&self, height: Height) -> bool {
        self.rivals
            .iter()
            .any(|r| r.standing() && r.checked().is_some_and(|c| height <= c.height()))
    }

    /// `Tracker.rivalCheckedAgainst`: a standing competitor whose proof was
    /// checked against the header `block_hash`, in either case: the record
    /// holds the hash in lower case and a host may build the event by hand.
    fn rival_checked_against(&self, block_hash: &str) -> bool {
        self.rivals.iter().any(|r| {
            r.standing()
                && r.checked()
                    .is_some_and(|c| c.header().hash.eq_ignore_ascii_case(block_hash))
        })
    }

    /// A `Mined` word whose proof was checked against the header
    /// `block_hash`, in either case.
    fn checked_against(&self, block_hash: &str) -> bool {
        matches!(&self.word, Word::Mined(m) if m.checked().header().hash.eq_ignore_ascii_case(block_hash))
    }

    /// `Tracker.onVerdict`: a `Mined` word re-asks its proof. Else a pending
    /// `Age` or `Reannounce` is cleared, and `Rejected` writes its word, empties the list of instances and leaves
    /// the record and the prior word; `Conflicted` writes its competitors at
    /// the front, puts them on the record with no proof (no root rechecks
    /// them) and keeps the prior word as a competitor's proof does.
    ///
    /// The tracked transaction is never its own competitor
    /// (`Tracker.NodeVerdict.others`): the list is read without its id, in
    /// any case. A verdict that then names nobody still writes its word.
    fn on_verdict(&mut self, verdict: NodeVerdict) {
        if matches!(self.word, Word::Mined(_)) {
            self.reask = Some(Reask::Recheck);
            return;
        }
        self.clear_posts();
        match verdict {
            // `Tracker.verdictHanded`: `rejected` empties the list,
            // `conflicted` keeps it.
            NodeVerdict::Rejected { reason } => {
                self.handed_to.clear();
                self.word = Word::Rejected { reason };
            }
            NodeVerdict::Conflicted { mut competitors } => {
                competitors.retain(|id| !id.eq_ignore_ascii_case(&self.txid));
                let named: Vec<Competitor> =
                    competitors.iter().cloned().map(Competitor::named).collect();
                if let Word::Conflicted {
                    competitors: previous,
                } = &mut self.word
                {
                    name_the_unrecorded(&self.txid, previous, &mut self.rivals);
                    previous.splice(0..0, competitors);
                    self.rivals.splice(0..0, named);
                } else {
                    let before =
                        std::mem::replace(&mut self.word, Word::Conflicted { competitors });
                    self.rivals = named;
                    self.prior = Some(before);
                }
            }
        }
    }
}

/// Before a competitor joins a `Conflicted` word: each id of the word's list
/// with no entry on the record goes on it as named, after the entries it
/// holds, so the word's list and the record's standing ids are one set
/// after the join. Only a restored version 1 row, whose record is empty,
/// lists such an id: its competitors then stand as named ones and never
/// leave by a chain event or a recheck. A row nothing joins is not touched.
/// The tracked transaction's own id is never named, whatever the list holds.
/// Ahead of the Lean: `Tracker.onCompetitor` and `Tracker.onVerdict` keep
/// the record of such a state as it was.
fn name_the_unrecorded(tracked: &str, listed: &[TxId], rivals: &mut Vec<Competitor>) {
    let mut recorded: std::collections::BTreeSet<TxId> =
        rivals.iter().map(|r| r.txid.clone()).collect();
    for id in listed {
        if !id.eq_ignore_ascii_case(tracked) && recorded.insert(id.clone()) {
            rivals.push(Competitor::named(id.clone()));
        }
    }
}

/// `Tracker.leaveWord`: the word a conflict leaves to, the word held before
/// it with the hint tier no higher than `Announced` (a `Seen` held before
/// returns as `Announced`). Never `Mined` and never `Conflicted`: a prior
/// word that names one, or none, reads `Unknown`.
pub(crate) fn leave_word(prior: Option<&Word>) -> Word {
    match prior {
        Some(Word::Seen) => Word::Announced,
        Some(Word::Mined(_) | Word::Conflicted { .. }) | None => Word::Unknown,
        Some(word) => word.clone(),
    }
}

/// `Tracker.seenStands`: some instance's newest word is `seen`. The list is
/// newest first, so an instance's newest is its first.
fn seen_stands(hints: &[Hint]) -> bool {
    let mut heard = BTreeSet::new();
    hints
        .iter()
        .any(|h| heard.insert(h.source.as_str()) && h.status == HintStatus::Seen)
}

/// Whether a moment is one age threshold old at `now`; no moment is not. Lean
/// adds unbounded naturals; checked addition keeps an overflowing deadline
/// from becoming prematurely due.
fn aged(since: Option<Timestamp>, params: &Params, now: Timestamp) -> bool {
    since
        .and_then(|t| t.checked_add(params.age_threshold))
        .is_some_and(|deadline| deadline <= now)
}

/// `Tracker.renew`: the instance added at the end, or its time renewed in its
/// place.
fn renew(list: &mut Vec<HandedTo>, instance: &str, at: Timestamp) {
    if let Some(held) = list.iter_mut().find(|h| h.instance == instance) {
        held.at = at;
    } else {
        list.push(HandedTo::new(instance, at));
    }
}

fn agrees(word: &Word, status: &HintStatus) -> bool {
    match (word, status) {
        (
            Word::Announced | Word::Seen,
            HintStatus::Accepted | HintStatus::MempoolPresent { .. },
        )
        | (Word::Seen, HintStatus::Seen)
        | (Word::Stale, HintStatus::StaleBlock)
        | (Word::Rejected { .. }, HintStatus::Rejected { .. })
        | (Word::Conflicted { .. }, HintStatus::DoubleSpend { .. }) => true,
        (Word::Mined(mined), HintStatus::Mined { height }) => mined.height() == *height,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::{Evidence, Input, Params, Reask, State, Word};
    use crate::evidence::Len;
    use crate::{CheckError, Header, HeaderError, Headers, Height, Proof};
    use bsv_rs::transaction::{MerklePath, MerklePathLeaf};

    /// Headers that carry every root asked of them at their one height.
    struct Carry(Height, String);
    impl Headers for Carry {
        fn header_at(&self, height: Height) -> Result<Option<Header>, HeaderError> {
            Ok((height == self.0).then(|| Header {
                hash: "cc".repeat(32),
                merkle_root: self.1.clone(),
            }))
        }
        fn tip_height(&self) -> Result<Height, HeaderError> {
            Ok(self.0)
        }
    }

    /// The row of the proof door no public road reaches without two byte
    /// strings of one hash: a state measured at one length offered a proof
    /// built from bytes of its txid at another. Refused, the word and the
    /// record kept, the re-ask written; the same proof at the state's own
    /// length is taken.
    #[test]
    #[allow(clippy::unwrap_used)]
    fn a_proof_from_bytes_of_another_length_is_refused_and_the_word_kept() {
        let tx_bytes = [0x5a_u8; 191];
        let state = State::measured(&tx_bytes);
        let txid = state.txid().to_owned();
        let path = MerklePath::new(
            10,
            vec![vec![
                MerklePathLeaf::new_txid(0, txid.parse().unwrap()),
                MerklePathLeaf::new(1, "bb".repeat(32).parse().unwrap()),
            ]],
        )
        .unwrap();
        let proof = Proof::new(&tx_bytes, path).unwrap();
        let headers = Carry(10, proof.root().unwrap());
        let params = Params::new(60, 1);
        let mut s = state.clone();
        let other = proof.clone().on_length(Some(Len::Measured(190)));
        assert_eq!(
            s.step(&params, &headers, Input::Evidence(Evidence::Proof(other))),
            Err(CheckError::LengthMismatch {
                measured: 191,
                offered: 190,
            })
        );
        assert_eq!(s.word(), &Word::Unknown);
        assert_eq!(s.evidence(), None);
        assert_eq!(s.reask(), Some(&Reask::ProofFailed { height: 10 }));
        assert_eq!(s.tx_len(), Some(191));
        assert_eq!(
            s.step(&params, &headers, Input::Evidence(Evidence::Proof(proof))),
            Ok(())
        );
        assert!(matches!(s.word(), Word::Mined(_)));
        assert_eq!(s.tx_len(), Some(191));
    }

    /// The arm no public road reaches without two byte strings of one hash:
    /// a state measured at one length handed bytes of its txid at another.
    #[test]
    fn a_second_measure_of_another_length_is_refused_and_the_state_left_whole() {
        let tx_bytes = [0x5a_u8; 191];
        let (txid, len) = crate::evidence::digest(&tx_bytes);
        assert_eq!(len, 191);
        let mut state = State::born(txid, Some(190));
        let before = state.clone();
        assert_eq!(
            state.measure(&tx_bytes),
            Err(CheckError::LengthMismatch {
                measured: 190,
                offered: 191,
            })
        );
        assert_eq!(state, before);
    }

    /// The arm no public road reaches, since the reader and the verdict door
    /// drop the id before it: the named join never names the tracked
    /// transaction.
    #[test]
    fn the_named_join_never_names_the_tracked_transaction() {
        let mut rivals = vec![];
        let listed = ["AB".into(), "cd".into(), "ab".into()];
        super::name_the_unrecorded("ab", &listed, &mut rivals);
        assert_eq!(rivals, [super::Competitor::named("cd".into())]);
    }

    /// `Tracker.leaveWord`, every arm: `seen` returns as `announced`; a
    /// prior word that is `mined`, `conflicted` or none reads `unknown`;
    /// every other word returns as it was.
    #[test]
    fn leave_word_caps_seen_and_never_returns_a_chain_claim_it_cannot_hold() {
        use super::leave_word;
        assert_eq!(leave_word(Some(&Word::Seen)), Word::Announced);
        assert_eq!(leave_word(None), Word::Unknown);
        assert_eq!(
            leave_word(Some(&Word::Conflicted {
                competitors: vec!["x".into()]
            })),
            Word::Unknown
        );
        for word in [
            Word::Unknown,
            Word::Built,
            Word::Handed,
            Word::Announced,
            Word::Stale,
            Word::Rejected { reason: "r".into() },
            Word::Abandoned,
        ] {
            assert_eq!(leave_word(Some(&word)), word);
        }
    }
}
