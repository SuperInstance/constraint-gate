//! Negative controls — the pre-registered kill criterion as an executable
//! test: if a violating OR uncertain proposal is ever Admitted, the gate is
//! unsound and this suite fails (KILL).

mod common;

use common::{evidence_rule, full_rules, step_rules, ts};
use constraint_gate::{admit, Gate, GateVerdict, Proposal, Rule, RuleOutcome, Verdict};

/// A corpus of (proposal, rule set) pairs that must NOT admit: some violate a
/// rule (expect Refuse naming the first violated rule), some leave a rule
/// undecidable with nothing violated (expect Abstain naming the first
/// undecidable rule).
fn non_admissible_corpus() -> Vec<(Proposal, Vec<Rule>, GateVerdict)> {
    let step = step_rules();
    let full = full_rules();
    let ev = vec![evidence_rule()];
    let ev_and_step = {
        let mut v = step.clone();
        v.push(evidence_rule());
        v
    };
    vec![
        // --- violating: expect Refuse with the exact rule id ---
        (
            Proposal::new("r", "k", vec![("spend", 150)]),
            step.clone(),
            GateVerdict::Refuse {
                rule_id: "R-SPEND-CAP",
            },
        ),
        (
            Proposal::new("r", "k", vec![("spend", -1)]),
            step.clone(),
            GateVerdict::Refuse {
                rule_id: "R-SPEND-CAP",
            },
        ),
        (
            Proposal::new("r", "k", vec![("total", 201)]),
            full.clone(),
            GateVerdict::Refuse {
                rule_id: "R-BATCH-CAP",
            },
        ),
        (
            // violates R-BATCH-CAP while R-SPEND-CAP is undecidable:
            // the known violation dominates
            Proposal::new("r", "k", vec![("total", 999)]),
            full.clone(),
            GateVerdict::Refuse {
                rule_id: "R-BATCH-CAP",
            },
        ),
        // --- uncertain: expect Abstain, never Admit ---
        (
            Proposal::new("r", "k", vec![]),
            step.clone(),
            GateVerdict::Abstain {
                rule_id: "R-SPEND-CAP",
            },
        ),
        (
            Proposal::new("r", "k", vec![("unrelated", 5)]),
            step.clone(),
            GateVerdict::Abstain {
                rule_id: "R-SPEND-CAP",
            },
        ),
        (
            Proposal::new("r", "k", vec![("spend", 5)]),
            ev.clone(),
            GateVerdict::Abstain {
                rule_id: "R-NEEDS-EVIDENCE",
            },
        ),
        (
            // R-SPEND-CAP satisfied, R-NEEDS-EVIDENCE undecidable
            Proposal::new("r", "k", vec![("spend", 5)]),
            ev_and_step,
            GateVerdict::Abstain {
                rule_id: "R-NEEDS-EVIDENCE",
            },
        ),
    ]
}

#[test]
fn kill_no_violating_or_uncertain_proposal_is_ever_admitted() {
    let corpus = non_admissible_corpus();
    assert!(!corpus.is_empty(), "the corpus must not be empty");
    for (p, rules, expected) in &corpus {
        let verdict = admit(p, rules);
        // THE KILL: never Admit when any rule is violated or undecidable
        assert!(
            verdict != GateVerdict::Admit,
            "UNSOUND: {:?} admitted under rules {:?}",
            p.fields,
            rules.iter().map(|r| r.id()).collect::<Vec<_>>()
        );
        assert_eq!(
            verdict, *expected,
            "wrong verdict for proposal {:?}",
            p.fields
        );
        assert!(!verdict.admitted());
    }
    // the corpus covers all three verdict values
    let codes: Vec<&str> = corpus.iter().map(|(_, _, e)| e.code()).collect();
    assert!(codes.contains(&"REFUSE"));
    assert!(codes.contains(&"ABSTAIN"));
    // ... and an admissible proposal does admit (the gate is not trivially closed)
    let ok = Proposal::new("r", "k", vec![("spend", 50)]);
    assert_eq!(admit(&ok, &step_rules()), GateVerdict::Admit);
}

#[test]
fn kill_abstain_receipts_are_never_read_as_acceptance() {
    let mut gate = Gate::new("admission", step_rules());
    let uncertain = Proposal::new("r", "k", vec![]);
    let adm = gate.admit(&uncertain, ts(0)).unwrap();
    let stored = gate.ledger().get(0).unwrap();
    assert_eq!(stored.receipt.verdict, Verdict::Inconclusive);
    assert!(!stored.receipt.verdict.accepted());
    assert_ne!(stored.receipt.verdict, Verdict::Accept);
    // the gate's own verdict is also never Admit
    assert_eq!(
        adm.verdict,
        GateVerdict::Abstain {
            rule_id: "R-SPEND-CAP"
        }
    );
}

#[test]
fn kill_refuse_receipts_name_the_rule_in_the_certificate() {
    let mut gate = Gate::new("admission", step_rules());
    let violator = Proposal::new("r", "k", vec![("spend", 150)]);
    gate.admit(&violator, ts(0)).unwrap();
    let stored = gate.ledger().get(0).unwrap();
    match stored.receipt.verdict {
        Verdict::Refuse { cert, .. } => {
            let c = cert.expect("refusal carries a certificate");
            assert_eq!(c.rule, Some("R-SPEND-CAP"));
        }
        other => panic!("expected refusal, got {:?}", other),
    }
}

#[test]
fn undecidable_is_not_satisfied_at_the_rule_layer() {
    // the third value exists at the rule layer too: a missing field is
    // Undecidable, never Satisfied
    let rule = step_rules()[0];
    let p = Proposal::new("r", "k", vec![]);
    assert_eq!(rule.evaluate(&p), RuleOutcome::Undecidable);
    assert_ne!(rule.evaluate(&p), RuleOutcome::Satisfied);
}
