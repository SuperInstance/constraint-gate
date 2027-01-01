//! Relational fixtures. Kill K-RELATIONAL: PRE-REGISTRATION.md.
//! A fixture counts as decided only when the rule outcome and the gate
//! verdict both equal the frozen row.

use constraint_gate::{admit, Domain, GateVerdict, Proposal, RelOp, Rule, RuleOutcome};

struct Row {
    id: &'static str,
    fields: Vec<(&'static str, i64)>,
    rules: Vec<Rule>,
    outcome_rule: usize,
    outcome: RuleOutcome,
    verdict: GateVerdict,
}

fn le_rule() -> Rule {
    Rule::relational("R-SPEND-LE-LIMIT", "spend", RelOp::Le, "limit")
}

fn rows() -> Vec<Row> {
    vec![
        Row {
            id: "R01",
            fields: vec![("spend", 60), ("limit", 100)],
            rules: vec![le_rule()],
            outcome_rule: 0,
            outcome: RuleOutcome::Satisfied,
            verdict: GateVerdict::Admit,
        },
        Row {
            id: "R02",
            fields: vec![("spend", 100), ("limit", 100)],
            rules: vec![le_rule()],
            outcome_rule: 0,
            outcome: RuleOutcome::Satisfied,
            verdict: GateVerdict::Admit,
        },
        Row {
            id: "R03",
            fields: vec![("spend", 101), ("limit", 100)],
            rules: vec![le_rule()],
            outcome_rule: 0,
            outcome: RuleOutcome::Violated,
            verdict: GateVerdict::Refuse {
                rule_id: "R-SPEND-LE-LIMIT",
            },
        },
        Row {
            id: "R04",
            fields: vec![("spend", 60)],
            rules: vec![le_rule()],
            outcome_rule: 0,
            outcome: RuleOutcome::Undecidable,
            verdict: GateVerdict::Abstain {
                rule_id: "R-SPEND-LE-LIMIT",
            },
        },
        Row {
            id: "R05",
            fields: vec![("limit", 100)],
            rules: vec![le_rule()],
            outcome_rule: 0,
            outcome: RuleOutcome::Undecidable,
            verdict: GateVerdict::Abstain {
                rule_id: "R-SPEND-LE-LIMIT",
            },
        },
        Row {
            id: "R06",
            fields: vec![],
            rules: vec![le_rule()],
            outcome_rule: 0,
            outcome: RuleOutcome::Undecidable,
            verdict: GateVerdict::Abstain {
                rule_id: "R-SPEND-LE-LIMIT",
            },
        },
        Row {
            id: "R07",
            fields: vec![("mode", 1), ("want", 1)],
            rules: vec![Rule::relational("R-MODE-EQ", "mode", RelOp::Eq, "want")],
            outcome_rule: 0,
            outcome: RuleOutcome::Satisfied,
            verdict: GateVerdict::Admit,
        },
        Row {
            id: "R08",
            fields: vec![("mode", 2), ("want", 1)],
            rules: vec![Rule::relational("R-MODE-EQ", "mode", RelOp::Eq, "want")],
            outcome_rule: 0,
            outcome: RuleOutcome::Violated,
            verdict: GateVerdict::Refuse {
                rule_id: "R-MODE-EQ",
            },
        },
        Row {
            id: "R09",
            fields: vec![("a", 5), ("b", 5)],
            rules: vec![Rule::relational("R-NE", "a", RelOp::Ne, "b")],
            outcome_rule: 0,
            outcome: RuleOutcome::Violated,
            verdict: GateVerdict::Refuse { rule_id: "R-NE" },
        },
        Row {
            id: "R10",
            fields: vec![("a", 5), ("b", 4)],
            rules: vec![Rule::relational("R-NE", "a", RelOp::Ne, "b")],
            outcome_rule: 0,
            outcome: RuleOutcome::Satisfied,
            verdict: GateVerdict::Admit,
        },
        Row {
            id: "R11",
            fields: vec![("x", 3), ("y", 4)],
            rules: vec![Rule::relational("R-LT", "x", RelOp::Lt, "y")],
            outcome_rule: 0,
            outcome: RuleOutcome::Satisfied,
            verdict: GateVerdict::Admit,
        },
        Row {
            id: "R12",
            fields: vec![("x", 4), ("y", 4)],
            rules: vec![Rule::relational("R-LT", "x", RelOp::Lt, "y")],
            outcome_rule: 0,
            outcome: RuleOutcome::Violated,
            verdict: GateVerdict::Refuse { rule_id: "R-LT" },
        },
        Row {
            id: "R13",
            fields: vec![("x", 4), ("y", 4)],
            rules: vec![Rule::relational("R-GE", "x", RelOp::Ge, "y")],
            outcome_rule: 0,
            outcome: RuleOutcome::Satisfied,
            verdict: GateVerdict::Admit,
        },
        Row {
            id: "R14",
            fields: vec![("x", 3), ("y", 4)],
            rules: vec![Rule::relational("R-GT", "x", RelOp::Gt, "y")],
            outcome_rule: 0,
            outcome: RuleOutcome::Violated,
            verdict: GateVerdict::Refuse { rule_id: "R-GT" },
        },
        Row {
            id: "R15",
            fields: vec![("spend", 10), ("limit", 10)],
            rules: vec![
                Rule::domain("R-SPEND-CAP", "spend", Domain::Range { min: 0, max: 100 }),
                le_rule(),
            ],
            outcome_rule: 1,
            outcome: RuleOutcome::Satisfied,
            verdict: GateVerdict::Admit,
        },
        Row {
            id: "R16",
            fields: vec![("total", 999), ("cap", 200)],
            rules: vec![
                Rule::domain("R-SPEND-CAP", "spend", Domain::Range { min: 0, max: 100 }),
                Rule::relational("R-TOTAL-LE", "total", RelOp::Le, "cap"),
            ],
            outcome_rule: 1,
            outcome: RuleOutcome::Violated,
            verdict: GateVerdict::Refuse {
                rule_id: "R-TOTAL-LE",
            },
        },
    ]
}

#[test]
fn k_relational_fixtures_are_decided() {
    let rows = rows();
    let planted = rows.len();
    assert_eq!(planted, 16, "frozen relational corpus size");
    let mut decided = 0usize;
    for row in &rows {
        let proposal = Proposal::new("r", "k", row.fields.clone());
        let outcome = row.rules[row.outcome_rule].evaluate(&proposal);
        let verdict = admit(&proposal, &row.rules);
        assert_eq!(outcome, row.outcome, "{} rule outcome", row.id);
        assert_eq!(verdict, row.verdict, "{} gate verdict", row.id);
        if outcome == row.outcome && verdict == row.verdict {
            decided += 1;
        }
    }
    println!("relational decided/planted {decided}/{planted}");
    assert_eq!(decided, planted);
}

#[test]
fn domain_and_predicate_constructors_are_unchanged() {
    let domain = Rule::domain("R", "spend", Domain::Range { min: 0, max: 100 });
    let ok = Proposal::new("r", "k", vec![("spend", 50)]);
    assert_eq!(domain.evaluate(&ok), RuleOutcome::Satisfied);
    assert_eq!(admit(&ok, &[domain]), GateVerdict::Admit);

    fn needs_evidence(proposal: &Proposal) -> RuleOutcome {
        match proposal.field("evidence") {
            Some(_) => RuleOutcome::Satisfied,
            None => RuleOutcome::Undecidable,
        }
    }
    let pred = Rule::predicate("R-EV", needs_evidence);
    assert_eq!(
        pred.evaluate(&Proposal::new("r", "k", vec![])),
        RuleOutcome::Undecidable
    );
}
