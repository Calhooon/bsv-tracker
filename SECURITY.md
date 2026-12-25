# Security policy

## Reporting a vulnerability

Report it privately, through GitHub's private vulnerability reporting: open this repository's **Security** tab and choose **Report a vulnerability**. The report reaches the maintainers alone and becomes a draft security advisory that you can follow and comment on.

Please do not open a public issue, a pull request or a discussion for it, and do not describe it in one. This repository is public, and every published version a defect is in stays installable until a release carries its fix.

Include what you can: the version or commit, the input (a proof, an event, a broadcaster's body, a stored row) and the function it reaches, what you expected and what happened, and a minimal witness if you have one.

## What counts

A defect that someone else's bytes or text can reach through a host that uses this crate as its documents say. In particular:

- **A wrong word:** a transaction read as `mined`, `conflicted`, `rejected` or anything else its evidence does not show, or a coin passed by a spend guard that should have held it.
- **A proof taken that should not be:** a merkle path, a header or a competitor's proof accepted where it should be refused.
- **A stored row read as another state** than the one that wrote it, or a malformed row restored instead of refused.
- **A panic on input.** On wasm32 a panic is an abort nobody can catch.
- **Unbounded work or memory from a small input**, where this crate claims a bound.

Out of scope: what a host must do itself and the changelog's Hosts list says so; a defect in a dependency (report it to that project; tell us too if this crate's use of it makes it reachable); behaviour that needs the host's own edit of its store, with no outside input involved (report it as an ordinary issue).

## Audits

This crate has had no third-party security audit.

## Supported lines

| Line | Supported |
|---|---|
| 0.9.x, once 0.9.0 is released | yes, by a patch release |
| 0.8.0 | yes, until 0.9.0 is released; then upgrade |
| The newest prerelease on `beta` | yes, in the next release from `beta` |
| Anything older | no: upgrade |

## What happens after a report

1. The maintainers answer in the draft advisory and say whether the report is in scope.
2. The fix is prepared privately. Nothing of the defect is written in an issue, a commit message or a release note before a release carries the fix.
3. The advisory is published on this repository's Security tab with that release. It names the versions affected, the version that carries the fix, and the reporter if they wish.
