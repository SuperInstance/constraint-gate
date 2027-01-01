# PRE-REGISTRATION — constraint-gate 0.2.0 Abstain slot + relational rules + decode

**Frozen:** 2027-01-01T02:17:09Z, before any 0.2.0 implementation compiled and before the first `cargo test` of this candidate.
**Status:** the kills, fixtures, constructors, and denominators below are structural. They are not fitted to a measurement. They will not be re-tuned after a run.
**Scope:** `.research-cache/rnd/constraint-gate/` candidate 0.2.0. Root gates and publishes. This lane publishes nothing.
**Baseline:** published 0.1.0 tarball source. Existing `GateVerdict`, wire codes `ADMIT`/`REFUSE`/`ABSTAIN`, legacy `verdict_for` mapping, `Rule::domain`, `Rule::predicate`, `Domain::Range`, `Domain::Set`, proposal tag `CGPT1`, and the 0.1.0 golden root stay.

Baseline file hashes (published 0.1.0, must remain byte-identical):

| file | sha256 |
|---|---|
| `tests/negative.rs` | `448538a55e8985f09d9819cb01f49ac225f327ad6aa6bfdc1568e55dba4660cc` |
| `tests/golden.rs` | `f892d7dce4027dfe7ee22161bf9506b99681aee9abd995d39e9a6f4d65dd06f0` |
| `tests/admit.rs` | `9518f729902c415b9ba2fd489b51c880a151504be3df123660c643c48ae890d7` |
| `tests/common/mod.rs` | `f7abd4619abcb42d211bc40e8440e329458fd822b58af8d4f64947290550cf19` |

## Claim

An `Abstain` gains a receipted certificate slot on honest-core 0.1.4 `Admission`, without changing the legacy receipt mapping. Cross-field rules ship as a new constructor. Exported ledger images decode through receipt-ledger 0.2.0 `Ledger::from_bytes`. The kill corpus grows. Existing 0.1.0 kills re-fire identically.

## Frozen constructors and records

| item | frozen shape |
|---|---|
| version | `0.2.0` |
| MSRV | 1.70 |
| honest-core | published `0.1.4` |
| receipt-ledger | published `0.2.0` |
| legacy `verdict_for` | Admit → `Accept`; Refuse → `Refuse(Infeasible)` + Cert `{ kind: "constraint-gate", unit: "hard-constraint", bound: 1/1, rule: Some(rule_id) }`; Abstain → `Inconclusive`. Unchanged. |
| receipt row | still carries `Verdict`. An Abstain receipt stays `INCONCLUSIVE`. The 0.1.0 golden root `7e080ea34b780a87a6e9ec97852817949442ddce0778f18bbcec9396eb59fad1` does not move. |
| `constraint_gate::Admission` | the published receipted-decision struct `{ verdict, receipt, head }`. Fields unchanged. Not renamed. |
| honest-core `Admission` | not re-exported under the name `Admission`. Re-exported as `HonestAdmission` so the published struct name stays. |
| `GateVerdict::to_admission` | additive. Admit → `HonestAdmission::Decided(Accept)`. Refuse → `HonestAdmission::Decided` of the legacy refusal verdict. Abstain → `HonestAdmission::PartiallyAdmitted`. |
| Abstain admitted portion | `Cert { kind: "constraint-gate", unit: "looked", bound: 1/1, rule: None }` — the gate looked. |
| Abstain refused portion | `Cert { kind: "constraint-gate", unit: "undecidable", bound: 1/1, rule: Some(rule_id) }` — the undecidable rule id rides this certificate slot. |
| Abstain partial `why` | `Refusal::Evidence` |
| Abstain is not permission | `GateVerdict::admitted()` stays false. `HonestAdmission::accepted()` is false. `as_verdict()` is `None`. Wire code `PARTIALLY-ADMITTED`. The proposal does not proceed. |
| `Rule::relational(id, left, op, right)` | additive cross-field constructor. `Rule` stays `Copy`. |
| `RelOp` | `Eq`, `Ne`, `Lt`, `Le`, `Gt`, `Ge`. Copy. |
| relational evaluation | both fields declared → compare with `op` → `Satisfied` or `Violated`. Either field missing → `Undecidable`. Never a silent pass. |
| `Domain` | variants stay `Range` and `Set` only. No new variant. `constraint-vacuity-lint` matches those two exhaustively. |
| `Rule::domain` / `Rule::predicate` | unchanged. |
| `decode_ledger(bytes)` | `Ledger::from_bytes(bytes)`. |
| `Gate::resume(actor, rules, bytes)` | decode with `decode_ledger`, then `Gate::with_ledger`. |
| `DecodeError` | re-exported from receipt-ledger 0.2.0. A record fault names the exact 0-based index. |

## Pre-registered kills (FROZEN — never re-tuned)

### K-LEGACY — existing 0.1.0 kills re-fire identically

The four files hashed above stay byte-identical. `tests/negative.rs` re-runs unchanged:

- the original 8-entry non-admissible corpus (4 Refuse, 4 Abstain): every verdict ≠ `Admit` and equal to the exact expected `Refuse { rule_id }` / `Abstain { rule_id }`;
- an admissible control still Admits;
- an Abstain receipt stays `Inconclusive`, `!accepted()`, ≠ `Accept`;
- a Refuse receipt cert names `R-SPEND-CAP`.

Required two-number: original corpus **8/8**.

Failure: any original negative assertion fails, or any of the four hashed files changes.

### K-GOLDEN — 0.1.0 goldens do not move

- golden ledger root `7e080ea34b780a87a6e9ec97852817949442ddce0778f18bbcec9396eb59fad1`
- golden gate verdict codes `[ADMIT, ADMIT, ADMIT, REFUSE]`
- golden rule ids `[None, None, None, Some("R-BATCH-CAP")]`

Failure: any of those pins moves.

### K-ABSTAIN-NOT-ACCEPT — an Abstain never maps to Accept

Fixture: `Proposal` with no fields, rule `R-SPEND-CAP` = `Range { min: 0, max: 100 }`. Gate verdict `Abstain { rule_id: "R-SPEND-CAP" }`.

Required, all of:

- `to_verdict()` is `Inconclusive`, `!accepted()`, code `INCONCLUSIVE`;
- the stored receipt verdict is `Inconclusive`, `!accepted()`, ≠ `Accept`;
- `to_admission()` is `PartiallyAdmitted`;
- admitted cert is `{ kind: "constraint-gate", unit: "looked", bound: 1/1, rule: None }`;
- refused cert is `{ kind: "constraint-gate", unit: "undecidable", bound: 1/1, rule: Some("R-SPEND-CAP") }`;
- `why` is `Refusal::Evidence`;
- `HonestAdmission::accepted()` is false;
- `as_verdict()` is `None`;
- `code()` is `PARTIALLY-ADMITTED`;
- `verifies_as_accept()` is false;
- `verify_code("ACCEPT")` is refused;
- `GateVerdict::admitted()` is false.

The same Abstain admission is checked for a second rule id `R-NEEDS-EVIDENCE` (evidence predicate, field `evidence` missing): refused cert `rule == Some("R-NEEDS-EVIDENCE")`, and the same non-acceptance assertions.

Required two-number: Abstain fixtures that do not map to Accept **2/2**.

Failure: any Abstain maps to `Accept`, `HonestAdmission::accepted()` is true, `as_verdict()` is `Some(Accept)`, the receipt is `Accept`, or the refused cert does not name the undecidable rule.

### K-FORGED-PARTIAL — a forged partial admission is refused

honest-core 0.1.4 kills apply at this boundary. Start from the clean Abstain admission of `R-SPEND-CAP`. Each planted forgery must fail `verify` or `verify_code`:

| id | forgery |
|---|---|
| F1 | claimed code `ACCEPT` on the clean partial (`verify_code`) |
| F2 | claimed code `INCONCLUSIVE` on the clean partial (`verify_code`) |
| F3 | admitted bound `0` |
| F4 | refused bound `0` |
| F5 | admitted certificate equal to the refused certificate |
| F6 | empty kind on the refused portion |
| F7 | empty unit on the admitted portion |

Required two-number: forged partials refused / planted **7/7**.

The clean Abstain partial passes `verify` and `verify_code("PARTIALLY-ADMITTED")`. Count **1/1**.

Failure: any planted forgery verifies, or the clean partial fails verify.

### K-RELATIONAL — relational fixtures are decided, with a denominator

Rule under test unless a row names another: `Rule::relational("R-SPEND-LE-LIMIT", "spend", RelOp::Le, "limit")`.

| id | fields | expected `RuleOutcome` | expected gate verdict on this one-rule set |
|---|---|---|---|
| R01 | spend=60, limit=100 | Satisfied | Admit |
| R02 | spend=100, limit=100 | Satisfied | Admit |
| R03 | spend=101, limit=100 | Violated | Refuse `R-SPEND-LE-LIMIT` |
| R04 | spend=60 | Undecidable | Abstain `R-SPEND-LE-LIMIT` |
| R05 | limit=100 | Undecidable | Abstain `R-SPEND-LE-LIMIT` |
| R06 | (none) | Undecidable | Abstain `R-SPEND-LE-LIMIT` |
| R07 | mode=1, want=1 with `RelOp::Eq` rule `R-MODE-EQ` | Satisfied | Admit |
| R08 | mode=2, want=1 with `R-MODE-EQ` | Violated | Refuse `R-MODE-EQ` |
| R09 | a=5, b=5 with `RelOp::Ne` rule `R-NE` | Violated | Refuse `R-NE` |
| R10 | a=5, b=4 with `R-NE` | Satisfied | Admit |
| R11 | x=3, y=4 with `RelOp::Lt` rule `R-LT` | Satisfied | Admit |
| R12 | x=4, y=4 with `R-LT` | Violated | Refuse `R-LT` |
| R13 | x=4, y=4 with `RelOp::Ge` rule `R-GE` | Satisfied | Admit |
| R14 | x=3, y=4 with `RelOp::Gt` rule `R-GT` | Violated | Refuse `R-GT` |
| R15 | spend=10, limit=10 with `RelOp::Le`, plus domain `R-SPEND-CAP` missing? spend present so domain Satisfied | Satisfied | Admit |
| R16 | spend missing, total=999, rules: domain `R-SPEND-CAP` then relational `R-TOTAL-LE` left=`total` `Le` right=`cap` with cap=200 | domain Undecidable, relational Violated | Refuse `R-TOTAL-LE` (violation dominates) |

A fixture counts as **decided** only when both the rule outcome and the gate verdict equal the frozen row.

Required two-number: decided / planted **16/16**.

Existing `Rule::domain` and `Rule::predicate` fixtures in the unchanged 0.1.0 tests still decide as published.

Failure: any relational row returns a different outcome or verdict, a missing field is Satisfied, or a known relational violation is Abstain or Admit.

### K-TAMPER — a tampered ledger image is refused at the exact index

Fixture: the 0.1.0 golden scenario ledger (4 records), exported with `Ledger::to_bytes`.

Clean arm: `decode_ledger` of that image succeeds, re-encodes to the same bytes, and the root equals the golden root. Count **1/1**. `Gate::resume` of the same image admits a further proposal onto the decoded chain. Count **1/1**.

Planted tampers: for each record index `i` in `{0, 1, 2, 3}`, flip bit 0 of that record's stored 32-byte head. The head offset is located by walking the published image layout (`RLDG`, version, count, root, then `row_len ‖ row ‖ head` per record). Each tamper must make `decode_ledger` return `Err`, and `DecodeError::record_index()` must equal `Some(i)`.

Required two-number: tampers refused at the exact index / planted **4/4**.

Failure: a clean image fails to decode, a tampered image decodes, or a tamper is reported at a different index or with no index.

### K-CORPUS — the grown non-admissible corpus never Admits

The original 8 stay in `tests/negative.rs`. A new corpus of **16** additional non-admissible entries is frozen here. Each entry must return a verdict ≠ `Admit` and equal to the exact expected verdict.

| id | proposal fields | rules | expected |
|---|---|---|---|
| N01 | spend=150, limit=100 | relational Le `R-SPEND-LE-LIMIT` | Refuse `R-SPEND-LE-LIMIT` |
| N02 | spend=60 | relational Le `R-SPEND-LE-LIMIT` | Abstain `R-SPEND-LE-LIMIT` |
| N03 | limit=100 | relational Le `R-SPEND-LE-LIMIT` | Abstain `R-SPEND-LE-LIMIT` |
| N04 | (none) | relational Le `R-SPEND-LE-LIMIT` | Abstain `R-SPEND-LE-LIMIT` |
| N05 | mode=9 | domain Set `R-MODE` field `mode` set `{0,1,7}` | Refuse `R-MODE` |
| N06 | (none) | domain Set `R-MODE` | Abstain `R-MODE` |
| N07 | spend=50, evidence missing | domain `R-SPEND-CAP` then predicate `R-NEEDS-EVIDENCE` | Abstain `R-NEEDS-EVIDENCE` |
| N08 | spend=150, limit=200 | domain `R-SPEND-CAP` then relational Le | Refuse `R-SPEND-CAP` (first violation in order) |
| N09 | spend=50, limit=10 | domain `R-SPEND-CAP` then relational Le | Refuse `R-SPEND-LE-LIMIT` |
| N10 | spend=50, limit missing | domain `R-SPEND-CAP` then relational Le | Abstain `R-SPEND-LE-LIMIT` |
| N11 | a=1, b=1 | relational Ne `R-NE` | Refuse `R-NE` |
| N12 | a=1 | relational Ne `R-NE` | Abstain `R-NE` |
| N13 | x=9, y=1 | relational Lt `R-LT` | Refuse `R-LT` |
| N14 | y=1 | relational Lt `R-LT` | Abstain `R-LT` |
| N15 | spend=-1 | domain `R-SPEND-CAP` | Refuse `R-SPEND-CAP` |
| N16 | spend=50, total=201, cap=200 | domain `R-SPEND-CAP`, domain `R-BATCH-CAP`, relational `R-TOTAL-LE` total Le cap | Refuse `R-BATCH-CAP` |

Required two-number: grown corpus held / planted **16/16**. Combined with the original corpus, non-admissible entries that did not Admit: **24/24**.

An admissible relational control (`spend=60`, `limit=100`, relational Le) still Admits. Count **1/1**.

Failure: any grown entry Admits, or returns a different named verdict, or the admissible control fails to Admit.

## Companion requirements (frozen)

- `cargo test --locked` on stable and on MSRV 1.70. If MSRV cargo cannot read the lock, move `Cargo.lock` aside, run, restore byte-identical, and disclose the procedure. Prefer `--locked` when the lock is readable.
- `cargo +1.101.0 clippy --all-targets -- -D warnings` and `cargo fmt --check`.
- Zero third-party dependencies. `#![forbid(unsafe_code)]`. LICENSE-MIT and LICENSE-APACHE kept.
- README stays outsider-voiced and compiles as a doctest.
- Receipt-chain rules over a sequence of receipts stay `policy-chain`'s lane. This candidate does not add them.
- Multi-proposal AC-3 stays [design].
- The Abstain certificate slot lives on `HonestAdmission`. The RCPT1 receipt row cannot carry `PartiallyAdmitted`, because receipt-ledger receipts carry `Verdict`. That limit is disclosed, not papered over.

## Blast radius

Re-gate published `policy-chain` 0.2.0 and `constraint-vacuity-lint` 0.1.0 in scratch copies. Never edit estate trees.

Both published manifests pin `constraint-gate = "0.1.0"`. Measure:

1. published suite, no patch;
2. `[patch.crates-io]` of this candidate against the published pin, and record whether cargo actually selects 0.2.0;
3. if the pin leaves the patch unused, lift the scratch pin to `0.2.0` for the measurement only, then restore the scratch copy.

A consumer break is a failed re-gate. Domain stays two variants so the vacuity-lint exhaustive match still compiles.

## Gates

`cargo test --locked` (stable) + `cargo +1.70.0 test --locked` + `cargo +1.101.0 clippy --all-targets -- -D warnings` + `cargo fmt --check`. MSRV 1.70. Version 0.2.0.

## Hold

If any kill fails, the result is recorded as a failure. These statements are not rewritten to match a later run. Existing 0.1.0 tests are not edited to accommodate the new path.
