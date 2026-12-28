# Mapping to the executable charter

[SRC] All Lean citations on this page refer to `bsv-stack-lean@66c54151a80203f901633b30b0589bdc25e9254c lean/Tracker.lean` (blob `6d424040`), apart from the section "The length of a transaction", which names its own commit. The charter is `docs/charters/tracker.md` at the same pin. The Rust projection is an implementation under test, not a new node rule. `tests/vectors/tracker/rows_of_record.json` names this page's commit as its source.

| definition | Rust surface | reading |
|---|---|---|
| `State.init`, line 318 | `State::new` | private state prevents direct writes |
| `hintWord`, `agrees`, `onHint`, lines 334, 345, 389 | `State::on_hint` | upward hint moves only (`built` or `handed` to `announced` or `seen`, `announced` to `seen`), newest received hint, agreeing hint keeps pending trigger; a hint that moves the word empties the list of instances and starts the age clock, and one that leaves the word restarts nothing (the next section) |
| `onHost`, line 506 | `State::on_host` | build, abandon, hand-over, discharge and the end of a hold only in the host tier; a spend attempt, a due age and a due re-announce produce triggers, a tick starts an empty clock |
| `onProof`, line 520 | `State::on_proof`, `Headers::check` | reduce a real SDK path, bind the txid, match the active header, keep it; a proof that writes `mined` empties the list of instances |
| `onCompetitor`, line 564 | `State::on_competitor` | the host identifies a competing input spend; the tracked txid itself is refused; a checked competitor goes on the record of the conflict and clears a pending `Age` or `Reannounce`; a mined word stands and re-asks |
| `recheck`, line 581 | `State::recheck` | matching root clears suspect and the completed trigger, mismatch makes stale, unavailable keeps word |
| `onReorg`, `onFork`, lines 602, 609 | `State::on_chain` | at-or-above comparison bounds the words; a reorg or an invalidation runs `recheck`, stale only when the stored root is not the active header's root (ruling (5), 2026-10-20 19:4xZ); the re-ask then names the word's own height (`Reask::Reorg { height }`, `recheck`'s `.reorg h`, line 587), never the fork's, which is `Reask::Fork`'s payload. A `Reask::Reorg` stored by 0.9.0 or earlier after a reorganization holds the fork's height and is read as stored |
| `onInvalidated`, line 619 | `State::on_chain` | match the checked header hash; keep the old evidence |
| `onChain`, line 627 | `State::on_chain`, `Tracker::on_chain` | tip touches suspect only; frozen and tipAge move no word |
| `onVerdict`, line 674 | `State::on_verdict` | mined proof outranks a node's mempool verdict; new competitors, the tracked transaction's own id left out, precede old ones and go on the record with no proof; a pending `Age` or `Reannounce` is cleared |
| `step`, `run`, lines 689, 697 | `State::step` with `Params::doors` off, sequential calls | headers are a snapshot per input, with no internal effect loop |
| `stepRecheck`, `runRecheck`, lines 3033, 3046 | `State::step` with `Params::doors` on | the machine with the doors: see "The tenth word and the record of a conflict" and "The take heard for an `abandoned` word" |
| `reorgReask`, line 1300 | `Tracker` mined-height range index | exactly affected txids, bounded by what the host tracks |

[D] Differences of representation: real owned BRC-74 paths replace Lean's reduced `(height, root)`; `Mined` wraps an immutable checked capability and derives its height; the capability and state's record share an allocation. Header and proof failures add a returned `CheckError` after the Lean-compatible re-ask update. Header freshness and tip coherence are host obligations; checking a proof above the host's tip fails closed. The retained depth is a snapshot annotation, not a Lean word field. Rust heights and times are finite. An overflowing age deadline remains not due, matching the natural-number comparison. Raw `Verdict` metadata is retained beside its reduced hint and never read by evidence transitions.

## The four test explainers

[X] `cached_host_check_cannot_bypass_fail_closed_snapshot_lookup` exercises a host returning an old capability from its `check` override while current header lookups fault. Own and competitor proofs fail closed. Transitions wrap the host's snapshot methods and invoke the default `Headers::check`, preserving the single capability constructor and current-snapshot check.

`mined_implies_checked_proof` checks every prefix of randomized evidence, hint and host traces. A mined word's stored path is for its own txid and height, computes the retained header's merkle root, and has positive depth. The only writing transition constructs both the word and retained record from the same checked capability. This corresponds to the invariant `Evidenced` at Lean lines 706-708. It does not establish that the host's header snapshot is the node's active chain.

`stale_iff_header_inactive` (0.7.0, in place of `reorg_reasks_at_or_above`; ruling (5) of 2026-10-20 19:4xZ) generates registries containing mined and unmined words at random heights and a new branch that moves the roots at a random subset of the heights at or above the fork. It compares the indexed result set to the exact at-or-above set, asserts stale plus the reorg trigger for every selected word whose root moved, full state equality for every selected word whose root holds, and full state equality for every other transaction. This exercises `reorg_spares_below`, `reorg_spares_unmined`, `reorgReask_only`, the bound and the stale-by-the-root rule.

`hint_changes_no_chain_word` inserts random hints into random evidence and host traces. It compares chain words, retained evidence and suspect marks before and after each hint, and checks that any changed hint-tier word is one of the three allowed moves. This is the charter's theorem (iii), including the no-new-claim half.

`same_evidence_same_word` feeds two instances identical evidence and header snapshots but independently generated hints and host acts around each evidence input. It compares the chain words, evidence and suspect marks after every prefix. It intentionally does not compare `Announced` with `Seen`, matching `Word.chain` and theorem (iv). It runs over the latch alone: the Lean states theorem (iv) of `step`, and over the door two hosts agree on the word only where they hold the same record (`sameViewOtherRecord`, line 4912). `mined_implies_checked_proof`, `stale_iff_header_inactive` and `hint_changes_no_chain_word` run each trace under both machines.

[X] Each property has 256 cases with an explicit deterministic ChaCha seed, failure persistence disabled, and random trace lengths up to 79 inputs. The full local results are in `VERIFICATION.md`. These Rust checks are not a formal Lean refinement proof or an execution of the Lean evaluator; that link remains unverified [D].

## Landed recheck rule

[SRC] An earlier stack pin retained a successful recheck's trigger. At this page's pin, `lean/Tracker.lean:586` clears `reask` along with `suspect`, matching the charter and scenario table. [X] The crate follows this rule; `successful_recheck_clears_completed_spend_and_fork_triggers` failed on the old Rust transition, then passed after the correction. Unavailable headers continue to keep the mined word and schedule `Recheck`.

[D] The new #31 spendability predicate and host confirmation-depth policy remain host adapter work under this lane's integration exclusion. `Params` holds the age threshold and, as the Lean's `Params.spendDepth`, the host's spend depth, which `doubts::spendable_eff` reads (for #51).

## The doubts

[SRC] `bsv_tracker::doubts` mirrors `lean/Headers/Doubts.lean` and `lean/Headers/Host.lean` of the stack, not `lean/Tracker.lean`, and sits beside the reducer above, never inside it. Its page is [DOUBTS.md](DOUBTS.md): every public item beside the Lean name it mirrors at the stack's commit, the stored form, the printed line, the feed's named number and the snapshot, what is not mirrored, and the test of record.

## The age clock and the one slot

[SRC] Mirrored from `lean/Tracker.lean` at this page's pin. The tests are `tests/age_clock.rs`, `tests/replacement.rs`, the group `clock` of the rows of record and the properties named below in `tests/recheck_properties.rs`.

| Lean | Rust surface | what the crate answers |
|---|---|---|
| `State.lastHintAt`, line 301 | `State::last_hint_at()` | the age clock: the moment an `announced` or `seen` word last became what it is. A hint that moves the word writes its own time; one that leaves the word where it was restarts nothing (`NoUnmovingHintsDelay`, line 1768). The return from a conflict empties it |
| `ageDue`, line 412 | crate-private | `announced` or `seen` with a clock one age threshold old; a word with no clock is not due |
| `clockless`, `onTick`, lines 477, 489 | `HostAction::Tick` | `announced` or `seen` with no clock: the tick's time starts it and no re-ask is written; a set clock never moves. Else `Reask::Age` where it is due, else `Reask::Reannounce` where that is due. What a tick writes replaces the pending re-ask |
| `onSpendAttempt`, line 499 | `HostAction::SpendAttempt` | `Reask::Spend` on `mined` and on `conflicted`; any other state is left as it was |
| `clearAge`, `clearReannounce`, lines 372, 379 | crate-private | a competitor's checked proof and a node's verdict clear a pending `Age` and `Reannounce`; a take of a `handed` word and the discharge of its last instance clear a pending `Reannounce`. So along every run `Age` stands beside `announced` or `seen` alone (`ageOnly_runRecheck`, line 3419) and `Reannounce` beside `handed` alone (`reannounceOnly_runRecheck`, line 3470) |
| `seenStands`, `unsaysLastSeen`, `State.unsaidAt`, lines 362, 367, 315 | `State::unsaid_at() -> Option<Timestamp>` | the time of the newest hint after which no instance's newest word is `seen`, where one was ahead of it; `None` at the start. Such a hint alone writes it (`unsaidAt_only_by_unsaying`, line 3263) |
| `Broadcaster.replacementAllowed` | `State::replacement_allowed(&Params, now) -> bool` | the age is due on the word's clock, no instance's newest word is `seen`, and the un-saying is one threshold old or, with none, the word is not `seen`. So a `seen` word nobody un-said is refused at every moment, and a return from a conflict is refused until a tick has started the clock and one threshold has passed, a return an earlier release stored among them (below) |
| `State.reask`, line 306 | `State::reask()` | one slot, the newest re-ask: a step may replace the one that stands |

The compact form carries `unsaid_at` as its last field, version 4. A row of version 1, 2 or 3 reads `None`; a crate that knows only version 3 refuses a version 4 row by its version. A load of a row of any version drops an `Age` beside a word that is not `announced` or `seen`, and a `Reannounce` beside a word that is not `handed`: versions 1 to 3 hold rows written before the doors above cleared them. A `Spend` stored beside another word is kept as written.

A load of a row of version 1, 2 or 3 empties the clock of an `announced` or `seen` word whose record of the conflict is not empty and holds nobody standing. That is the record `recheckConflict` (line 2968) leaves on a return, and 0.9.0 kept the clock there. The mark also finds a word that a hint raised after its return; it then waits at most one threshold more. A version 4 row keeps its clock, which a tick or a hint started after the return.

The act `Reask::Age` asks for is the host's, one act: `README.md`, "Evidence and host obligations", says it, and it says the two duties beside the slot, that a re-ask is carried out ahead of the next input and that a hint's time is when the host heard it.

## The tenth word and the record of a conflict (for #56 and #47)

[SRC] Mirrored from `lean/Tracker.lean` at this page's pin: the section "The word `handed`" and the definitions it names, and the section "The recheck of `conflicted`" from line 2908 to `runRecheck`. The tests of record replay the namespaces `Tracker.HandedRows` and `Tracker.LeafRows` under the machine each row's source runs it in (`tests/tracker_rows.rs`), and the theorems of both sections are properties under their names (`tests/handed_properties.rs`, `tests/recheck_properties.rs`; `docs/VERIFICATION.md` records each beside its theorem).

### The items

| Lean | Rust surface | new or changed | what the crate answers |
|---|---|---|---|
| `Word.handed`, line 106 | `Word::Handed` | new (a break: `Word` is not `#[non_exhaustive]`) | the bytes left the host's hands for named instances and none has answered; `Word::chain` answers `None` |
| `State.handedTo`, line 291 | `State::handed_to() -> &[HandedTo]`; `HandedTo { instance, at }`, `#[non_exhaustive]`, `HandedTo::new`, a serde form | new | the instances handed the bytes and not discharged, each with its latest hand-over's time, in the order of each instance's earliest hand-over |
| `HostAction.handOver`, `onHandOver`, `renew`, `clearReannounce`, lines 441, 434, 379 | `HostAction::HandOver { instance, at }` | new | `unknown`, `built`, `handed`: `handed`, the instance added at the end or its time renewed in its place, a pending `Reask::Reannounce` cleared; `abandoned`: the state whole; any other word: only a pending `Reannounce` cleared |
| `HostAction.discharge`, `onDischarge`, line 451 | `HostAction::Discharge { instance }` | new | from `handed`, the instance leaves the list (compared with the hand-over's `instance`, never a hint's `source`), and when the list is empty the word is `built` and a pending `Reannounce` is cleared; any other word untouched |
| `HostAction.endHold`, `onEndHold`, line 461 | `HostAction::EndHold` | new | `unknown`, `built`, `handed`: `abandoned`, the list emptied, a pending `Reannounce` cleared; any other word untouched. A received payment's act: the crate cannot see where a transaction came from |
| `abandonWord`, line 405 | `HostAction::Abandon` | unchanged | refused from `handed` |
| `oldestHandOver`, `handedDue`, `onTick`, lines 467, 471, 489 | `HostAction::Tick` | changed | the age clock and re-ask (the section above); else `Reask::Reannounce` on `handed` when the oldest hand-over plus the age threshold is at most the tick's time (checked addition); never on `built` |
| `Reask.reannounce`, line 232 | `Reask::Reannounce`, label `reannounce`, compact re-ask tag `7` | new | post the bytes again to each instance on the list; never a proof request |
| `hintWord`, `onHint`, lines 334, 389 | `State::on_hint` | changed | `handed` to `announced` on an acceptance or a courier's mempool presence, to `seen` on a sighting; a hint that moves the word empties the list, and one that takes `handed` clears a pending `Reannounce`; no hint lowers `handed` |
| `onProof`, `verdictHanded`, lines 520, 663 | `Evidence::Proof`, `NodeVerdict` | changed | a proof that writes `mined` and a node's `rejected` empty the list; a node's `conflicted` and a competitor's proof keep it |
| `spendable`, line 2215 | `doubts::guard`'s rule arm | changed (one arm) | `handed` is spendable under a rule that allows it and under no other, and reads no header |
| `structure Competitor`, `Competitor.standing`, lines 274, 2928 | `Competitor`: private fields, readers `txid()`, `tx_len()`, `checked()`, `gone()`, `standing()`; no public constructor, no serde | new | a competitor on the record: its checked proof and header, or none for one a node named; whether a recheck found its root gone. `tx_len()` is the length section's (ahead of the Lean) |
| `State.rivals`, `State.prior`, line 291 | `State::rivals() -> &[Competitor]` (the newest at the front), `State::prior() -> Option<&Word>` | new | the record of the conflict, beside and never in the evidence, kept with its marks after the word leaves `conflicted`; the word held when the conflict began |
| `onCompetitor`, `conflictWord`, `keptRivals`, `keptPrior`, lines 564, 538, 544, 550 | `Evidence::Competitor` | changed | in order: the tracked txid itself is refused (`CheckError::TxidMismatch`, `Reask::ProofFailed`, the word and the record untouched; `competitor_is_another`, line 4008); a proof not built from the competitor's bytes is refused (`CheckError::Unmeasured`, the length section); then the header check. A checked competitor on a word that is not `mined` writes `conflicted` with itself at the front and goes on the record with its proof; a conflict that begins starts its own record and keeps the word of its moment as the prior word; a competitor that joins keeps both |
| `onVerdict`, `verdictRivals`, `verdictPrior`, lines 674, 652, 657 | `NodeVerdict::Conflicted`, `NodeVerdict::Rejected` | changed | `conflicted` puts its competitors at the front of the word and of the record, with no proof, and keeps the prior word as a competitor's proof does; `rejected` leaves the record and the prior word; a `mined` word only re-asks |
| `rootGone`, `unanswered`, `markGone`, lines 2932, 2941, 2947 | inside the recheck of the conflict | new | a competitor's root is gone exactly when a header is there at its proof's height with another root (`rootGone_iff`); no header and a headers fault are not gone |
| `leaveWord`, line 2955 | inside the recheck | new | `seen` returns as `announced`; `mined`, `conflicted` or no prior word read `unknown`; every other word as it was |
| `recheckConflict`, line 2968 | `Evidence::Recheck` and the chain events below, on a `conflicted` word, under the door | new | an empty record: nothing. Every competitor gone: `leave_word(prior)`, the record kept and marked, `Reask::CompetitorGone` naming the word's competitors, the suspect mark cleared, the age clock emptied, the list kept only when the word returned to is `handed`. A standing competitor unanswered: `conflicted` on the standing ones, `Reask::Recheck`, the mark as it was, and the fault of the unanswered competitor nearest the front. Else `conflicted` on the standing ones, the marks cleared |
| `rivalAtOrAbove`, `rivalCheckedAgainst`, `onChainConflict`, lines 2986, 2993, 3001 | `Evidence::Chain` on a `conflicted` word, under the door | new | a reorg at or below a standing competitor's height marks and rechecks; an invalidation of a standing competitor's checked header marks and rechecks; a fork at or below one marks it with `Reask::Fork`; a tip rechecks a marked word |
| `Reask.competitorGone`, line 232 | `Reask::CompetitorGone { competitors }`, label `competitor_gone`, compact re-ask tag `8` | new | fetch the tracked transaction's proof and the named competitors' again |
| `conflictedAtOrAbove`, `conflictReask`, `conflictReads`, lines 4480, 4485, 4489 | `Tracker::on_chain`, two indexes of the `conflicted` words (their standing checked competitors' heights and headers) | changed, under the door alone | the selection adds those words after the `mined` ones, no txid twice; one header read per standing competitor with a proof (`conflictReads_le`); with the door off the selection and every output are the latch's |
| (the choice of machine) | `Params::doors: bool`, `false` in `Params::new`; `Params::with_doors` | new (`Params` is `#[non_exhaustive]`) | which of `step` and `stepRecheck` the host runs |

`State`'s equality compares the list of instances, the record and the prior word. The compact form carries all three since version 2 (`src/compact.rs`'s module page is its table): a version 1 row reads as the same state with the list and the record empty and no prior word.

### The two machines

The Lean keeps two functions, `step` and `stepRecheck`, equal on every input but a chain event or an executed recheck that finds a `conflicted` word (`stepRecheck_eq_step`, line 3743) and, since the take's door below, a take that finds an `abandoned` one. The crate is one `State::step` that reads `Params::doors`, so a host chooses once, in its `Params`: `State::step` takes them as its argument, and `Tracker::apply` and `Tracker::on_chain` take none, since the tracker holds the `Params` it was given by `Tracker::new`, which is where a host of the tracker picks the mode.

- **The latch**, the default (`false`, the Lean's `step`). A `conflicted` word stays `conflicted` under every chain event and recheck (`step_conflicted_latched`, line 3709). It leaves only by the transaction's own checked proof, which writes `mined` from any word (`returned_then_mined`), or by a node's `rejected`.
- **The doors** (`true`, the Lean's `stepRecheck`), two of them. The take's: a take on an `abandoned` word brings it back (the next section). The conflict's: a `conflicted` word meeting `Evidence::Chain` or `Evidence::Recheck` goes through the recheck of the conflict; every other input is the latch's step. The conflict's recheck reads the host's header at each standing competitor's height that carries a proof, one read each, and nothing more: no depth, no doubt and no clock. What starts it is a row of the feed or the host's executed recheck, never a timer.

Both machines answer the length rule, the refusal of the tracked txid as its own competitor, and every arm of the tenth word alike. A host turns the door on only when its own rules for a returned word are ready: a coin it released while the payment read `conflicted` is still released after the return unless the host locks it back.

### The take heard for an `abandoned` word

[SRC] Mirrored from `lean/Tracker.lean` at this page's pin: `HintStatus.isTake`, line 3011, `onTakeBack`, line 3020, and `State.retaken`, line 310.

| Lean | Rust surface | what the crate answers |
|---|---|---|
| `HintStatus.isTake` | crate-private | an acceptance, a sighting, a courier's mempool presence; a claimed block is none |
| `onTakeBack`, inside `stepRecheck` | `State::step` with `Params::doors` on, before the match every input goes through | a take on `abandoned` gives what it gives a `built` payment (`announced`, or `seen` for a sighting), is recorded as any hint, and writes the mark; the evidence, the suspect mark, the record, the prior word and the length stay |
| `State.retaken` | `State::retaken() -> bool` | the door brought this payment back at least once; no other step writes it and none clears it |

What stays dead over the doors: `abandoned` under any other hint and under a second hand-over; `rejected` and `conflicted` under every take. With `Params::doors` off, `abandoned` stays under every hint. The door sits in `State::step` and never in `State::on_hint`, which the latch shares. No host act takes `announced` or `seen` back to `abandoned`, so one end is undone at most once.

The compact form carries the mark since version 3. A row of version 1 or 2 reads `retaken` `false`; a crate that knows only version 2 refuses a version 3 row by its version.

### The tracked transaction is never its own competitor

No competitor on a state's record, and no id of a `conflicted` word, is the tracked transaction, in any case, on any path. A competitor's proof of it is refused (`CheckError::TxidMismatch`). A node's `conflicted` verdict is read without its id, in `State::on_verdict`, the one place a verdict reaches the record; what is left is the verdict, and one that names nobody else still writes `conflicted`, naming nobody. A stored `conflicted` word is read without it, whatever the row's version, unless the row's record holds it too: that row is refused (`CompactError::Evidence`). `Verdict::from_arc_body` keeps what the broadcaster said: it yields a hint, which writes no record, and dropping the id there could turn a double spend into an acceptance.

A conflict that names nobody puts no competitor on the record. Alone it stands: with no record there is nothing for a header to read, and it leaves by the transaction's own proof or a node's `rejected`. It does not hold the word as a verdict that names another does. Under the doors, if a competitor's checked proof joins it and that block is then reorganised away, nobody on the record is left standing and the word returns to the word before the conflict (`seen` as `announced`; `unknown` for a row restored from version 1), with `Reask::CompetitorGone` and `retaken` unmoved. A named competitor would have stood, and the word with it. The host locks the payment's free inputs again in the write that stores the returned word, as on every return to a word that is neither `abandoned` nor `rejected`: `State::retaken` marks a take alone and does not cover this one (`tests/compact_golden.rs`, `a_conflict_that_names_nobody_returns_when_the_one_that_joined_is_gone`).

### What the crate does that the stack's model does not mirror yet

- **The named join** `[AHEAD OF THE LEAN]`. When a competitor's proof or a node's `conflicted` verdict joins a `conflicted` word, each id of the word's list with no entry on the record goes on it as a named competitor, after the entries the record holds, before the joiner is entered (`name_the_unrecorded`). Only a row restored from version 1 bytes, whose record is empty, lists such an id; its competitors then stand as named ones, so under the door that row never leaves by a chain event or a recheck. A row that lists nobody but the tracked transaction has none to enter, and can leave (the section above). `keptRivals` keeps the joining competitor alone and has no such step. Every transcribed row starts from the initial state, so none reaches it: the crate's own tests pin it (`docs/VERIFICATION.md`).
- **One row of `LeafRows` cannot be written in the crate's types** (`leaf.4`, "A competitor named C with X's proof", line 4159). `Evidence::Competitor(Proof)` names the competitor by the txid its proof is bound to, so a proof of another leaf cannot be offered for C. The replay lists it by name as not spelled.
- **The crate's split and resolved split under the door.** The stack's `ChainEvent` has no split. The crate's split meets a `conflicted` word as a fork, and its resolved split as the tip of a marked word at or below a standing competitor, as both meet a `mined` word.
- **The door's fault.** The Lean's machine answers no error. The crate writes the state and then answers `CheckError::Unavailable(h)` or `CheckError::Headers(e)` for the unanswered standing competitor nearest the front of the record, as its `recheck` does for a `mined` word.
- **A competitor's length** (`Competitor::tx_len`) and the competitor door's refusal of a proof not built from its bytes: the length section's, ahead of a Lean that holds no length.
- **Theorem (iv) over the door.** `same_evidence_same_word` is stated of `step`; over the door two states can agree on `view` and hold different records (`sameViewOtherRecord`), so the crate promises that two hosts agree on the word under the door only where they hold the same record. `State::retaken` is of the hint tier and may differ between two hosts: one heard the take after its own end of the payment, the other never ended it.

### What a host must know

- **A repeated verdict grows the state.** A node's `conflicted` verdict puts its ids at the front of the word's list and of the record whether or not they are there already, as the Lean's `verdictWord` and `verdictRivals` do; a competitor's proof offered twice is entered twice. A host feeds a node's verdict once per verdict it obtained, not on every poll.
- **There is one re-ask slot, and a step may replace what it holds.** The host carries out a pending re-ask before it feeds the next input.
- **`HostAction::EndHold` is never fed for a transaction of the host's own.** The crate cannot tell, and moves `unknown`, `built` and `handed` to `abandoned` for whatever it is fed.
- **`Evidence::Competitor` takes what the host has shown.** The hash of the competitor's bytes is the crate's check; that those bytes spend an input of the tracked transaction is the host's, which the crate cannot see. A competitor known only by someone's word is a hint or a node's verdict.
- **An `Err` from `Tracker::restore` has two meanings**, and a host that overrides `Headers::check` takes over the refusal of a proof that carries no length: the length section says both.
- **A restore marks a `mined` word suspect and a `conflicted` one not.** A `conflicted` row restores exactly, its record and its stored mark as written. Under the door a host that wants it read against today's headers feeds it `Evidence::Recheck`.

## The pace of a re-offer

`pace::next_act` answers when a host acts again on a payment no proof has settled. It reads no state and moves no word, so nothing here mirrors `lean/Tracker.lean`: its names and rows are shared (`tests/vectors/pace/README.md` names the commit). The host feeds the count `offers_nobody_took`; which re-offers a host counts is said in `README.md`, "Evidence and host obligations". The wait of a taken payment runs from the host's last act on it or, where that is later, from the moment its word last became what it is. `Params::age_threshold` is apart from it.

## The length of a transaction

A transaction of exactly 64 bytes is never taken as proven by a merkle path (BRC-237's condition for an anchor; bsv-rs enforces it in its own verifier, its public advisories GHSA-jjhc-7hvh-c3hm and GHSA-3h6g-mj4h-rw57). This crate holds a txid and a path and compares the root with the host's header itself, so no library it pins applies the rule here: the crate is told the transaction's length, measured from its bytes or stated by its host, and every door that takes a proof reads it.

[SRC] The rule's words are bsv-stack-lean's `docs/DECISIONS-2026-10-19.md` 32.13 at `9a727a64653b602377b6c3acad543e6997544bfb`. `lean/Tracker.lean` at that commit holds no length (no `txLen` in any Lean file): every item below but `State::new` is ahead of the Lean, marked `[AHEAD]`. The Lean names in the table are proposals for its mirror, apart from `State.txLen`, whose name is ruled.

### The items

| # | Rust surface | the Lean's name to mirror | new or changed | what it answers |
|---|---|---|---|---|
| 1 | `AMBIGUOUS_TX_LEN: u64 = 64`, re-exported at the crate root `[AHEAD]` | `Tracker.ambiguousLen` | new | the one length at which a merkle path proves nothing |
| 2 | `State::tx_len(&self) -> Option<u64>` `[AHEAD]` | `State.txLen : Option Nat` (ruled) | new | the measured length in bytes; `None` where the host never handed the bytes |
| 3 | `State::new(txid)` | `State.init` | unchanged | a birth without bytes: unmeasured |
| 4 | `State::measured(tx_bytes: &[u8]) -> State` `[AHEAD]` | `State.initMeasured` | new | a birth from the bytes: the txid is their double SHA-256, reversed, as 64 lowercase hex digits; the length is their count; the word is `Unknown`; never fails |
| 5 | `State::measure(&mut self, tx_bytes: &[u8]) -> Result<(), CheckError>` `[AHEAD]` | `onMeasure` | new | the bytes handed after birth; its fault road is below |
| 6 | `Tracker::track_bytes(&mut self, tx_bytes: &[u8]) -> Result<&State, CheckError>` `[AHEAD]` | none of its own (`State.initMeasured` or `onMeasure`) | new | a txid not tracked is born measured; a tracked one is measured through the indexes |
| 7 | `Proof::new(tx_bytes: &[u8], path: MerklePath) -> Result<Proof, CheckError>` `[AHEAD]` | `Proof.len = some (.measured n)` | changed (a break: it took a txid) | the txid is the hash of the bytes; 64 bytes yield no proof |
| 8 | `Proof::with_stated_len(txid, stated_len: u64, path) -> Result<Proof, CheckError>` `[AHEAD]` | `Proof.len = some (.stated n)` | new | the road of a host with no bytes where it builds the proof; the length is the host's word; a stated 64 yields no proof |
| 9 | the crate-private `Proof::record(txid: &str, path)` `[AHEAD]` | `Proof.len = none` | new, not public | the proof a record keeps and a restore reads back: no length of its own |
| 10 | `State::step` on `Evidence::Proof` `[AHEAD]` | `onProof`, reading `txLen` and the proof's length | changed | the pairings below |
| 11 | `State::step` on `Evidence::Competitor` `[AHEAD]` | `onCompetitor` | changed | a proof built from the competitor's bytes, or `Unmeasured` |
| 12 | `Headers::check` (its default body) and `doubts::may_enter` `[AHEAD]` | `rootChecks`, `mayEnter` | changed | a door with no state takes a proof that carries a length and refuses a record's proof, `Unmeasured` |
| 13 | `CheckError::AmbiguousLength` `[AHEAD]` | none | new | exactly 64 bytes |
| 14 | `CheckError::LengthMismatch { measured: u64, offered: u64 }` `[AHEAD]` | none | new | two lengths for one transaction |
| 15 | `CheckError::Unmeasured` `[AHEAD]` | none | new | a door that needs a length was offered a proof with none it can read |
| 16 | `#[non_exhaustive]` on `CheckError` | none | changed | a later release adds a fault without a break |
| 17 | `State::to_compact`, `State::from_compact`: the length's field, since version 2 | none (the compact form is the crate's own) | changed | `0`, or `1` and a varint; a version 1 row reads unmeasured; 64 beside a stored proof is refused |
| 18 | `State`'s derived equality `[AHEAD]` | structural equality with `txLen` | changed | a measured state and an unmeasured one are not equal |
| 19 | `Tracker::restore(&mut self, state: State) -> Result<Option<State>, CheckError>` `[AHEAD]` | none (the tracker's registry is the crate's own) | changed (a break: it answered `Option<State>`) | a measure the tracker holds is carried across the swap; its two fault roads are below |

[D] A length is a `u64`, the Lean's `Nat`, never a `usize`: the stored form does not depend on the host's word size. `Proof`'s equality compares the txid, the height and the path, and never the length it was built on.

### The proof door

`State::step` on `Evidence::Proof` reads, in this order, the txid, the length, and the header check. A proof for another txid is `CheckError::TxidMismatch` with `Reask::ProofFailed`. Then:

| the state's `tx_len` | the proof | the answer | the state after |
|---|---|---|---|
| `Some(64)` | any | `Err(AmbiguousLength)` | whole: no word, record or re-ask is written, since a re-ask is an order to fetch and no fetch helps |
| `Some(n)` | built from bytes, or stated, at another length `m` | `Err(LengthMismatch { measured: n, offered: m })` | the word and the record kept, `Reask::ProofFailed` |
| `Some(n)` | built from bytes or stated at `n`, or a record's proof | the header check, on the state's measure | as the header check leaves it |
| `None` | built from bytes of `n` | `tx_len` becomes `Some(n)`, then the header check | measured, whatever the header check answers |
| `None` | stated at `n` | the header check, on the host's word | `tx_len` stays `None` |
| `None` | a record's proof | `Err(Unmeasured)` | the word and the record kept, `Reask::ProofFailed` |

No proof built from 64 bytes or on a stated 64 reaches the door: neither constructor yields one. A proof the door takes is kept in the record with no length: the state's measure, beside it, is the length. A row "built from bytes at another length" is reachable only by two byte strings of one hash; the unit test in `src/state.rs` reaches it.

The competitor door takes a proof built from the competitor's own bytes and refuses any other, `Err(Unmeasured)` with the word kept and `Reask::ProofFailed`. The competitor is judged by its own length, never by the tracked transaction's measure: a state measured at 64 still takes a competitor's proof. The hash of the competitor's bytes is the crate's check; that the competitor spends an input of the tracked transaction stays the host's to have shown. A proof offered as a competitor's for the tracked txid itself is refused, `Err(TxidMismatch)` with the word and the record kept and `Reask::ProofFailed` (for #47): the proof door is the one that takes it. A competitor's length is kept on the record of the conflict beside its proof (`Competitor::tx_len`) and never unsays the tracked transaction's word.

### The fault roads

A measure gained after a proof was taken is the one place the crate meets a length that contradicts a word it already wrote. It is reached only when a host's stated length was false, or by a row written before the crate measured a transaction. The Lean's machine has no such step: there a stated length is a hypothesis (the host's statement is true), and these roads are what the crate does when that hypothesis is found broken. They are faults, never transitions a host may lean on.

- **`State::measure` and `Tracker::track_bytes`.** When the measure taken is 64 bytes and the state held a proof of its own transaction (a record, or a `Mined` or `Stale` word), the call writes the length, drops the record, reads a `Mined` or `Stale` word as `Unknown` with the suspect mark and the re-ask cleared, keeps any other word and its re-ask, AND answers `Err(CheckError::AmbiguousLength)`. From these calls this fault means the state has moved; `Tracker::get` reads it. A competitor's proof is no proof of the tracked transaction, so a `Conflicted` word a competitor's proof wrote meets no fault.
- **`Tracker::restore`, its two error roads.** An `Err` from `restore` has two meanings, and each drops a value:
  - `Err(AmbiguousLength)`: the tracker moved. The tracker held the transaction measured at 64, the row restored carries no length and holds a proof. The row is taken in, measured at 64 and unsaid as `State::measure`'s fault road unsays it, and the indexes follow it. The state it replaced is dropped: it held no proof, but it may have held hints, a hand-over, a re-ask, or a word another input wrote.
  - `Err(LengthMismatch { measured, offered })`: nothing moved. The row carries another measure than the one the tracker holds; the tracker is as it was, and the row passed in is dropped.

  A host that wants either value clones it before the call.

**Why one road drops the replaced state and the other moves nothing.** Each keeps the invariant the source holds there. A row that carries no length does not contradict the tracker's measure: it only lacks it. So `restore` takes the row, as it takes any row that agrees with the measure, and carries the held measure across the swap, because a measure once held is never lost (the proposed theorem `txLen_once`). With the measure carried, the row is a transaction measured at 64 beside a proof, which no state may be (`ambiguous_never_mined`), so the row's proof is unsaid and the fault is answered, exactly as `State::measure` answers when it takes a measure of 64 beside a proof (the keeper's ruling that such a call returns the fault as well as moving the word). The state replaced by the row held no proof (it was measured at 64, and such a state takes none); the row now stands in its place, and an `Err` carries a `CheckError` alone, so it has no place to hand that state back. A row that carries another measure does contradict the tracker's: one of the two lengths is false and the crate cannot tell which, so the row is refused whole and the tracker keeps the measure and the state it held. `restore_carries_the_held_measure` in `tests/proof_length.rs` pins each road, and `restore_leaves_the_index_describing_the_held_state` in `tests/length_properties.rs` pins the indexes after each.

### What the length rule does not close

The rule is about one length. This crate builds no proof from 64 bytes or from a stated length of 64, and a state it measured at 64 bytes takes no proof at all. A rule about one transaction's length does not settle every question of whether a path is a transaction's path, and this page does not claim that it does. BRC-237's second condition for an anchor, about the steps of a transaction's own path, is run by bsv-rs since its 0.11: a path with such a step is refused where a proof is built from it or read back from a stored row, and the crate answers `CheckError::InvalidProof`. One thing this crate does not hold would carry the rest: a header source that says how many transactions its block holds, so that the height of a path could be checked. The `Headers` trait carries a root and a tip, and no count. And one limit is of trust, not of the rule: on the stated road the crate takes the host's word for the length, so a host that states a length it did not read from the transaction's bytes has closed nothing.
