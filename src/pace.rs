//! When a host acts again on a payment no proof has settled: the whole
//! schedule, as one function.
//!
//! [`next_act`] is given a host's three figures ([`OfferPace`]), whose
//! payment it is ([`Whose`]) and what has happened to it so far
//! ([`Standing`]), and answers what the host does next and after how long
//! ([`NextAct`]). It reads no clock, no state and no word, and asks nobody:
//! the counts are the host's to keep. It is asked only while the payment has
//! no checked proof, of its own or of a competitor.
//!
//! Every wait is the first wait doubled once for each act on the host's count,
//! never past the longest. It runs from the host's last act on the payment
//! or, for a taken one, from the moment its word last became what it is, where
//! that is later: a hint that leaves the word where it was restarts nothing. A
//! payment of the host's own, and any a broadcaster took, has no end; a
//! received one nobody took ends after [`OfferPace::received_offers`], where
//! the host feeds [`HostAction::EndHold`](crate::HostAction::EndHold).
//!
//! [`Params::age_threshold`](crate::Params::age_threshold) is another
//! matter: one flat threshold after which the state's own re-ask is due.
//!
//! The names are shared with the wallet library's `services::cadence`
//! (bsv-wallet-toolbox-rs), and both answer the same rows:
//! `tests/vectors/pace/reoffer_pace_vectors.json`. A host that uses
//! this replays that file through its own mapping from its stored counts.
//!
//! ```
//! use bsv_tracker::pace::{next_act, NextAct, OfferPace, Standing, Whose};
//! use std::time::Duration;
//!
//! let pace = OfferPace::default(); // an hour, a day, eight offers
//! let nobody_took = |offers_nobody_took| Standing::Untaken { offers_nobody_took };
//! let hours = |h: u64| Duration::from_secs(h * 60 * 60);
//! assert_eq!(
//!     next_act(&pace, Whose::Received, nobody_took(2)),
//!     NextAct::OfferAgain { wait: hours(4) }
//! );
//! assert_eq!(next_act(&pace, Whose::Received, nobody_took(8)), NextAct::EndHold);
//! assert_eq!(
//!     next_act(&pace, Whose::Own, nobody_took(8)),
//!     NextAct::OfferAgain { wait: hours(24) }
//! );
//! ```

use std::fmt;
use std::time::Duration;

/// How many new blocks after a take a payment's status is read at, unless
/// the broadcaster that took it last pushes its word to this host.
pub const OPENING_BLOCKS: u32 = 6;

/// The shortest wait a pace may name.
const SHORTEST: Duration = Duration::from_secs(1);

/// A host's three figures for [`next_act`]. The default is an hour, a day
/// and eight.
///
/// The fields are private and [`OfferPace::new`] refuses a wait under one
/// second, so a pace that posts every payment on every pass cannot be built:
///
/// ```compile_fail,E0451
/// use bsv_tracker::pace::OfferPace;
/// use std::time::Duration;
/// let _ = OfferPace { threshold: Duration::ZERO, cap: Duration::ZERO, received_offers: 8 };
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OfferPace {
    threshold: Duration,
    cap: Duration,
    received_offers: u32,
}
impl Default for OfferPace {
    fn default() -> Self {
        Self {
            threshold: Duration::from_secs(60 * 60),
            cap: Duration::from_secs(24 * 60 * 60),
            received_offers: 8,
        }
    }
}
impl OfferPace {
    /// A pace of the host's own figures: the first wait, the longest wait,
    /// and how often a received payment nobody takes is offered again.
    ///
    /// # Errors
    ///
    /// [`PaceError`] when either wait is under one second.
    pub fn new(
        threshold: Duration,
        cap: Duration,
        received_offers: u32,
    ) -> Result<Self, PaceError> {
        if threshold < SHORTEST {
            return Err(PaceError::Threshold(threshold));
        }
        if cap < SHORTEST {
            return Err(PaceError::Cap(cap));
        }
        Ok(Self {
            threshold,
            cap,
            received_offers,
        })
    }
    /// The first wait, doubled after each act that settled nothing.
    #[must_use]
    pub fn threshold(&self) -> Duration {
        self.threshold
    }
    /// The longest wait.
    #[must_use]
    pub fn cap(&self) -> Duration {
        self.cap
    }
    /// How often a received payment no broadcaster takes is offered again
    /// after its opening post; then its hold ends.
    #[must_use]
    pub fn received_offers(&self) -> u32 {
        self.received_offers
    }
    /// The wait after `settled_nothing` acts.
    fn wait(&self, settled_nothing: u32) -> Duration {
        let doubled = 1u32.checked_shl(settled_nothing).unwrap_or(u32::MAX);
        self.threshold.saturating_mul(doubled).min(self.cap)
    }
}

/// A pace [`OfferPace::new`] refuses: the wait it names is under one second,
/// and every pass would post every payment again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaceError {
    /// The first wait.
    Threshold(Duration),
    /// The longest wait.
    Cap(Duration),
}
impl fmt::Display for PaceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (name, wait) = match self {
            Self::Threshold(wait) => ("threshold", wait),
            Self::Cap(wait) => ("cap", wait),
        };
        write!(f, "a {name} of {wait:?}: it is at least one second")
    }
}
impl std::error::Error for PaceError {}

/// Whose payment it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Whose {
    /// One the host made.
    Own,
    /// One a payer gave it.
    Received,
}

/// What a payment is to the broadcasters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    /// No broadcaster has taken it.
    Untaken {
        /// The host's count, one for each re-offer that a broadcaster
        /// answered and did not take: the opening post is not counted, and an
        /// error for the call, a timeout or silence is "could not look" and
        /// counts for nothing.
        offers_nobody_took: u32,
    },
    /// A broadcaster took it once, whatever any has said since.
    Taken {
        /// The broadcaster that took it last pushes its word on it to this
        /// host.
        pushes: bool,
        /// New blocks since the take.
        blocks_since_take: u32,
        /// The re-asks that settled nothing, a refused one among them.
        reasks_made: u32,
    },
}

/// What is done next about a payment.
///
/// Not `#[non_exhaustive]`, on purpose: a host carries out every act, so a
/// new one breaks each match outside this crate until the host names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NextAct {
    /// After the wait, offer it to the broadcasters again.
    OfferAgain {
        /// The wait.
        wait: Duration,
    },
    /// Read its status at the next new block, or re-ask after the wait,
    /// whichever comes sooner.
    ReadStatusAtNextBlockOrReask {
        /// The re-ask's wait; the read has none.
        wait: Duration,
    },
    /// After the wait, ask for its proof by its id; then post it once to each
    /// instance the host names, unless the ask brought a path of this payment
    /// that checks against the host's headers. One act, the one
    /// [`Reask::Age`](crate::Reask::Age) asks for.
    Reask {
        /// The wait.
        wait: Duration,
    },
    /// End the hold of a received payment now.
    EndHold,
}

/// What a host does next about a payment no proof has settled, and after how
/// long. See the [module](self) for what a wait runs from.
#[must_use]
pub fn next_act(pace: &OfferPace, whose: Whose, standing: Standing) -> NextAct {
    match standing {
        Standing::Untaken { offers_nobody_took }
            if whose == Whose::Received && offers_nobody_took >= pace.received_offers =>
        {
            NextAct::EndHold
        }
        Standing::Untaken { offers_nobody_took } => NextAct::OfferAgain {
            wait: pace.wait(offers_nobody_took),
        },
        Standing::Taken {
            pushes,
            blocks_since_take,
            reasks_made,
        } => {
            let wait = pace.wait(reasks_made);
            if !pushes && blocks_since_take < OPENING_BLOCKS {
                NextAct::ReadStatusAtNextBlockOrReask { wait }
            } else {
                NextAct::Reask { wait }
            }
        }
    }
}
