# constraint-gate 0.1.0 — Stage 1 RESULTS

The HARD-CONSTRAINT ADMISSION primitive: a proposed agent action that violates
a rule is STRUCTURALLY refused (typed verdict + receipt), not flagged-later.
The boundary/membrane + refusal organ of the constitutional stack. `publish = false`.

## Composition (not duplication)

- `honest-core 0.1.2` (by version): the closed `Verdict`/`Refusal` vocabulary
  (Admit→`Accept`; Refuse→`Refusal::Infeasible`; Abstain→`Inconclusive`) and
  the typed `Cert`/`Value` the refusals carry (the violated rule id rides the
  certificate's `rule` slot — no ad-hoc strings in a closed vocabulary).
- `receipt-ledger 0.1.0` (by version): every admission decision emits a
  `Receipt` into a hash-chained `Ledger` (`payload_sha256` of the proposal's
  canonical encoding, verdict, HLC logical time), so the ruling is itself
  auditable and replayable.
- `constraint-theory-core`: NOT a dependency — every published version
  (0.1.0…2.2.1, checked via the crates.io API 2026-12-31) declares MSRV 1.75,
  above this crate's 1.70. Its finite-domain CSP ideas are mapped onto
  `Domain`/`Rule` in `docs/constraint-theory-core-mapping.md` (membership is
  the decidable fragment; AC-3 search is not used — a single admission has no
  search space), following the receipt-ledger map-without-depending precedent.
- `ternary-engine-q32 0.2.0`: NOT a dependency — its ternary is packed
  fixed-point inference tiles (Q32 matvec/MLP), not a verdict ontology. The
  three-valued logic here is carried by plain enums (`RuleOutcome`,
  `GateVerdict`) with a `tristate() -> {-1, 0, +1}` mapping to the thesis.
- Zero third-party dependencies beyond our own crates (both deps have none
  either; `weight-journal 0.1.2` comes transitively via receipt-ledger for
  the `Hlc` word).
- Constants: proposal encoding tag `CGPT1`, decision action kind
  `admit-decision`. MSRV 1.70, `#![forbid(unsafe_code)]`,
  `#![warn(missing_docs)]`, edition 2021.

## [measured] Test counts

`cargo test` (stable 1.99.1): **26 passed, 0 failed** — 12 unit + 5 admit +
3 golden + 4 negative + 2 doctests (lib example + README example).

`cargo +1.70.0 test`: **26 passed, 0 failed**. Cargo.lock moved aside for the
run and restored byte-identical afterwards; sha256
`a37e6a5692c4c92112172dabe93a056496ca29eb8a24dc2909bc85a5c43a616a` before and
after. (The lock is format v3 under both toolchains because the package
declares `rust-version = "1.70"` — below 1.78, cargo keeps the v3 lock format,
so the 1.70 run regenerated identical bytes.)

## [measured] The three-valued verdict (the heart)

| GateVerdict | trit | honest-core Verdict | receipt record |
|---|---|---|---|
| `Admit` | +1 | `Accept` | `ACCEPT` |
| `Refuse { rule_id }` | -1 | `Refuse(Refusal::Infeasible)` + `Cert { kind: "constraint-gate", unit: "hard-constraint", bound: 1/1, rule: Some(rule_id) }` | `REFUSE-INFEASIBLE` (rule id in the cert, encoded in the RCPT1 row) |
| `Abstain { rule_id }` | 0 | `Inconclusive` | `INCONCLUSIVE` — never `ACCEPT` |

- A missing field is undecidable, never a silent pass (`RuleOutcome::
  Undecidable` at the rule layer; tested).
- A known violation dominates uncertainty regardless of rule order (tested,
  both orders): a proposal that definitely violates one rule while another is
  undecidable is `Refuse`d — the violation is the stronger fact.
- Empty rule set admits vacuously (documented; the caller's declaration).

## [measured] Refusal / abstain correctness (the pre-registered kill)

Kill criterion: *if a violating OR uncertain proposal is ever Admitted, the
gate is unsound.* Executable as `tests/negative.rs`:

- `kill_no_violating_or_uncertain_proposal_is_ever_admitted`: an 8-entry
corpus (4 violating, 4 uncertain); every verdict is asserted ≠ `Admit` AND
equal to the exact expected `Refuse { rule_id }` / `Abstain { rule_id }`;
the corpus covers both non-admit values and an admissible proposal does
admit (the gate is not trivially closed). **PASSED on stable and 1.70.**
- `kill_abstain_receipts_are_never_read_as_acceptance`: the stored receipt
  verdict is `Inconclusive`, `!accepted()`, ≠ `Accept`. **PASSED.**
- `kill_refuse_receipts_name_the_rule_in_the_certificate`: stored refusal
  cert `rule == Some("R-SPEND-CAP")`. **PASSED.**

**Kill status: NOT triggered.** No violating or uncertain proposal was ever
admitted on either toolchain.

## [measured] Sequence caught by a rule over the proposal

Seed scenario (`tests/common/mod.rs`): three steps declaring spend 60/70/80 —
each under the per-step cap of 100, each `Admit`ted — then a batch proposal
declaring total = 210, over the batch cap of 200. Under the full rule set,
`R-SPEND-CAP` is undecidable on the batch (no `spend` field) but the known
violation dominates: the sequence is caught as
`Refuse { rule_id: "R-BATCH-CAP" }`. All four decisions land in one ledger,
which verifies `Anchored { records: 4 }`.

## [measured] Golden pins and two-run determinism

- **golden ledger root**: `7e080ea34b780a87a6e9ec97852817949442ddce0778f18bbcec9396eb59fad1`
- **golden gate verdict codes**: `[ADMIT, ADMIT, ADMIT, REFUSE]`, rule ids
  `[None, None, None, Some("R-BATCH-CAP")]`
- **golden receipt trace**: 4 lines pinned in `tests/golden.rs` (position,
  actor, action kind, honest-core verdict code, payload digest, chain head).
- `two_run_determinism_same_verdicts_same_root_same_bytes`: the scenario is
  rebuilt from scratch and verdicts, root, `to_bytes()` and trace are all
  asserted equal. **PASSED.**

## Gates (all run, all green)

| gate | result |
|---|---|
| `cargo test` (stable 1.99.1) | 26 passed, 0 failed |
| `cargo +1.70.0 test` | 26 passed, 0 failed; lock aside/restore byte-identical |
| `cargo clippy --all-targets -- -D warnings` | clean |
| `cargo fmt --check` | clean |

## Honest limitations (stage 1)

- Admission is per-proposal. A rule over a receipt *chain* (a violation that
  only exists across receipts) is stage 2 (`policy-chain`'s lane).
- The undecidable rule id of an `Abstain` lives in the `GateVerdict` and the
  goldens, not in the receipt verdict slot (honest-core's closed vocabulary
  has no slot for it; `Inconclusive` carries no payload).
- Duplicate field names are documented (first wins for lookup; encoding stays
  deterministic) but not rejected.

## What stage 2 needs

1. Receipt-chain rules: evaluate over the ledger's receipt sequence (the
   sequence-level breach the reviews name) — likely shared with `policy-chain`.
2. Optional: depend on `constraint-theory-core` once a release declares MSRV
   ≤ this crate's, or if house raises MSRV; multi-proposal AC-3 propagation
   only if a concrete use case needs pruning before admission.
3. Ledger image decoding for the gate's own export (receipt-ledger's later
   stage), and a `verdict-log/run/v1` emitter for gate runs (mapping table
   pattern already exists in receipt-ledger).
4. Publish after the root gate: repo-from-tarball, root diff-review, Flash
   gate. Name verified FREE on 2026-12-31 (crates.io 404).
