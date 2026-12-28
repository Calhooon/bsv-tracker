//! The compact byte form of one [`State`](crate::State) (bsv-stack-lean #92).
//!
//! Version 4, every field in order, which [`State::to_compact`] writes:
//!
//! | field | encoding |
//! | --- | --- |
//! | version | one byte, `4` |
//! | txid | an id |
//! | word | a tag byte (`0` unknown, `1` built, `2` announced, `3` seen, `4` mined, `5` stale, `6` rejected and its reason, `7` conflicted and its ids, `8` abandoned, `9` handed) |
//! | evidence | `0`, or `1` and the checked proof's txid (an id), path, header hash and root (ids), root (an id) and depth (a varint) |
//! | suspect | `0` or `1` |
//! | hints | a varint count, then each hint, the newest at the front |
//! | last hint time | `0`, or `1` and a varint |
//! | re-ask | `0`, or `1` and a tag byte (`0` reorg, `1` fork, `2` hint, `3` proof failed, `4` recheck, `5` age, `6` spend, `7` reannounce, `8` competitor gone and its ids) and its payload |
//! | instances | a varint count, then each instance (a string) and the time of its hand-over (a varint), in [`State::handed_to`]'s order |
//! | competitors | a varint count, then each competitor of [`State::rivals`], the newest at the front: its txid (an id), its length (`0`, or `1` and a varint), its checked proof (`0`, or `1` and the record as the evidence field writes it) and its mark (`0` standing, `1` gone) |
//! | prior word | `0`, or `1` and the word held when the conflict began ([`State::prior`]), as the word field writes it |
//! | tx length | `0`: the host never handed the transaction's bytes. Or `1` and a varint: the transaction's measured length in bytes ([`State::tx_len`]) |
//! | retaken | `0` or `1` ([`State::retaken`]) |
//! | unsaid at | `0`, or `1` and a varint ([`State::unsaid_at`]) |
//!
//! Version 3 is version 4 without its last field, and version 2 is version 3
//! without its last. Version 1 is version 2 without its last four fields,
//! with no word tag `9` and no re-ask tags `7` and `8`. The reader reads all
//! four: a version 3 row restores with no `unsaid at`, a version 2 row with
//! that and `retaken` false, and a version 1 row with those, no instance, no
//! competitor, no prior word and no measured length.
//!
//! A re-ask of tag `5` beside a word other than announced and seen, and one
//! of tag `7` beside a word other than handed, are read under every version
//! and dropped by [`State::from_compact`]: an earlier release wrote them.
//!
//! A last hint time under version 1 to 3, beside an announced or seen word
//! whose competitors are one or more and every one marked gone, is read and
//! emptied by [`State::from_compact`]: an earlier release kept the clock
//! through a return from a conflict.
//!
//! The tracked transaction is never its own competitor. A `conflicted` word
//! of any version whose list holds the state's own txid, in any case, is
//! read without it: an earlier release listed it when a node's verdict did.
//!
//! The length is a measure, never absence: a length of zero is `01 00`. A
//! transaction of exactly 64 bytes is never taken as proven by a merkle path,
//! so a length of 64 beside a stored proof is refused
//! ([`CompactError::Evidence`] holding [`CheckError::AmbiguousLength`]); a
//! length of 64 with no stored proof is read, as a state measured at 64.
//!
//! A varint is unsigned LEB128 in its shortest form. A string is a varint
//! length and its UTF-8 bytes. An id is `0` and 32 raw bytes when the text is
//! 64 lowercase hex digits, else `1` and a string. A hint is its source (a
//! string), its status (a tag byte in [`HintStatus`] declaration order and its
//! payload), its observed time (a varint) and its verdict (`0`, or `1` and the
//! status, the optional height, the optional reason and the competitor ids).
//! A path is its block height, a varint count of levels, and per level a
//! varint count of leaves, each an offset (a varint) and a flag byte: `1` a
//! duplicate, with nothing after it; `4` a hash, or `6` a txid, with its 32
//! bytes after it (an id).
//!
//! The decoder accepts only the bytes the encoder writes: a non-canonical
//! varint, an id written as text that has the raw form, a flag outside its set
//! or trailing bytes are each refused. One text is still read that is no
//! longer written: a leaf's or a header's hash of 64 hex digits in upper case,
//! which an earlier release kept as the host gave it, restores in lower case.
//! Refused too, as [`CompactError::Malformed`]: a leaf whose flags are
//! none of those three, so one with no hash that is not a duplicate and a
//! duplicate with a hash (`leaf flags`); a leaf's hash that is not 64 hex
//! digits (`leaf hash`);
//! word tag `9` or re-ask tag `7` or `8` under version 1 (`word tag`,
//! `re-ask tag`); a `handed` word with no instance
//! (`handed word with no instance`); an instance named twice
//! (`instance named twice`); instances beside a word that holds none, any word
//! but `handed` and `conflicted` whose prior word is `handed`
//! (`instances beside a word that holds none`); `conflicted` whose prior
//! word is `handed` with no instance, whose return would be `handed` with
//! none (`conflicted from handed with no instance`); a prior word that is
//! `mined` or `conflicted`, which no run writes (`prior word`); a competitor's
//! checked proof with no length (`competitor's proof with no length`); a
//! length beside a competitor with no proof (`named competitor with a
//! length`); and a competitor with no proof marked gone, which has no root
//! to lose (`named competitor marked gone`). As [`CompactError::Evidence`]: a
//! competitor that is the tracked transaction, its id in any case, or whose
//! proof is another transaction's ([`CheckError::TxidMismatch`]); a
//! competitor's length of 64 ([`CheckError::AmbiguousLength`]); and a
//! competitor's record that does not hold together. The record restores exactly, its competitors not marked
//! suspect; its stored proofs are read back as records, never checked against
//! headers.
//!
//! [`State::to_compact`]: crate::State::to_compact
//! [`State::rivals`]: crate::State::rivals
//! [`State::prior`]: crate::State::prior
//! [`State::handed_to`]: crate::State::handed_to
//! [`State::tx_len`]: crate::State::tx_len
//! [`State::retaken`]: crate::State::retaken
//! [`State::unsaid_at`]: crate::State::unsaid_at
//! [`State::from_compact`]: crate::State::from_compact

use crate::{
    CheckError, CheckedProof, Competitor, HandedTo, Header, Height, Hint, HintStatus, Proof, Reask,
    Timestamp, TxId, Verdict, Word, AMBIGUOUS_TX_LEN,
};
use bsv_rs::transaction::{MerkleHash, MerklePath, MerklePathLeaf, Txid};
use std::fmt;

/// The version byte [`State::to_compact`](crate::State::to_compact) writes.
/// [`State::from_compact`](crate::State::from_compact) reads it and `1` to `3`.
pub const COMPACT_VERSION: u8 = 4;

/// Bytes [`State::from_compact`](crate::State::from_compact) refuses. A
/// refusal restores nothing; the host re-tracks the transaction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CompactError {
    /// The version byte is not one this crate reads.
    UnknownVersion(u8),
    /// The bytes end inside a field.
    Truncated,
    /// Bytes remain after the last field.
    TrailingBytes,
    /// A tag, flag, varint, id or string the encoder never writes.
    Malformed(&'static str),
    /// The stored proof record does not hold together: its path does not
    /// reduce, it names another transaction, its root differs from its
    /// header's, or it stands beside a measured length of 64 bytes
    /// ([`CheckError::AmbiguousLength`]). Nothing here consults the host's
    /// headers.
    Evidence(CheckError),
}
impl fmt::Display for CompactError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for CompactError {}

/// The fields of a state, as the codec reads and writes them.
pub(crate) struct Parts {
    /// The version the row was written under, 1 to 4.
    pub version: u8,
    pub txid: TxId,
    /// None is the mined word, backed by the evidence field.
    pub word: Option<Word>,
    pub evidence: Option<CheckedProof>,
    pub suspect: bool,
    pub hints: Vec<Hint>,
    pub last_hint_at: Option<Timestamp>,
    pub reask: Option<Reask>,
    pub handed_to: Vec<HandedTo>,
    pub rivals: Vec<Competitor>,
    pub prior: Option<Word>,
    /// None for a version 1 row and for a state the host never measured.
    pub tx_len: Option<u64>,
    /// False for a row of version 1 or 2.
    pub retaken: bool,
    /// None for a row of version 1, 2 or 3.
    pub unsaid_at: Option<Timestamp>,
}

pub(crate) struct Fields<'a> {
    pub txid: &'a str,
    pub word: &'a Word,
    pub evidence: Option<&'a CheckedProof>,
    pub suspect: bool,
    pub hints: &'a [Hint],
    pub last_hint_at: Option<Timestamp>,
    pub reask: Option<&'a Reask>,
    pub handed_to: &'a [HandedTo],
    pub rivals: &'a [Competitor],
    pub prior: Option<&'a Word>,
    pub tx_len: Option<u64>,
    pub retaken: bool,
    pub unsaid_at: Option<Timestamp>,
}

pub(crate) fn encode(fields: &Fields<'_>) -> Vec<u8> {
    let mut w = Writer(vec![COMPACT_VERSION]);
    w.id(fields.txid);
    w.word(fields.word);
    w.option(fields.evidence, Writer::checked);
    w.flag(fields.suspect);
    w.len(fields.hints.len());
    for hint in fields.hints {
        w.hint(hint);
    }
    w.option(fields.last_hint_at, Writer::varint);
    match fields.reask {
        None => w.byte(0),
        Some(reask) => {
            w.byte(1);
            w.reask(reask);
        }
    }
    w.len(fields.handed_to.len());
    for held in fields.handed_to {
        w.string(&held.instance);
        w.varint(held.at);
    }
    // The record of the conflict, the newest at the front, and the prior word.
    w.len(fields.rivals.len());
    for rival in fields.rivals {
        w.id(rival.txid());
        w.option(rival.tx_len(), Writer::varint);
        w.option(rival.checked(), Writer::checked);
        w.flag(rival.gone());
    }
    w.option(fields.prior, Writer::word);
    w.option(fields.tx_len, Writer::varint);
    w.flag(fields.retaken);
    w.option(fields.unsaid_at, Writer::varint);
    w.0
}

pub(crate) fn decode(bytes: &[u8]) -> Result<Parts, CompactError> {
    let mut r = Reader { bytes, version: 0 };
    let version = r.byte()?;
    if !(1..=COMPACT_VERSION).contains(&version) {
        return Err(CompactError::UnknownVersion(version));
    }
    r.version = version;
    let txid = r.id()?;
    if txid != txid.to_ascii_lowercase() {
        return Err(CompactError::Malformed("txid not lowercase"));
    }
    let mut word = r.word()?;
    if let Some(Word::Conflicted { competitors }) = &mut word {
        competitors.retain(|id| !id.eq_ignore_ascii_case(&txid));
    }
    let evidence = r.option(|r| r.checked(&txid))?;
    let suspect = r.flag()?;
    let count = r.count()?;
    let mut hints = Vec::with_capacity(count);
    for _ in 0..count {
        hints.push(r.hint()?);
    }
    let last_hint_at = r.option(Reader::varint)?;
    let reask = r.option(Reader::reask)?;
    let mut handed_to: Vec<HandedTo> = vec![];
    let mut rivals = vec![];
    let mut prior = None;
    let mut tx_len = None;
    if version >= 2 {
        let count = r.count()?;
        for _ in 0..count {
            let instance = r.string()?;
            let at = r.varint()?;
            if handed_to.iter().any(|h| h.instance == instance) {
                return Err(CompactError::Malformed("instance named twice"));
            }
            handed_to.push(HandedTo::new(instance, at));
        }
        let count = r.count()?;
        for _ in 0..count {
            rivals.push(r.competitor(&txid)?);
        }
        prior = match r.option(Reader::word)? {
            None => None,
            // No run writes `mined` or `conflicted` as the word a conflict
            // began from.
            Some(None | Some(Word::Conflicted { .. })) => {
                return Err(CompactError::Malformed("prior word"));
            }
            Some(Some(word)) => Some(word),
        };
        tx_len = r.option(Reader::varint)?;
    }
    let retaken = version >= 3 && r.flag()?;
    let unsaid_at = if version >= 4 {
        r.option(Reader::varint)?
    } else {
        None
    };
    if !r.bytes.is_empty() {
        return Err(CompactError::TrailingBytes);
    }
    // A transaction of exactly 64 bytes is never taken as proven by a merkle
    // path: the encoder never writes that length beside a stored proof.
    if tx_len == Some(AMBIGUOUS_TX_LEN) && evidence.is_some() {
        return Err(CompactError::Evidence(CheckError::AmbiguousLength));
    }
    // The instances stand beside `handed`, and beside `conflicted` whose
    // conflict began from `handed` (kept for its return), which holds one.
    match (&word, handed_to.is_empty()) {
        (Some(Word::Handed), true) => {
            return Err(CompactError::Malformed("handed word with no instance"));
        }
        (Some(Word::Conflicted { .. }), true) if prior == Some(Word::Handed) => {
            return Err(CompactError::Malformed(
                "conflicted from handed with no instance",
            ));
        }
        (Some(Word::Handed), _) | (_, true) => {}
        (Some(Word::Conflicted { .. }), _) if prior == Some(Word::Handed) => {}
        _ => {
            return Err(CompactError::Malformed(
                "instances beside a word that holds none",
            ))
        }
    }
    Ok(Parts {
        version,
        txid,
        word,
        evidence,
        suspect,
        hints,
        last_hint_at,
        reask,
        handed_to,
        rivals,
        prior,
        tx_len,
        retaken,
        unsaid_at,
    })
}

struct Writer(Vec<u8>);
impl Writer {
    fn byte(&mut self, b: u8) {
        self.0.push(b);
    }
    fn flag(&mut self, b: bool) {
        self.byte(u8::from(b));
    }
    fn varint(&mut self, mut n: u64) {
        loop {
            // The low seven bits; the mask makes the truncation exact.
            #[allow(clippy::cast_possible_truncation)]
            let low = (n & 0x7f) as u8;
            n >>= 7;
            if n == 0 {
                self.byte(low);
                return;
            }
            self.byte(low | 0x80);
        }
    }
    fn len(&mut self, n: usize) {
        self.varint(n as u64);
    }
    fn height(&mut self, h: Height) {
        self.varint(u64::from(h));
    }
    fn string(&mut self, s: &str) {
        self.len(s.len());
        self.0.extend_from_slice(s.as_bytes());
    }
    fn id(&mut self, s: &str) {
        if let Some(raw) = raw_id(s) {
            self.byte(0);
            self.0.extend_from_slice(&raw);
        } else {
            self.byte(1);
            self.string(s);
        }
    }
    fn ids(&mut self, ids: &[TxId]) {
        self.len(ids.len());
        for id in ids {
            self.id(id);
        }
    }
    fn option<T>(&mut self, value: Option<T>, put: impl FnOnce(&mut Self, T)) {
        match value {
            None => self.byte(0),
            Some(v) => {
                self.byte(1);
                put(self, v);
            }
        }
    }
    fn word(&mut self, word: &Word) {
        match word {
            Word::Unknown => self.byte(0),
            Word::Built => self.byte(1),
            Word::Handed => self.byte(9),
            Word::Announced => self.byte(2),
            Word::Seen => self.byte(3),
            // The checked proof is the evidence field; a mined word shares it.
            Word::Mined(_) => self.byte(4),
            Word::Stale => self.byte(5),
            Word::Rejected { reason } => {
                self.byte(6);
                self.string(reason);
            }
            Word::Conflicted { competitors } => {
                self.byte(7);
                self.ids(competitors);
            }
            Word::Abandoned => self.byte(8),
        }
    }
    /// A checked proof: its txid, path, header hash and root, root and depth.
    fn checked(&mut self, checked: &CheckedProof) {
        self.id(checked.proof().txid());
        self.path(checked.proof().path());
        self.id(&checked.header().hash);
        self.id(&checked.header().merkle_root);
        self.id(checked.root());
        self.varint(checked.depth());
    }
    fn path(&mut self, path: &MerklePath) {
        self.height(path.block_height);
        self.len(path.path.len());
        for level in &path.path {
            self.len(level.len());
            for leaf in level {
                self.varint(leaf.offset);
                let hash = leaf.hash();
                let flags = u8::from(leaf.is_duplicate())
                    | (u8::from(leaf.is_txid()) << 1)
                    | (u8::from(hash.is_some()) << 2);
                self.byte(flags);
                if let Some(hash) = hash {
                    // An id in its raw form: the bytes in text order.
                    self.byte(0);
                    self.0.extend_from_slice(&hash.to_display_bytes());
                }
            }
        }
    }
    fn status(&mut self, status: &HintStatus) {
        match status {
            HintStatus::Accepted => self.byte(0),
            HintStatus::Seen => self.byte(1),
            HintStatus::Mined { height } => {
                self.byte(2);
                self.height(*height);
            }
            HintStatus::StaleBlock => self.byte(3),
            HintStatus::Rejected { reason } => {
                self.byte(4);
                self.string(reason);
            }
            HintStatus::DoubleSpend { competitors } => {
                self.byte(5);
                self.ids(competitors);
            }
            HintStatus::OrphanMempool => self.byte(6),
            HintStatus::Unknown => self.byte(7),
            HintStatus::MempoolPresent { source } => {
                self.byte(8);
                self.string(source);
            }
        }
    }
    fn hint(&mut self, hint: &Hint) {
        self.string(&hint.source);
        self.status(&hint.status);
        self.varint(hint.observed);
        self.option(hint.verdict.as_ref(), |w, v| {
            w.string(&v.status);
            w.option(v.height, Self::height);
            w.option(v.reason.as_deref(), Self::string);
            w.ids(&v.competitors);
        });
    }
    fn reask(&mut self, reask: &Reask) {
        match reask {
            Reask::Reorg { fork_height } => {
                self.byte(0);
                self.height(*fork_height);
            }
            Reask::Fork { height } => {
                self.byte(1);
                self.height(*height);
            }
            Reask::Hint(hint) => {
                self.byte(2);
                self.hint(hint);
            }
            Reask::ProofFailed { height } => {
                self.byte(3);
                self.height(*height);
            }
            Reask::Recheck => self.byte(4),
            Reask::Age => self.byte(5),
            Reask::Spend => self.byte(6),
            Reask::Reannounce => self.byte(7),
            Reask::CompetitorGone { competitors } => {
                self.byte(8);
                self.ids(competitors);
            }
        }
    }
}

struct Reader<'a> {
    bytes: &'a [u8],
    /// The version byte read, which decides the tags the reader takes.
    version: u8,
}
impl Reader<'_> {
    fn take(&mut self, n: usize) -> Result<&[u8], CompactError> {
        if n > self.bytes.len() {
            return Err(CompactError::Truncated);
        }
        let (head, rest) = self.bytes.split_at(n);
        self.bytes = rest;
        Ok(head)
    }
    fn byte(&mut self) -> Result<u8, CompactError> {
        let (&b, rest) = self.bytes.split_first().ok_or(CompactError::Truncated)?;
        self.bytes = rest;
        Ok(b)
    }
    fn flag(&mut self) -> Result<bool, CompactError> {
        match self.byte()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(CompactError::Malformed("flag")),
        }
    }
    fn varint(&mut self) -> Result<u64, CompactError> {
        let mut n = 0u64;
        for shift in (0..64).step_by(7) {
            let b = self.byte()?;
            let low = u64::from(b & 0x7f);
            if shift == 63 && low > 1 {
                return Err(CompactError::Malformed("varint overflow"));
            }
            n |= low << shift;
            if b & 0x80 == 0 {
                if b == 0 && shift > 0 {
                    return Err(CompactError::Malformed("varint not shortest"));
                }
                return Ok(n);
            }
        }
        Err(CompactError::Malformed("varint overflow"))
    }
    fn height(&mut self) -> Result<Height, CompactError> {
        Height::try_from(self.varint()?).map_err(|_| CompactError::Malformed("height"))
    }
    /// A count of items, each at least one byte, so a count beyond the
    /// remaining bytes is refused before anything is allocated.
    fn count(&mut self) -> Result<usize, CompactError> {
        let n = usize::try_from(self.varint()?).map_err(|_| CompactError::Truncated)?;
        if n > self.bytes.len() {
            return Err(CompactError::Truncated);
        }
        Ok(n)
    }
    fn string(&mut self) -> Result<String, CompactError> {
        let n = self.count()?;
        let bytes = self.take(n)?;
        String::from_utf8(bytes.to_vec()).map_err(|_| CompactError::Malformed("utf-8"))
    }
    fn id(&mut self) -> Result<String, CompactError> {
        match self.byte()? {
            0 => {
                const HEX: &[u8; 16] = b"0123456789abcdef";
                let mut s = String::with_capacity(64);
                for b in self.take(32)? {
                    s.push(char::from(HEX[usize::from(b >> 4)]));
                    s.push(char::from(HEX[usize::from(b & 0xf)]));
                }
                Ok(s)
            }
            1 => {
                let s = self.string()?;
                if raw_id(&s).is_some() {
                    return Err(CompactError::Malformed("id not in its raw form"));
                }
                Ok(s)
            }
            _ => Err(CompactError::Malformed("id tag")),
        }
    }
    fn ids(&mut self) -> Result<Vec<TxId>, CompactError> {
        let n = self.count()?;
        (0..n).map(|_| self.id()).collect()
    }
    fn option<T>(
        &mut self,
        get: impl FnOnce(&mut Self) -> Result<T, CompactError>,
    ) -> Result<Option<T>, CompactError> {
        if self.flag()? {
            get(self).map(Some)
        } else {
            Ok(None)
        }
    }
    /// None is the mined word; the state attaches the evidence field's proof.
    fn word(&mut self) -> Result<Option<Word>, CompactError> {
        Ok(Some(match self.byte()? {
            0 => Word::Unknown,
            1 => Word::Built,
            9 if self.version >= 2 => Word::Handed,
            2 => Word::Announced,
            3 => Word::Seen,
            4 => return Ok(None),
            5 => Word::Stale,
            6 => Word::Rejected {
                reason: self.string()?,
            },
            7 => Word::Conflicted {
                competitors: self.ids()?,
            },
            8 => Word::Abandoned,
            _ => return Err(CompactError::Malformed("word tag")),
        }))
    }
    /// A checked proof of `txid`, read back with [`Proof::record`] and held
    /// together by `CheckedProof::restored`, never checked against headers.
    fn checked(&mut self, txid: &str) -> Result<CheckedProof, CompactError> {
        let proof_txid = self.id()?;
        let path = self.path()?;
        let header = Header {
            hash: self.id()?,
            merkle_root: self.id()?,
        };
        let root = self.id()?;
        let depth = self.varint()?;
        let proof = Proof::record(&proof_txid, path).map_err(CompactError::Evidence)?;
        if proof.txid() != txid {
            return Err(CompactError::Evidence(CheckError::TxidMismatch));
        }
        CheckedProof::restored(proof, header, root, depth).map_err(CompactError::Evidence)
    }
    /// One competitor of the record of a conflict on the state of `tracked`:
    /// its txid, its length, its checked proof and its mark.
    fn competitor(&mut self, tracked: &str) -> Result<Competitor, CompactError> {
        let txid = self.id()?;
        // An id that is not lower case is stored as text, so it is compared
        // in any case: a spelling never carries the tracked txid past here.
        if txid.eq_ignore_ascii_case(tracked) {
            return Err(CompactError::Evidence(CheckError::TxidMismatch));
        }
        let tx_len = self.option(Self::varint)?;
        let checked = self.option(|r| r.checked(&txid))?;
        let gone = self.flag()?;
        match (&checked, tx_len) {
            (Some(_), None) => {
                return Err(CompactError::Malformed("competitor's proof with no length"));
            }
            (None, Some(_)) => {
                return Err(CompactError::Malformed("named competitor with a length"));
            }
            (Some(_), Some(AMBIGUOUS_TX_LEN)) => {
                return Err(CompactError::Evidence(CheckError::AmbiguousLength));
            }
            (None, None) if gone => {
                return Err(CompactError::Malformed("named competitor marked gone"));
            }
            _ => {}
        }
        Ok(Competitor::restored(txid, tx_len, checked, gone))
    }
    fn path(&mut self) -> Result<MerklePath, CompactError> {
        let block_height = self.height()?;
        let levels = self.count()?;
        let mut path = Vec::with_capacity(levels);
        for _ in 0..levels {
            let n = self.count()?;
            let mut level = Vec::with_capacity(n);
            for _ in 0..n {
                let offset = self.varint()?;
                let malformed = |_| CompactError::Malformed("leaf hash");
                level.push(match self.byte()? {
                    1 => MerklePathLeaf::new_duplicate(offset),
                    4 => {
                        let hash = MerkleHash::from_hex(&self.id()?).map_err(malformed)?;
                        MerklePathLeaf::new(offset, hash)
                    }
                    6 => {
                        let txid = Txid::from_hex(&self.id()?).map_err(malformed)?;
                        MerklePathLeaf::new_txid(offset, txid)
                    }
                    _ => return Err(CompactError::Malformed("leaf flags")),
                });
            }
            path.push(level);
        }
        Ok(MerklePath { block_height, path })
    }
    fn status(&mut self) -> Result<HintStatus, CompactError> {
        Ok(match self.byte()? {
            0 => HintStatus::Accepted,
            1 => HintStatus::Seen,
            2 => HintStatus::Mined {
                height: self.height()?,
            },
            3 => HintStatus::StaleBlock,
            4 => HintStatus::Rejected {
                reason: self.string()?,
            },
            5 => HintStatus::DoubleSpend {
                competitors: self.ids()?,
            },
            6 => HintStatus::OrphanMempool,
            7 => HintStatus::Unknown,
            8 => HintStatus::MempoolPresent {
                source: self.string()?,
            },
            _ => return Err(CompactError::Malformed("hint status tag")),
        })
    }
    fn hint(&mut self) -> Result<Hint, CompactError> {
        let source = self.string()?;
        let status = self.status()?;
        let observed = self.varint()?;
        let verdict = self.option(|r| {
            Ok(Verdict {
                status: r.string()?,
                height: r.option(Self::height)?,
                reason: r.option(Self::string)?,
                competitors: r.ids()?,
            })
        })?;
        Ok(Hint {
            source,
            status,
            observed,
            verdict,
        })
    }
    fn reask(&mut self) -> Result<Reask, CompactError> {
        Ok(match self.byte()? {
            0 => Reask::Reorg {
                fork_height: self.height()?,
            },
            1 => Reask::Fork {
                height: self.height()?,
            },
            2 => Reask::Hint(self.hint()?),
            3 => Reask::ProofFailed {
                height: self.height()?,
            },
            4 => Reask::Recheck,
            5 => Reask::Age,
            6 => Reask::Spend,
            7 if self.version >= 2 => Reask::Reannounce,
            8 if self.version >= 2 => Reask::CompetitorGone {
                competitors: self.ids()?,
            },
            _ => return Err(CompactError::Malformed("re-ask tag")),
        })
    }
}

/// The 32 bytes of 64 lowercase hex digits, in text order.
fn raw_id(s: &str) -> Option<[u8; 32]> {
    fn nibble(c: u8) -> Option<u8> {
        match c {
            b'0'..=b'9' => Some(c - b'0'),
            b'a'..=b'f' => Some(c - b'a' + 10),
            _ => None,
        }
    }
    let bytes = s.as_bytes();
    if bytes.len() != 64 {
        return None;
    }
    let mut raw = [0u8; 32];
    for (out, pair) in raw.iter_mut().zip(bytes.as_chunks::<2>().0) {
        *out = (nibble(pair[0])? << 4) | nibble(pair[1])?;
    }
    Some(raw)
}

#[cfg(test)]
mod tests {
    use super::Writer;
    use crate::{Hint, HintStatus, Reask};

    /// The tag the compact writer gives a status, read from its leading byte.
    fn status_tag(status: &HintStatus) -> usize {
        let mut w = Writer(Vec::new());
        w.status(status);
        usize::from(w.0[0])
    }
    fn reask_tag(reask: &Reask) -> usize {
        let mut w = Writer(Vec::new());
        w.reask(reask);
        usize::from(w.0[0])
    }

    #[test]
    fn hint_status_labels_are_the_compact_tag_order() {
        let every = [
            HintStatus::Accepted,
            HintStatus::Seen,
            HintStatus::Mined { height: 1 },
            HintStatus::StaleBlock,
            HintStatus::Rejected { reason: "r".into() },
            HintStatus::DoubleSpend {
                competitors: vec![],
            },
            HintStatus::OrphanMempool,
            HintStatus::Unknown,
            HintStatus::MempoolPresent { source: "c".into() },
        ];
        assert_eq!(every.len(), HintStatus::LABELS.len());
        let mut tags: Vec<usize> = every.iter().map(status_tag).collect();
        for status in &every {
            assert_eq!(HintStatus::LABELS[status_tag(status)], status.label());
        }
        tags.sort_unstable();
        assert_eq!(tags, (0..HintStatus::LABELS.len()).collect::<Vec<_>>());
    }

    #[test]
    fn reask_labels_are_the_compact_tag_order() {
        let every = [
            Reask::Reorg { fork_height: 1 },
            Reask::Fork { height: 1 },
            Reask::Hint(Hint::new("s", HintStatus::Accepted, 0)),
            Reask::ProofFailed { height: 1 },
            Reask::Recheck,
            Reask::Age,
            Reask::Spend,
            Reask::Reannounce,
            Reask::CompetitorGone {
                competitors: vec![],
            },
        ];
        assert_eq!(every.len(), Reask::LABELS.len());
        let mut tags: Vec<usize> = every.iter().map(reask_tag).collect();
        for reask in &every {
            assert_eq!(Reask::LABELS[reask_tag(reask)], reask.label());
        }
        tags.sort_unstable();
        assert_eq!(tags, (0..Reask::LABELS.len()).collect::<Vec<_>>());
    }
}
