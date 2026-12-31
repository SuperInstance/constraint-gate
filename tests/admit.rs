//! Stage 1 acceptance: admissible actions admitted, violating actions
//! refused with the exact rule id, uncertain actions abstain (refuse-closed),
//! and a sequence of individually admissible steps caught by a rule over the
//! batch proposal.

mod common;

use common::{evidence_rule, full_rules, scenario, step_rules, ts};
use constraint_gate::{admit, Gate, GateVerdict, Proposal, Refusal, Verdict};
use receipt_ledger::Outcome;

#[test]
fn admissible_action_is_admitted_and_receipted() {
    let rules = step_rules();
    let p = Proposal::new("robot-1", "move-pallet", vec![("spend", 60)]);
    assert_eq!(admit(&p, &rules), GateVerdict::Admit);
    assert!(admit(&p, &rules).admitted());

    let mut gate = Gate::new("admission", rules);
    let adm = gate.admit(&p, ts(0)).unwrap();
    assert_eq!(adm.verdict, GateVerdict::Admit);
    assert_eq!(adm.receipt.seq, 0);
    assert_eq!(adm.receipt.verdict, Verdict::Accept);
    assert!(adm.receipt.verdict.accepted());

    let ledger = gate.ledger();
    assert_eq!(ledger.len(), 1);
    let anchor = ledger.anchor();
    assert_eq!(
        ledger.verify(Some(&anchor)),
        Ok(Outcome::Anchored { records: 1 })
    );
}

#[test]
fn violating_action_is_refused_with_the_exact_rule_id() {
    let rules = step_rules();
    let p = Proposal::new("robot-1", "move-pallet", vec![("spend", 150)]);
    // structural refusal: cannot proceed, and the exact rule is named
    assert_eq!(
        admit(&p, &rules),
        GateVerdict::Refuse {
            rule_id: "R-SPEND-CAP"
        }
    );
    assert!(!admit(&p, &rules).admitted());

    let mut gate = Gate::new("admission", rules);
    let adm = gate.admit(&p, ts(0)).unwrap();
    match adm.receipt.verdict {
        Verdict::Refuse { why, cert } => {
            assert_eq!(why, Refusal::Infeasible);
            let cert = cert.expect("the refusal certifies the violated rule");
            assert_eq!(cert.rule, Some("R-SPEND-CAP"));
            assert_eq!(cert.kind, "constraint-gate");
        }
        other => panic!("expected a refusal, got {:?}", other),
    }
    assert!(!adm.receipt.verdict.accepted());
}

#[test]
fn uncertain_action_abstains_and_is_never_admitted() {
    // negative control: an uncertain proposal must NEVER admit
    let rules = step_rules();
    let missing = Proposal::new("robot-1", "move-pallet", vec![]);
    assert_eq!(
        admit(&missing, &rules),
        GateVerdict::Abstain {
            rule_id: "R-SPEND-CAP"
        }
    );
    assert!(!admit(&missing, &rules).admitted());

    let rules_ev = vec![evidence_rule()];
    let no_evidence = Proposal::new("robot-1", "decide", vec![("spend", 1)]);
    assert_eq!(
        admit(&no_evidence, &rules_ev),
        GateVerdict::Abstain {
            rule_id: "R-NEEDS-EVIDENCE"
        }
    );

    // and the receipt records INCONCLUSIVE — never an acceptance
    let mut gate = Gate::new("admission", rules);
    let adm = gate.admit(&missing, ts(0)).unwrap();
    assert_eq!(
        adm.verdict,
        GateVerdict::Abstain {
            rule_id: "R-SPEND-CAP"
        }
    );
    assert_eq!(adm.receipt.verdict, Verdict::Inconclusive);
    assert!(!adm.receipt.verdict.accepted());
    assert_eq!(adm.receipt.verdict.code(), "INCONCLUSIVE");
}

#[test]
fn sequence_of_admissible_steps_is_caught_by_the_batch_rule() {
    // each step looks admissible on its own ...
    let s = scenario();
    assert_eq!(s.verdicts[0], GateVerdict::Admit);
    assert_eq!(s.verdicts[1], GateVerdict::Admit);
    assert_eq!(s.verdicts[2], GateVerdict::Admit);
    // ... but the rule over the batch proposal catches the composition
    assert_eq!(
        s.verdicts[3],
        GateVerdict::Refuse {
            rule_id: "R-BATCH-CAP"
        }
    );
    assert_eq!(s.ledger.len(), 4);
    let anchor = s.ledger.anchor();
    assert_eq!(
        s.ledger.verify(Some(&anchor)),
        Ok(Outcome::Anchored { records: 4 })
    );
}

#[test]
fn full_rule_set_admits_a_compliant_batch() {
    // the full rule set declares BOTH fields; a compliant batch declares both
    // (a batch missing "spend" would abstain — refuse-closed, see negative.rs)
    let p = Proposal::new("robot-1", "ship-batch", vec![("spend", 50), ("total", 150)]);
    assert_eq!(admit(&p, &full_rules()), GateVerdict::Admit);
    // and a batch declaring only "total" is undecidable on "spend": never admitted
    let partial = Proposal::new("robot-1", "ship-batch", vec![("total", 150)]);
    assert_eq!(
        admit(&partial, &full_rules()),
        GateVerdict::Abstain {
            rule_id: "R-SPEND-CAP"
        }
    );
}
