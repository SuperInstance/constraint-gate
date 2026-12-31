#![allow(dead_code)]
//! Shared seed fixtures for the integration tests.

use constraint_gate::{Domain, Gate, GateVerdict, Proposal, Rule, RuleOutcome};
use receipt_ledger::{digest_hex, Hlc, Ledger};

/// Fixed physical time for the seed run: 1700000000000 ms (house convention,
/// same as receipt-ledger's fixtures).
pub fn ts(logical: u16) -> u64 {
    Hlc::new(1_700_000_000_000, logical).unwrap().0
}

/// Per-step rule set: one spend cap. A proposal that does not declare
/// "spend" leaves this rule undecidable (refuse-closed).
pub fn step_rules() -> Vec<Rule> {
    vec![Rule::domain(
        "R-SPEND-CAP",
        "spend",
        Domain::Range { min: 0, max: 100 },
    )]
}

/// Full rule set: the spend cap plus a batch cap over the "total" field.
pub fn full_rules() -> Vec<Rule> {
    vec![
        Rule::domain("R-SPEND-CAP", "spend", Domain::Range { min: 0, max: 100 }),
        Rule::domain("R-BATCH-CAP", "total", Domain::Range { min: 0, max: 200 }),
    ]
}

/// Predicate rule: decided only when the proposal declares an "evidence"
/// field; otherwise undecidable.
pub fn evidence_rule() -> Rule {
    Rule::predicate("R-NEEDS-EVIDENCE", needs_evidence)
}

fn needs_evidence(proposal: &Proposal) -> RuleOutcome {
    match proposal.field("evidence") {
        Some(_) => RuleOutcome::Satisfied,
        None => RuleOutcome::Undecidable,
    }
}

/// The seed scenario: three individually admissible steps whose sum breaches
/// the batch cap.
///
/// Steps declare spend 60/70/80 — each within the per-step cap of 100, so
/// each is Admitted under step_rules(). The batch proposal declares
/// total = 60 + 70 + 80 = 210, over the batch cap of 200: under full_rules()
/// R-SPEND-CAP is undecidable on the batch (no "spend" field) but the known
/// violation dominates, so the sequence is caught as
/// Refuse { rule_id: "R-BATCH-CAP" }. All four decisions land in one ledger.
pub struct Scenario {
    /// The four verdicts, in decision order.
    pub verdicts: Vec<GateVerdict>,
    /// The ledger holding all four admission-decision receipts.
    pub ledger: Ledger,
}

pub fn scenario() -> Scenario {
    let steps = [("lift", 60_i64), ("shift", 70), ("place", 80)];
    let mut step_gate = Gate::with_ledger("admission", step_rules(), Ledger::new());
    let mut verdicts = Vec::new();
    for (i, (kind, spend)) in steps.iter().enumerate() {
        let p = Proposal::new("robot-1", kind, vec![("spend", *spend)]);
        let adm = step_gate.admit(&p, ts(i as u16)).unwrap();
        verdicts.push(adm.verdict);
    }
    let ledger = step_gate.into_ledger();

    let total: i64 = steps.iter().map(|(_, s)| *s).sum();
    let mut batch_gate = Gate::with_ledger("admission", full_rules(), ledger);
    let batch = Proposal::new("robot-1", "ship-batch", vec![("total", total)]);
    let adm = batch_gate.admit(&batch, ts(steps.len() as u16)).unwrap();
    verdicts.push(adm.verdict);
    let ledger = batch_gate.into_ledger();

    Scenario { verdicts, ledger }
}

/// A canonical per-decision trace of a ledger: one line per receipt with the
/// position, labels, honest-core verdict code, payload digest and chain head.
/// Pinned in the golden test.
pub fn decision_trace(ledger: &Ledger) -> String {
    let mut out = String::new();
    for entry in ledger.iter() {
        let r = &entry.receipt;
        out.push_str(&format!(
            "#{seq} {actor} did {kind}: {verdict}; payload {payload}; head {head}\n",
            seq = r.seq,
            actor = r.actor,
            kind = r.action_kind,
            verdict = r.verdict.code(),
            payload = digest_hex(&r.payload_digest),
            head = digest_hex(&entry.head),
        ));
    }
    out
}
