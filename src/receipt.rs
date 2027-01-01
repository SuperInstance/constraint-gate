//! The receipt side of the gate: mapping a three-valued decision onto the
//! honest-core verdict vocabulary and the receipt-ledger receipt shape.
//!
//! The legacy [`verdict_for`] mapping is the published 0.1.0 contract.
//! Receipts still use it, so an Abstain receipt stays `Inconclusive` and
//! the chain bytes do not move. [`admission_for`] is the additive path:
//! an Abstain becomes a partial admission whose refused certificate names
//! the undecidable rule. That admission is never an acceptance.

use crate::gate::GateVerdict;
use honest_core::{Admission, Cert, Refusal, Value, Verdict};

/// The action-kind label every admission-decision receipt carries.
pub const DECISION_ACTION_KIND: &str = "admit-decision";

/// Certificate kind carried by gate certificates.
pub const GATE_CERT_KIND: &str = "constraint-gate";

/// Certificate unit of a hard-constraint refusal.
pub const HARD_CONSTRAINT_UNIT: &str = "hard-constraint";

/// Certificate unit of the portion an Abstain looked at.
pub const LOOKED_UNIT: &str = "looked";

/// Certificate unit of the undecidable rule an Abstain withheld.
pub const UNDECIDABLE_UNIT: &str = "undecidable";

/// Map a gate decision onto honest-core's closed `Verdict` vocabulary.
///
/// | GateVerdict | Verdict | why |
/// |---|---|---|
/// | Admit | Accept | every rule satisfied |
/// | Refuse { rule_id } | Refuse(Refusal::Infeasible) with a Cert whose kind is "constraint-gate", unit "hard-constraint", bound 1/1, and whose `rule` field names the violated rule | a violated hard constraint is declared infeasibility; the closed vocabulary has no ad-hoc strings, so the rule id rides the certificate's composition-rule slot |
/// | Abstain { rule_id } | Inconclusive | the procedure looked and could not decide; Inconclusive is never reported as acceptance, so the receipt can never be read downstream as an admission (refuse-closed). The undecidable rule id lives in the GateVerdict the caller holds, in [`admission_for`], and in the pinned goldens |
///
/// `CouldNotLook` is deliberately NOT used: the gate always looked at the
/// proposal; undecidability is about the information it carries, not about
/// absence of input.
///
/// This mapping is unchanged from 0.1.0. Receipts still carry it.
pub fn verdict_for(verdict: &GateVerdict) -> Verdict {
    match verdict {
        GateVerdict::Admit => Verdict::Accept,
        GateVerdict::Refuse { rule_id } => Verdict::refuse_with(
            Refusal::Infeasible,
            Cert {
                kind: GATE_CERT_KIND,
                unit: HARD_CONSTRAINT_UNIT,
                bound: Value::int(1),
                rule: Some(rule_id),
            },
        ),
        GateVerdict::Abstain { .. } => Verdict::Inconclusive,
    }
}

/// Map a gate decision onto honest-core's `Admission`.
///
/// `Admit` and `Refuse` become the published verdicts. An `Abstain`
/// becomes `PartiallyAdmitted`: the admitted portion records that the
/// gate looked, the refused portion names the undecidable rule, and the
/// refusal kind is `Evidence`. That admission is never an acceptance,
/// and it is not permission for the proposal to proceed.
///
/// Receipts still use [`verdict_for`]. The receipt row carries `Verdict`,
/// which has no partial-admission shape, so the Abstain certificate slot
/// lives on this `Admission` beside the receipt.
pub fn admission_for(verdict: &GateVerdict) -> Admission {
    match verdict {
        GateVerdict::Admit | GateVerdict::Refuse { .. } => Admission::Decided(verdict_for(verdict)),
        GateVerdict::Abstain { rule_id } => {
            let admitted = Cert {
                kind: GATE_CERT_KIND,
                unit: LOOKED_UNIT,
                bound: Value::int(1),
                rule: None,
            };
            let refused = Cert {
                kind: GATE_CERT_KIND,
                unit: UNDECIDABLE_UNIT,
                bound: Value::int(1),
                rule: Some(rule_id),
            };
            Admission::partial(admitted, refused, Refusal::Evidence)
                .expect("abstain portions are a clean partial admission")
        }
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

    #[test]
    fn abstain_admission_names_the_rule_and_is_never_accept() {
        let admission = admission_for(&GateVerdict::Abstain { rule_id: "R-Y" });
        assert!(!admission.accepted());
        assert_eq!(admission.as_verdict(), None);
        assert_eq!(admission.code(), "PARTIALLY-ADMITTED");
        let (admitted, refused, why) = admission.portions().expect("partial");
        assert_eq!(admitted.unit, LOOKED_UNIT);
        assert_eq!(refused.rule, Some("R-Y"));
        assert_eq!(why, Refusal::Evidence);
        assert!(admission.verify().is_ok());
    }
}
