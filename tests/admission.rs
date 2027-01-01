//! Abstain certificate slot. Kill statements: PRE-REGISTRATION.md.
//! Existing 0.1.0 tests are not edited.

mod common;

use common::{evidence_rule, step_rules, ts};
use constraint_gate::{
    admit, Gate, GateVerdict, HonestAdmission, Proposal, Refusal, Rule, Verdict, LOOKED_UNIT,
    UNDECIDABLE_UNIT,
};
use honest_core::{Cert, PartialFault, Value};

fn spend_abstain() -> GateVerdict {
    let missing = Proposal::new("robot-1", "move-pallet", vec![]);
    admit(&missing, &step_rules())
}

fn clean_partial(rule_id: &'static str) -> HonestAdmission {
    GateVerdict::Abstain { rule_id }.to_admission()
}

#[test]
fn k_abstain_never_maps_to_accept() {
    let verdict = spend_abstain();
    assert_eq!(
        verdict,
        GateVerdict::Abstain {
            rule_id: "R-SPEND-CAP"
        }
    );
    assert!(!verdict.admitted());

    let legacy = verdict.to_verdict();
    assert_eq!(legacy, Verdict::Inconclusive);
    assert!(!legacy.accepted());
    assert_eq!(legacy.code(), "INCONCLUSIVE");

    let mut gate = Gate::new("admission", step_rules());
    let missing = Proposal::new("robot-1", "move-pallet", vec![]);
    let adm = gate.admit(&missing, ts(0)).unwrap();
    assert_eq!(adm.receipt.verdict, Verdict::Inconclusive);
    assert!(!adm.receipt.verdict.accepted());
    assert_ne!(adm.receipt.verdict, Verdict::Accept);

    let admission = verdict.to_admission();
    match admission {
        HonestAdmission::PartiallyAdmitted {
            admitted,
            refused,
            why,
        } => {
            assert_eq!(admitted.kind, "constraint-gate");
            assert_eq!(admitted.unit, LOOKED_UNIT);
            assert_eq!(admitted.bound, Value::int(1));
            assert_eq!(admitted.rule, None);
            assert_eq!(refused.kind, "constraint-gate");
            assert_eq!(refused.unit, UNDECIDABLE_UNIT);
            assert_eq!(refused.bound, Value::int(1));
            assert_eq!(refused.rule, Some("R-SPEND-CAP"));
            assert_eq!(why, Refusal::Evidence);
        }
        other => panic!("expected a partial admission, got {other:?}"),
    }
    assert!(!admission.accepted());
    assert_eq!(admission.as_verdict(), None);
    assert_eq!(admission.code(), "PARTIALLY-ADMITTED");
    assert!(!admission.verifies_as_accept());
    assert!(admission.verify_code("ACCEPT").is_err());

    // second frozen rule id
    let no_evidence = Proposal::new("robot-1", "decide", vec![("spend", 1)]);
    let evidence_verdict = admit(&no_evidence, &[evidence_rule()]);
    assert_eq!(
        evidence_verdict,
        GateVerdict::Abstain {
            rule_id: "R-NEEDS-EVIDENCE"
        }
    );
    let evidence_admission = evidence_verdict.to_admission();
    match evidence_admission {
        HonestAdmission::PartiallyAdmitted { refused, .. } => {
            assert_eq!(refused.rule, Some("R-NEEDS-EVIDENCE"));
        }
        other => panic!("expected a partial admission, got {other:?}"),
    }
    assert!(!evidence_admission.accepted());
    assert_eq!(evidence_admission.as_verdict(), None);
    assert!(!evidence_admission.verifies_as_accept());
    assert!(evidence_admission.verify_code("ACCEPT").is_err());
    assert!(!evidence_verdict.admitted());
    assert_eq!(evidence_verdict.to_verdict(), Verdict::Inconclusive);
}

#[test]
fn admit_and_refuse_admissions_keep_the_published_verdicts() {
    let ok = Proposal::new("r", "k", vec![("spend", 50)]);
    let admit_verdict = admit(&ok, &step_rules());
    let admission = admit_verdict.to_admission();
    assert!(admission.accepted());
    assert_eq!(admission.as_verdict(), Some(Verdict::Accept));
    assert_eq!(admit_verdict.to_verdict(), Verdict::Accept);

    let over = Proposal::new("r", "k", vec![("spend", 150)]);
    let refuse_verdict = admit(&over, &step_rules());
    let admission = refuse_verdict.to_admission();
    assert!(!admission.accepted());
    assert_eq!(admission.as_verdict(), Some(refuse_verdict.to_verdict()));
}

#[test]
fn k_forged_partial_is_refused() {
    let clean = clean_partial("R-SPEND-CAP");
    assert!(clean.verify().is_ok());
    assert!(clean.verify_code("PARTIALLY-ADMITTED").is_ok());

    let (admitted, refused, why) = clean.portions().expect("clean partial");

    // F1 claimed ACCEPT
    assert_eq!(
        clean.verify_code("ACCEPT"),
        Err(PartialFault::ClaimedAsAccept)
    );
    // F2 claimed INCONCLUSIVE
    assert_eq!(
        clean.verify_code("INCONCLUSIVE"),
        Err(PartialFault::CodeMismatch)
    );

    let zero_admitted = HonestAdmission::PartiallyAdmitted {
        admitted: Cert {
            bound: Value::int(0),
            ..admitted
        },
        refused,
        why,
    };
    assert!(zero_admitted.verify().is_err());

    let zero_refused = HonestAdmission::PartiallyAdmitted {
        admitted,
        refused: Cert {
            bound: Value::int(0),
            ..refused
        },
        why,
    };
    assert!(zero_refused.verify().is_err());

    let identical = HonestAdmission::PartiallyAdmitted {
        admitted,
        refused: admitted,
        why,
    };
    assert!(identical.verify().is_err());

    let empty_kind = HonestAdmission::PartiallyAdmitted {
        admitted,
        refused: Cert {
            kind: "",
            ..refused
        },
        why,
    };
    assert!(empty_kind.verify().is_err());

    let empty_unit = HonestAdmission::PartiallyAdmitted {
        admitted: Cert {
            unit: "",
            ..admitted
        },
        refused,
        why,
    };
    assert!(empty_unit.verify().is_err());

    // Admission::partial itself refuses the same forgeries.
    assert!(HonestAdmission::partial(
        Cert {
            bound: Value::int(0),
            ..admitted
        },
        refused,
        why
    )
    .is_none());
}

#[test]
fn a_rule_id_is_recoverable_from_the_abstain_admission() {
    let rule = Rule::domain(
        "R-SPEND-CAP",
        "spend",
        constraint_gate::Domain::Range { min: 0, max: 100 },
    );
    let verdict = admit(&Proposal::new("r", "k", vec![]), &[rule]);
    let refused = verdict.to_admission().portions().unwrap().1;
    assert_eq!(refused.rule, verdict.rule_id());
}
