# constraint-theory-core mapping for constraint-gate

Stage 1 maps the finite-domain CSP ideas of `constraint-theory-core` onto
`constraint-gate` **without depending on the crate**. Every published version
of `constraint-theory-core` (0.1.0 through 2.2.1, checked via the crates.io
API on 2026-12-31) declares `rust-version = "1.75"`, above this crate's MSRV
1.70; depending on it would break the `cargo +1.70.0 test` gate. The
precedent is `receipt-ledger`'s map-without-depending document for
`verdict-log` (`docs/verdict-log-mapping.md`).

## What maps to what

| constraint-theory-core concept | constraint-gate stage 1 | notes |
|---|---|---|
| CSP variable domain (finite set of admissible values) | `Domain::Range { min, max }` / `Domain::Set(&[i64])` | integer domains only in stage 1; booleans are `Set(&[0, 1])` |
| constraint check on an assignment (arc-consistency membership) | `Rule::domain(id, field, domain)` → `RuleOutcome::Satisfied \| Violated` | membership is the decidable fragment: in-domain supports, out-domain refutes |
| AC-3 propagation / MRV-FC backtracking over many variables | NOT used in stage 1 | a single admission decision evaluates each rule once against one proposal; there is no search space to prune. Stage 2 may add multi-proposal propagation if a use case demands it |
| unsatisfiable / no solution | `GateVerdict::Refuse { rule_id }` | a violated hard constraint is structural infeasibility, mapped to honest-core `Refusal::Infeasible` |
| — (no third value in classical CSP) | `RuleOutcome::Undecidable` → `GateVerdict::Abstain` | the ternary addition: a rule whose truth cannot be decided from the given information (missing field, absent evidence) is never collapsed into satisfied; the gate refuses closed |
| Pythagorean snapping / quantizer modules | not used | stage 1 values are exact integers; no snapping needed |

## Why the third value has no CSP counterpart

Classical CSPs are binary at the decision layer: satisfiable or not. The
ternary ontology of the constitutional stack adds the third value —
undecidable-from-the-given-information — and the gate's contract is that this
value refuses closed rather than being resolved by search, default, or guess.
That is a property of the admission contract, not of the solver, which is why
stage 1 keeps the solver's domain semantics and adds the third value at the
rule layer (`RuleOutcome::Undecidable`).

## 0.2.0 addition

`Rule::relational` adds a cross-field comparison (`Eq`, `Ne`, `Lt`, `Le`,
`Gt`, `Ge`). Both named fields must be declared. A missing field stays
`Undecidable`. This is still a single admission check, not AC-3 search.
`Domain` remains `Range` and `Set`.

## Stage 2 candidates

- Multi-proposal propagation (AC-3 over a batch's field assignments) if a
  concrete use case needs pruning before admission.
- Depending on `constraint-theory-core` once a release declares MSRV <= 1.70,
  or once this crate's MSRV is raised by house decision.
