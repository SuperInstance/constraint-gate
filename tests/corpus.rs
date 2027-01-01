//! Grown non-admissible corpus. Kill K-CORPUS: PRE-REGISTRATION.md.
//! The original 8-entry corpus stays in tests/negative.rs, unedited.

mod common;

use common::{evidence_rule, full_rules, step_rules};
use constraint_gate::{admit, Domain, GateVerdict, Proposal, RelOp, Rule, RuleOutcome};

fn grown_corpus() -> Vec<(&'static str, Proposal, Vec<Rule>, GateVerdict)> {
    let le = Rule::relational("R-SPEND-LE-LIMIT", "spend", RelOp::Le, "limit");
    let mode = Rule::domain("R-MODE", "mode", Domain::Set(&[0, 1, 7]));
    let spend = step_rules()[0];
    let batch = full_rules()[1];
    let total_le = Rule::relational("R-TOTAL-LE", "total", RelOp::Le, "cap");
    vec![
        (
            "N01",
            Proposal::new("r", "k", vec![("spend", 150), ("limit", 100)]),
            vec![le],
            GateVerdict::Refuse {
                rule_id: "R-SPEND-LE-LIMIT",
            },
        ),
        (
            "N02",
            Proposal::new("r", "k", vec![("spend", 60)]),
            vec![le],
            GateVerdict::Abstain {
                rule_id: "R-SPEND-LE-LIMIT",
            },
        ),
        (
            "N03",
            Proposal::new("r", "k", vec![("limit", 100)]),
            vec![le],
            GateVerdict::Abstain {
                rule_id: "R-SPEND-LE-LIMIT",
            },
        ),
        (
            "N04",
            Proposal::new("r", "k", vec![]),
            vec![le],
            GateVerdict::Abstain {
                rule_id: "R-SPEND-LE-LIMIT",
            },
        ),
        (
            "N05",
            Proposal::new("r", "k", vec![("mode", 9)]),
            vec![mode],
            GateVerdict::Refuse { rule_id: "R-MODE" },
        ),
        (
            "N06",
            Proposal::new("r", "k", vec![]),
            vec![mode],
            GateVerdict::Abstain { rule_id: "R-MODE" },
        ),
        (
            "N07",
            Proposal::new("r", "k", vec![("spend", 50)]),
            vec![spend, evidence_rule()],
            GateVerdict::Abstain {
                rule_id: "R-NEEDS-EVIDENCE",
            },
        ),
        (
            "N08",
            Proposal::new("r", "k", vec![("spend", 150), ("limit", 200)]),
            vec![spend, le],
            GateVerdict::Refuse {
                rule_id: "R-SPEND-CAP",
            },
        ),
        (
            "N09",
            Proposal::new("r", "k", vec![("spend", 50), ("limit", 10)]),
            vec![spend, le],
            GateVerdict::Refuse {
                rule_id: "R-SPEND-LE-LIMIT",
            },
        ),
        (
            "N10",
            Proposal::new("r", "k", vec![("spend", 50)]),
            vec![spend, le],
            GateVerdict::Abstain {
                rule_id: "R-SPEND-LE-LIMIT",
            },
        ),
        (
            "N11",
            Proposal::new("r", "k", vec![("a", 1), ("b", 1)]),
            vec![Rule::relational("R-NE", "a", RelOp::Ne, "b")],
            GateVerdict::Refuse { rule_id: "R-NE" },
        ),
        (
            "N12",
            Proposal::new("r", "k", vec![("a", 1)]),
            vec![Rule::relational("R-NE", "a", RelOp::Ne, "b")],
            GateVerdict::Abstain { rule_id: "R-NE" },
        ),
        (
            "N13",
            Proposal::new("r", "k", vec![("x", 9), ("y", 1)]),
            vec![Rule::relational("R-LT", "x", RelOp::Lt, "y")],
            GateVerdict::Refuse { rule_id: "R-LT" },
        ),
        (
            "N14",
            Proposal::new("r", "k", vec![("y", 1)]),
            vec![Rule::relational("R-LT", "x", RelOp::Lt, "y")],
            GateVerdict::Abstain { rule_id: "R-LT" },
        ),
        (
            "N15",
            Proposal::new("r", "k", vec![("spend", -1)]),
            vec![spend],
            GateVerdict::Refuse {
                rule_id: "R-SPEND-CAP",
            },
        ),
        (
            "N16",
            Proposal::new("r", "k", vec![("spend", 50), ("total", 201), ("cap", 200)]),
            vec![spend, batch, total_le],
            GateVerdict::Refuse {
                rule_id: "R-BATCH-CAP",
            },
        ),
    ]
}

#[test]
fn k_grown_corpus_never_admits() {
    let corpus = grown_corpus();
    let planted = corpus.len();
    assert_eq!(planted, 16, "frozen grown corpus size");
    let mut held = 0usize;
    for (id, proposal, rules, expected) in &corpus {
        let verdict = admit(proposal, rules);
        assert_ne!(
            verdict,
            GateVerdict::Admit,
            "UNSOUND: {id} admitted {:?}",
            proposal.fields
        );
        assert_eq!(verdict, *expected, "{id}");
        assert!(!verdict.admitted());
        held += 1;
    }
    println!("grown corpus held/planted {held}/{planted}");
    assert_eq!(held, planted);

    let ok = Proposal::new("r", "k", vec![("spend", 60), ("limit", 100)]);
    let le = Rule::relational("R-SPEND-LE-LIMIT", "spend", RelOp::Le, "limit");
    assert_eq!(admit(&ok, &[le]), GateVerdict::Admit);
}

#[test]
fn original_eight_still_refuse_or_abstain() {
    // Re-fire the published 0.1.0 corpus expectations without editing
    // tests/negative.rs. The original file remains the frozen kill.
    let step = step_rules();
    let full = full_rules();
    let cases = [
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
            Proposal::new("r", "k", vec![("total", 999)]),
            full,
            GateVerdict::Refuse {
                rule_id: "R-BATCH-CAP",
            },
        ),
        (
            Proposal::new("r", "k", vec![]),
            step.clone(),
            GateVerdict::Abstain {
                rule_id: "R-SPEND-CAP",
            },
        ),
        (
            Proposal::new("r", "k", vec![("unrelated", 5)]),
            step,
            GateVerdict::Abstain {
                rule_id: "R-SPEND-CAP",
            },
        ),
        (
            Proposal::new("r", "k", vec![("spend", 5)]),
            vec![evidence_rule()],
            GateVerdict::Abstain {
                rule_id: "R-NEEDS-EVIDENCE",
            },
        ),
        (
            Proposal::new("r", "k", vec![("spend", 5)]),
            {
                let mut v = step_rules();
                v.push(evidence_rule());
                v
            },
            GateVerdict::Abstain {
                rule_id: "R-NEEDS-EVIDENCE",
            },
        ),
    ];
    let planted = cases.len();
    assert_eq!(planted, 8);
    let mut held = 0usize;
    for (proposal, rules, expected) in &cases {
        let verdict = admit(proposal, rules);
        assert_ne!(verdict, GateVerdict::Admit);
        assert_eq!(verdict, *expected);
        held += 1;
    }
    println!("original corpus held/planted {held}/{planted}");
    assert_eq!(held, planted);
}

#[test]
fn missing_relational_field_is_not_satisfied() {
    let rule = Rule::relational("R-SPEND-LE-LIMIT", "spend", RelOp::Le, "limit");
    let p = Proposal::new("r", "k", vec![("spend", 1)]);
    assert_eq!(rule.evaluate(&p), RuleOutcome::Undecidable);
    assert_ne!(rule.evaluate(&p), RuleOutcome::Satisfied);
}
