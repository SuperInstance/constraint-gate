//! The receipt side of the gate: mapping a three-valued decision onto the
//! honest-core verdict vocabulary and the receipt-ledger receipt shape.

use crate::gate::GateVerdict;
use honest_core::{Cert, Refusal, Value, Verdict};

/// The action-kind label every admission-decision receipt carries.
pub const DECISION_ACTION_KIND: &str = "admit-decision";

/// Map a gate decision onto honest-core's closed `Verdict` vocabulary.
///
/// | GateVerdict | Verdict | why |
/// |---|---|---|
/// | Admit | Accept | every rule satisfied |
/// | Refuse { rule_id } | Refuse(Refusal::Infeasible) with a Cert whose kind is "constraint-gate", unit "hard-constraint", bound 1/1, and whose `rule` field names the violated rule | a violated hard constraint is declared infeasibility; the closed vocabulary has no ad-hoc strings, so the rule id rides the certificate's composition-rule slot |
/// | Abstain { rule_id } | Inconclusive | the procedure looked and could not decide; Inconclusive is never reported as acceptance, so the receipt can never be read downstream as an admission (refuse-closed). The undecidable rule id lives in the GateVerdict the caller holds and in the pinned goldens |
///
/// `CouldNotLook` is deliberately NOT used: the gate always looked at the
/// proposal; undecidability is about the information it carries, not about
/// absence of input.
pub fn verdict_for(verdict: &GateVerdict) -> Verdict {
    match verdict {
        GateVerdict::Admit => Verdict::Accept,
        GateVerdict::Refuse { rule_id } => Verdict::refuse_with(
            Refusal::Infeasible,
            Cert {
                kind: "constraint-gate",
                unit: "hard-constraint",
                bound: Value::int(1),
                rule: Some(rule_id),
            },
        ),
        GateVerdict::Abstain { .. } => Verdict::Inconclusive,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mapping_is_three_valued_and_never_merges() {
        let admit = verdict_for(&GateVerdict::Admit);
        assert!(admit.accepted());
        assert_eq!(admit.code(), "ACCEPT");

        let refuse = verdict_for(&GateVerdict::Refuse { rule_id: "R-X" });
        assert!(!refuse.accepted());
        assert_eq!(refuse.refusal(), Some(Refusal::Infeasible));
        match refuse {
            Verdict::Refuse { cert, .. } => {
                let c = cert.expect("refusal carries the rule certificate");
                assert_eq!(c.rule, Some("R-X"));
                assert_eq!(c.kind, "constraint-gate");
            }
            _ => unreachable!(),
        }

        let abstain = verdict_for(&GateVerdict::Abstain { rule_id: "R-Y" });
        assert!(!abstain.accepted());
        assert_eq!(abstain.code(), "INCONCLUSIVE");
        assert_eq!(abstain.refusal(), None);
    }
}
