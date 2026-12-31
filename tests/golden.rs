//! Golden-pinned verdicts and receipts, and two-run determinism.

mod common;

use common::{decision_trace, scenario};
use constraint_gate::GateVerdict;
use receipt_ledger::digest_hex;

const GOLDEN_ROOT: &str = "7e080ea34b780a87a6e9ec97852817949442ddce0778f18bbcec9396eb59fad1";

const GOLDEN_TRACE: &str = r#"#0 admission did admit-decision: ACCEPT; payload 2941fc5c5ce04f17fab7a9ecfe4a85476c0400b8b5271b7110d76cfd3c3f6123; head c064197aa0683fde648877423f6e697067a77d4478dcfdc19b5e3cbf920b7718
#1 admission did admit-decision: ACCEPT; payload 9c0b0e6dd4cc6c9c1a34ddc4c6dc7e4df19c99e36b52674d0ebc50f6d51b5ebe; head c539e9d863515eea5f6ad5fb76b750aec0094c3900f9a27f07f96a1cbbc5ae8f
#2 admission did admit-decision: ACCEPT; payload 15dc5104f231b3d023be722cdbaa1a945210f885c4521db6f77e7e9f4444c149; head be9d081df75ddc87c5673ecad2e19f9df8ab70abcafa04e474e372137466381f
#3 admission did admit-decision: REFUSE-INFEASIBLE; payload ea089ff1f9c02d86f06be9e78dff7c05e366687798a924d9cb543135d79aa863; head 7e080ea34b780a87a6e9ec97852817949442ddce0778f18bbcec9396eb59fad1
"#;

const GOLDEN_GATE_VERDICT_CODES: &[&str] = &["ADMIT", "ADMIT", "ADMIT", "REFUSE"];

#[test]
fn golden_scenario_root_and_receipt_trace() {
    let s = scenario();
    assert_eq!(digest_hex(&s.ledger.root()), GOLDEN_ROOT);
    assert_eq!(decision_trace(&s.ledger), GOLDEN_TRACE);
}

#[test]
fn golden_gate_verdict_codes() {
    let s = scenario();
    let codes: Vec<&str> = s.verdicts.iter().map(|v| v.code()).collect();
    assert_eq!(codes, GOLDEN_GATE_VERDICT_CODES);
    let rule_ids: Vec<Option<&str>> = s.verdicts.iter().map(|v| v.rule_id()).collect();
    assert_eq!(rule_ids, vec![None, None, None, Some("R-BATCH-CAP")]);
}

#[test]
fn two_run_determinism_same_verdicts_same_root_same_bytes() {
    let a = scenario();
    let b = scenario();
    assert_eq!(a.verdicts, b.verdicts);
    assert_eq!(
        a.verdicts,
        vec![
            GateVerdict::Admit,
            GateVerdict::Admit,
            GateVerdict::Admit,
            GateVerdict::Refuse {
                rule_id: "R-BATCH-CAP"
            },
        ]
    );
    assert_eq!(a.ledger.root(), b.ledger.root());
    assert_eq!(a.ledger.to_bytes(), b.ledger.to_bytes());
    assert_eq!(decision_trace(&a.ledger), decision_trace(&b.ledger));
    // and the golden pins one of the two runs
    assert_eq!(digest_hex(&a.ledger.root()), GOLDEN_ROOT);
}
