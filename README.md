# constraint-gate

A hard-constraint admission gate for proposed agent actions.

When an automated system proposes an action — move a pallet, ship a batch,
spend a budget — most systems let the action through and flag problems later,
if anyone looks. `constraint-gate` does the opposite: a proposed action that
violates a rule is **structurally refused** at admission time. The refusal is
not a warning; it is a typed verdict, and the proposal cannot proceed.

## The third value is the heart

The gate's verdict is ternary, {-1, 0, +1} — not a binary pass/fail with a
"maybe" bolted on:

| verdict | trit | what it means |
|---|---|---|
| `Admit` | +1 | every rule is satisfied; the action may proceed |
| `Refuse { rule_id }` | -1 | a rule is violated; the action structurally cannot proceed, and the exact violated rule is named |
| `Abstain { rule_id }` | 0 | a rule's truth is undecidable from the information the proposal carries; the gate **refuses closed** — it never silently admits |

Undecidability usually enters through a field the proposal does not declare:
a rule that reads `spend` cannot be satisfied by a proposal that never says
what it will spend. The gate does not guess, does not round up, does not
coin-flip — it abstains, and the refusal is recorded as such.

Constraint as identity: an action that **cannot** be admitted is
constitutionally different from one merely told not to.

## Every decision is receipted

Each admission decision emits a `receipt-ledger` receipt into a hash-chained
ledger, so the ruling itself is auditable — who decided (the gate authority),
what was proposed (SHA-256 of the proposal's canonical encoding), and what
the ruling was, mapped onto `honest-core`'s closed verdict vocabulary:

- `Admit` → `Accept`
- `Refuse { rule_id }` → `Refuse(Refusal::Infeasible)` carrying a certificate
  whose `rule` field names the violated rule
- `Abstain` → `Inconclusive` — a record that can never be read downstream as
  an acceptance

## Example

```rust
use constraint_gate::{admit, Domain, Gate, GateVerdict, Proposal, Rule};

let rules = vec![Rule::domain(
    "R-SPEND-CAP",
    "spend",
    Domain::Range { min: 0, max: 100 },
)];

// admissible: admitted, and receipted
let ok = Proposal::new("robot-1", "move-pallet", vec![("spend", 60)]);
assert_eq!(admit(&ok, &rules), GateVerdict::Admit);

// violating: structurally refused, exact rule named
let over = Proposal::new("robot-1", "move-pallet", vec![("spend", 150)]);
assert_eq!(admit(&over, &rules), GateVerdict::Refuse { rule_id: "R-SPEND-CAP" });

// uncertain: the field a rule needs is missing -> refuse-closed
let silent = Proposal::new("robot-1", "move-pallet", vec![]);
assert_eq!(admit(&silent, &rules), GateVerdict::Abstain { rule_id: "R-SPEND-CAP" });

// receipted gates: one ledger, every ruling auditable
let mut gate = Gate::new("admission", rules);
let adm = gate.admit(&over, receipt_ledger::Hlc::new(1_700_000_000_000, 0).unwrap().0).unwrap();
assert!(!adm.receipt.verdict.accepted());
let anchor = gate.ledger().anchor();
assert!(gate.ledger().verify(Some(&anchor)).is_ok());
```

## Rules

A `Rule` is a hard constraint over a proposal's fields, evaluated
three-valuedly (`RuleOutcome::Satisfied | Violated | Undecidable`):

- `Rule::domain(id, field, domain)` — finite-domain membership: the field must
  be declared and its value must lie in a `Domain::Range` or `Domain::Set`.
  A missing field is undecidable, never a silent pass. (This is the decidable
  membership fragment of the CSP/AC-3 machinery in `constraint-theory-core`,
  mapped without depending on it — see `docs/constraint-theory-core-mapping.md`.)
- `Rule::predicate(id, check)` — an arbitrary checked predicate over the whole
  proposal, returning its own three-valued outcome.

Evaluation is deterministic and side-effect-free: rules are evaluated in set
order; a known violation dominates uncertainty (a proposal that definitely
violates one rule while another is undecidable is `Refuse`ed — the violation
is the stronger fact). An empty rule set is satisfied vacuously and admits;
declaring no rules is the caller's declaration, and the gate still receipts it.

## Sequences

Stage 1 admits per-proposal. A sequence of individually admissible steps can
still breach a rule over the composed proposal (the golden test ships one:
three steps of spend 60/70/80, each under the per-step cap, then a batch of
total 210 over the batch cap — caught as `Refuse { rule_id: "R-BATCH-CAP" }`,
all four decisions in one ledger). Rules over receipt *chains* — a violation
that only exists across receipts — are stage 2 (`policy-chain`'s lane).

## What this is not

- It does not generate or repair proposals; it only decides admission.
- It does not decode an exported ledger image (that is `receipt-ledger`'s
  later stage).
- An `Abstain` receipt records `Inconclusive`; the undecidable rule id lives
  in the `GateVerdict` the caller holds and in the pinned goldens, not in the
  receipt verdict slot (honest-core's closed vocabulary has no slot for it).

## Honesty notes

- MSRV 1.70; `#![forbid(unsafe_code)]`; zero third-party dependencies beyond
  our own published crates (`honest-core` 0.1.2, `receipt-ledger` 0.1.0).
- `constraint-theory-core` and `ternary-engine-q32` are deliberately not
  dependencies (MSRV / fit reasons documented in `RESULTS.md`).
- Golden-pinned verdicts and receipts; two-run determinism is a test.

## License

MIT OR Apache-2.0 (see `LICENSE-MIT` and `LICENSE-APACHE`).
