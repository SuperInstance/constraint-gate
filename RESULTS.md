# constraint-gate 0.2.0 — RESULTS

The HARD-CONSTRAINT ADMISSION primitive: a proposed agent action that violates
a rule is STRUCTURALLY refused (typed verdict + receipt), not flagged-later.
The boundary/membrane + refusal organ of the constitutional stack.

Candidate 0.2.0 session. Nothing published in that session. Root gates and publishes. Subsequently published on crates.io (max 0.2.0 at this prose correction).

PRE-REGISTRATION.md frozen 2027-01-01T02:17:09Z, before the first candidate
`cargo test`. sha256
`71eb128957deb1f7833698bbf1b0e83ff51ee4cdc016e96ffa1081ad5f99b566`.
The file was not edited after that hash.

## Composition (not duplication)

- `honest-core 0.1.4` (by version): the closed `Verdict`/`Refusal` vocabulary
  and the additive `Admission` type. Legacy mapping unchanged:
  Admit→`Accept`; Refuse→`Refusal::Infeasible`; Abstain→`Inconclusive`.
  `GateVerdict::to_admission` is the new certificate slot.
- `receipt-ledger 0.2.0` (by version): every admission decision emits a
  `Receipt` into a hash-chained `Ledger`. `decode_ledger` is
  `Ledger::from_bytes`.
- `constraint-theory-core`: NOT a dependency — published versions declare
  MSRV 1.75, above this crate's 1.70. Mapping stays in
  `docs/constraint-theory-core-mapping.md`.
- `ternary-engine-q32`: NOT a dependency. The three-valued logic here is
  carried by plain enums.
- Zero third-party dependencies beyond our own crates. `weight-journal 0.1.2`
  comes transitively via receipt-ledger.
- Constants: proposal encoding tag `CGPT1`, decision action kind
  `admit-decision`. MSRV 1.70, `#![forbid(unsafe_code)]`,
  `#![warn(missing_docs)]`, edition 2021.
- Locked `Cargo.lock` sha256
  `ed2ec46f6e825844c8aade82da9392419683440b303d6ec2ccdac98e6d244cae`.
  Lock pins honest-core 0.1.4, receipt-ledger 0.2.0, weight-journal 0.1.2.
  Lock format v3. MSRV `cargo +1.70.0 test --locked` read the lock; the
  lock-aside procedure was not needed.

## [measured] Test counts

`cargo test --locked` (stable 1.99.1): **40 passed, 0 failed**.

| target | tests |
|---|---|
| `src/lib.rs` unit tests | 14 |
| `tests/admit.rs` | 5 |
| `tests/golden.rs` | 3 |
| `tests/negative.rs` | 4 |
| `tests/admission.rs` | 4 |
| `tests/relational.rs` | 2 |
| `tests/decode.rs` | 3 |
| `tests/corpus.rs` | 3 |
| doctests | 2 |
| **total** | **40** |

`cargo +1.70.0 test --locked`: **40 passed, 0 failed**.

0.1.0 was 26/26. The rise is additive. The four 0.1.0 test files hashed in
PRE-REGISTRATION.md stayed byte-identical:

| file | sha256 |
|---|---|
| `tests/negative.rs` | `448538a55e8985f09d9819cb01f49ac225f327ad6aa6bfdc1568e55dba4660cc` |
| `tests/golden.rs` | `f892d7dce4027dfe7ee22161bf9506b99681aee9abd995d39e9a6f4d65dd06f0` |
| `tests/admit.rs` | `9518f729902c415b9ba2fd489b51c880a151504be3df123660c643c48ae890d7` |
| `tests/common/mod.rs` | `f7abd4619abcb42d211bc40e8440e329458fd822b58af8d4f64947290550cf19` |

## [measured] The three-valued verdict (the heart)

| GateVerdict | trit | receipt `Verdict` | `to_admission` |
|---|---|---|---|
| `Admit` | +1 | `Accept` | `Decided(Accept)` |
| `Refuse { rule_id }` | -1 | `Refuse(Refusal::Infeasible)` + Cert naming the rule | `Decided` of that same refusal |
| `Abstain { rule_id }` | 0 | `Inconclusive` — never `ACCEPT` | `PartiallyAdmitted`; refused cert names the rule |

- A missing field is undecidable, never a silent pass.
- A known violation dominates uncertainty regardless of rule order.
- Empty rule set admits vacuously.
- An Abstain is refuse-closed. `GateVerdict::admitted()` is false.
  `HonestAdmission::accepted()` is false. The proposal does not proceed.

## [measured] Abstain certificate slot

Fixture: missing `spend`, rule `R-SPEND-CAP`.

- receipt verdict `INCONCLUSIVE`, `!accepted()`, ≠ `Accept`
- `to_admission()` = `PartiallyAdmitted`
- admitted cert `{ kind: "constraint-gate", unit: "looked", bound: 1/1, rule: None }`
- refused cert `{ kind: "constraint-gate", unit: "undecidable", bound: 1/1, rule: Some("R-SPEND-CAP") }`
- `why` = `Refusal::Evidence`
- code `PARTIALLY-ADMITTED`
- `as_verdict()` = `None`
- `verify_code("ACCEPT")` refused

Second fixture `R-NEEDS-EVIDENCE`: refused cert `rule == Some("R-NEEDS-EVIDENCE")`, same non-acceptance checks.

**Abstain fixtures that did not map to Accept: 2/2.**

The receipt row still carries `Verdict`. The certificate slot lives on
`HonestAdmission` beside the receipt. That limit is disclosed.

## [measured] Kills

### K-LEGACY — original 0.1.0 kills re-fired

`tests/negative.rs` unchanged. Original corpus **8/8**. Abstain receipt
still `Inconclusive`. Refuse receipt still names `R-SPEND-CAP`.
**Kill status: NOT triggered.**

### K-GOLDEN — 0.1.0 goldens did not move

- golden ledger root `7e080ea34b780a87a6e9ec97852817949442ddce0778f18bbcec9396eb59fad1`
- golden gate verdict codes `[ADMIT, ADMIT, ADMIT, REFUSE]`
- golden rule ids `[None, None, None, Some("R-BATCH-CAP")]`

**Kill status: NOT triggered.**

### K-ABSTAIN-NOT-ACCEPT

**2/2.** **Kill status: NOT triggered.**

### K-FORGED-PARTIAL

Planted forgeries F1–F7 each failed `verify` or `verify_code`.
**forged refused / planted: 7/7.**
Clean Abstain partial passed `verify` and `verify_code("PARTIALLY-ADMITTED")`: **1/1.**
**Kill status: NOT triggered.**

### K-RELATIONAL

Frozen rows R01–R16. A row counts as decided only when the rule outcome
and the gate verdict both match.
**relational decided / planted: 16/16.**
**Kill status: NOT triggered.**

### K-TAMPER

Clean golden image decoded and re-encoded: **1/1**.
`Gate::resume` continued the chain: **1/1**.
Bit 0 of each stored head, records 0..3, refused with `record_index() == Some(i)`.
**tamper named / planted: 4/4.**
**Kill status: NOT triggered.**

### K-CORPUS

Grown corpus N01–N16: **16/16** held, none Admitted.
Original corpus re-fired in the new suite as well: **8/8**.
Combined non-admissible entries that did not Admit: **24/24**.
Admissible relational control Admitted: **1/1**.
**Kill status: NOT triggered.**

## [measured] Sequence caught by a rule over the proposal

Unchanged seed scenario: spend 60/70/80 each Admit, batch total 210
`Refuse { rule_id: "R-BATCH-CAP" }`. Ledger verifies `Anchored { records: 4 }`.

## Gates (all run, all green)

| gate | result |
|---|---|
| `cargo test --locked` (stable 1.99.1) | 40 passed, 0 failed |
| `cargo +1.70.0 test --locked` | 40 passed, 0 failed; lock readable, not moved |
| `cargo +1.101.0 clippy --all-targets --locked -- -D warnings` | clean |
| `cargo fmt --check` | clean |

No fmt or clippy drift repair was required on the 0.1.0 sources beyond the
additive 0.2.0 edits.

## Blast radius [measured]

Scratch copies only. Estate trees were not edited.

| consumer | published pin | published suite | `[patch.crates-io]` of 0.2.0 against published pin | lifted scratch pin `0.2.0` |
|---|---|---|---|---|
| policy-chain 0.2.0 | `constraint-gate = "0.1.0"` | 92/92 stable | patch unused; cargo kept 0.1.0 | 92/92 stable and 92/92 on 1.70.0 |
| constraint-vacuity-lint 0.1.0 | `constraint-gate = "0.1.0"` | 30/30 stable | patch unused; cargo kept 0.1.0 | 30/30 stable and 30/30 on 1.70.0 |

Lifting the scratch pin also moved honest-core from 0.1.2 to 0.1.4 in both
consumer graphs, because constraint-gate 0.2.0 depends on honest-core 0.1.4.
policy-chain then resolved receipt-ledger 0.1.0 and 0.2.0 side by side.
constraint-vacuity-lint resolved receipt-ledger 0.2.0. Published consumers
still pin constraint-gate 0.1.0 until root moves those pins.

## Honest limitations

- Admission is per-proposal. A rule over a receipt *chain* stays
  `policy-chain`'s lane.
- The Abstain receipt still records `Inconclusive`. The undecidable rule id
  is on `GateVerdict` and on `to_admission`. The RCPT1 row cannot carry
  `PartiallyAdmitted`.
- A partial admission is not a partial permission.
- Duplicate field names are documented (first wins for lookup; encoding stays
  deterministic) but not rejected.
- Multi-proposal AC-3 stays [design].
- Published policy-chain 0.2.0 and constraint-vacuity-lint 0.1.0 still pin
  constraint-gate 0.1.0.

## What stayed [design]

- Receipt-chain rules.
- Depending on `constraint-theory-core`.
- A verdict-log emitter for gate runs.
- Writing the Abstain partial admission into the receipt row. That would
  require a receipt-ledger change; this candidate does not make it.
