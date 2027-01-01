//! The gate: three-valued admission over a rule set, and the receipted gate.

use crate::proposal::Proposal;
use crate::receipt::DECISION_ACTION_KIND;
use crate::rule::Rule;
use honest_core::Verdict;
use receipt_ledger::{Ledger, PushError, Receipt};

/// The gate's decision: three-valued, never binary.
///
/// | variant | trit | honest-core Verdict |
/// |---|---|---|
/// | Admit | +1 | Accept |
/// | Refuse { rule_id } | -1 | Refuse(Refusal::Infeasible) + Cert naming the rule |
/// | Abstain { rule_id } | 0 | Inconclusive (never Accept) |
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GateVerdict {
    /// Every rule is satisfied; the proposal may proceed.
    Admit,
    /// A rule is violated: the proposal structurally cannot proceed. The
    /// exact violated rule id is named (the first violated rule in rule-set
    /// order).
    Refuse {
        /// The violated rule's id.
        rule_id: &'static str,
    },
    /// A rule's truth is undecidable from the given information (the first
    /// undecidable rule in rule-set order, when nothing is violated). This is
    /// refuse-closed: the proposal is NOT admitted, and its receipt records
    /// Inconclusive — never an acceptance.
    Abstain {
        /// The undecidable rule's id.
        rule_id: &'static str,
    },
}

impl GateVerdict {
    /// Whether the proposal may proceed. Only `Admit` returns true.
    pub const fn admitted(&self) -> bool {
        matches!(self, Self::Admit)
    }

    /// The rule id this verdict names (the violated rule for `Refuse`, the
    /// undecidable rule for `Abstain`); `None` for `Admit`.
    pub const fn rule_id(&self) -> Option<&'static str> {
        match self {
            Self::Admit => None,
            Self::Refuse { rule_id } => Some(rule_id),
            Self::Abstain { rule_id } => Some(rule_id),
        }
    }

    /// The stable wire code: `ADMIT`, `REFUSE`, or `ABSTAIN`.
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Admit => "ADMIT",
            Self::Refuse { .. } => "REFUSE",
            Self::Abstain { .. } => "ABSTAIN",
        }
    }

    /// The trit in {-1, 0, +1}: admit +1, abstain 0, refuse -1. The ternary
    /// ontology of the constitutional stack, at the gate layer.
    pub const fn tristate(&self) -> i8 {
        match self {
            Self::Admit => 1,
            Self::Abstain { .. } => 0,
            Self::Refuse { .. } => -1,
        }
    }

    /// The honest-core verdict this gate decision maps to (see
    /// [`crate::receipt`] for the mapping contract).
    ///
    /// Unchanged from 0.1.0. Receipts still carry this mapping.
    pub fn to_verdict(&self) -> Verdict {
        crate::receipt::verdict_for(self)
    }

    /// The honest-core admission this gate decision maps to.
    ///
    /// `Admit` and `Refuse` become the published verdicts. An `Abstain`
    /// becomes a partial admission whose refused certificate names the
    /// undecidable rule. That admission is never an acceptance.
    pub fn to_admission(&self) -> honest_core::Admission {
        crate::receipt::admission_for(self)
    }
}

/// The pure three-valued admission decision over a rule set.
///
/// Deterministic: rules are evaluated in set order; the first violated rule
/// names a [`GateVerdict::Refuse`], else the first undecidable rule names a
/// [`GateVerdict::Abstain`], else every rule is satisfied and the verdict is
/// [`GateVerdict::Admit`]. A known violation dominates uncertainty: a
/// proposal that definitely violates one rule while leaving another undecidable
/// is Refused (it cannot proceed either way; the violation is the stronger,
/// more informative fact).
///
/// An empty rule set is satisfied vacuously and admits — declaring no rules
/// is the caller's declaration, and the gate records it as such. (The
/// receipted [`Gate`] still receipts the decision.)
pub fn admit(proposal: &Proposal, rules: &[Rule]) -> GateVerdict {
    let mut first_violation: Option<&'static str> = None;
    let mut first_undecidable: Option<&'static str> = None;
    for rule in rules {
        match rule.evaluate(proposal) {
            crate::rule::RuleOutcome::Satisfied => {}
            crate::rule::RuleOutcome::Violated => {
                if first_violation.is_none() {
                    first_violation = Some(rule.id());
                }
            }
            crate::rule::RuleOutcome::Undecidable => {
                if first_undecidable.is_none() {
                    first_undecidable = Some(rule.id());
                }
            }
        }
    }
    if let Some(id) = first_violation {
        GateVerdict::Refuse { rule_id: id }
    } else if let Some(id) = first_undecidable {
        GateVerdict::Abstain { rule_id: id }
    } else {
        GateVerdict::Admit
    }
}

/// One receipted admission decision: the verdict, the receipt it emitted into
/// the ledger (with its assigned position), and the chain head after it.
#[derive(Clone, Copy, Debug)]
pub struct Admission {
    /// The three-valued decision.
    pub verdict: GateVerdict,
    /// The receipt-ledger receipt emitted for this decision (position
    /// assigned by the ledger; `seq` matches the stored record).
    pub receipt: Receipt,
    /// The ledger chain head after this decision was appended.
    pub head: honest_core::Digest,
}

/// A gate: a rule set, an admission authority label, and a receipt ledger.
/// Every [`Gate::admit`] decision emits exactly one receipt, so the ruling
/// itself is auditable.
#[derive(Clone, Debug)]
pub struct Gate {
    actor: &'static str,
    rules: Vec<Rule>,
    ledger: Ledger,
}

impl Gate {
    /// A gate over `rules` recording into a fresh ledger under the authority
    /// label `actor` (must be non-empty: receipts reject empty labels).
    pub fn new(actor: &'static str, rules: Vec<Rule>) -> Self {
        Self {
            actor,
            rules,
            ledger: Ledger::new(),
        }
    }

    /// A gate over `rules` recording into the caller's existing ledger under
    /// the authority label `actor`.
    pub fn with_ledger(actor: &'static str, rules: Vec<Rule>, ledger: Ledger) -> Self {
        Self {
            actor,
            rules,
            ledger,
        }
    }

    /// The gate's rule set, in evaluation order.
    pub fn rules(&self) -> &[Rule] {
        &self.rules
    }

    /// The ledger this gate receipts into.
    pub fn ledger(&self) -> &Ledger {
        &self.ledger
    }

    /// Mutable access to the ledger (for verification and rendering).
    pub fn ledger_mut(&mut self) -> &mut Ledger {
        &mut self.ledger
    }

    /// Take the ledger out of the gate (the gate is consumed). Useful to
    /// continue the same chain with a second gate over a different rule set.
    pub fn into_ledger(self) -> Ledger {
        self.ledger
    }

    /// Resume a gate from an exported ledger image.
    ///
    /// The image is decoded with [`crate::decode_ledger`]. A tampered
    /// record is refused at its exact index. On success the gate continues
    /// the decoded chain.
    pub fn resume(
        actor: &'static str,
        rules: Vec<Rule>,
        bytes: &[u8],
    ) -> Result<Self, receipt_ledger::DecodeError> {
        let ledger = crate::decode_ledger(bytes)?;
        Ok(Self::with_ledger(actor, rules, ledger))
    }

    /// Decide `proposal` three-valuedly and emit its receipt into the ledger.
    ///
    /// `timestamp_logical` is a weight-journal HLC word (see
    /// [`Hlc`](crate::Hlc)); the caller supplies it so runs stay
    /// deterministic. The receipt's payload digest is the proposal's
    /// canonical encoding; its verdict is the honest-core mapping of the
    /// gate decision (Refuse carries a `Cert` naming the violated rule; an
    /// Abstain records `Inconclusive`, never an acceptance).
    ///
    /// Returns [`PushError`] only if the gate's authority label or the action
    /// kind is empty — the decision itself is never in doubt.
    pub fn admit(
        &mut self,
        proposal: &Proposal,
        timestamp_logical: u64,
    ) -> Result<Admission, PushError> {
        let verdict = admit(proposal, &self.rules);
        let receipt = Receipt::new(
            self.actor,
            DECISION_ACTION_KIND,
            proposal.digest(),
            verdict.to_verdict(),
            timestamp_logical,
            None,
        );
        let head = self.ledger.push(receipt)?;
        let seq = self.ledger.len() - 1;
        let stored = self
            .ledger
            .get(seq)
            .expect("the receipt was just pushed")
            .receipt;
        Ok(Admission {
            verdict,
            receipt: stored,
            head,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Domain, RuleOutcome};

    fn rule_outcome_violator(proposal: &Proposal) -> RuleOutcome {
        match proposal.field("x") {
            Some(v) if v > 10 => RuleOutcome::Violated,
            Some(_) => RuleOutcome::Satisfied,
            None => RuleOutcome::Undecidable,
        }
    }

    #[test]
    fn all_satisfied_admits_vacuous_empty_set_too() {
        let rules = vec![Rule::domain("R", "x", Domain::Range { min: 0, max: 10 })];
        let ok = Proposal::new("r", "k", vec![("x", 5)]);
        assert_eq!(admit(&ok, &rules), GateVerdict::Admit);
        assert_eq!(admit(&ok, &[]), GateVerdict::Admit);
    }

    #[test]
    fn violation_dominates_uncertainty_regardless_of_order() {
        let violator = Rule::predicate("R-VIOL", rule_outcome_violator);
        let undecided_first = vec![
            Rule::domain("R-A", "missing", Domain::Range { min: 0, max: 1 }),
            violator,
        ];
        let violator_first = vec![violator, undecided_first[0]];
        let p = Proposal::new("r", "k", vec![("x", 99)]);
        assert_eq!(
            admit(&p, &undecided_first),
            GateVerdict::Refuse { rule_id: "R-VIOL" }
        );
        assert_eq!(
            admit(&p, &violator_first),
            GateVerdict::Refuse { rule_id: "R-VIOL" }
        );
    }

    #[test]
    fn first_violation_and_first_undecidable_are_named_in_order() {
        let rules = vec![
            Rule::domain("R-1", "a", Domain::Range { min: 0, max: 1 }),
            Rule::domain("R-2", "b", Domain::Range { min: 0, max: 1 }),
        ];
        // both missing: first undecidable in order names the abstain
        let p = Proposal::new("r", "k", vec![]);
        assert_eq!(admit(&p, &rules), GateVerdict::Abstain { rule_id: "R-1" });
        // a satisfied first rule does not mask the second's undecidability
        let p2 = Proposal::new("r", "k", vec![("a", 0)]);
        assert_eq!(admit(&p2, &rules), GateVerdict::Abstain { rule_id: "R-2" });
    }

    #[test]
    fn verdict_trits_codes_and_admitted() {
        assert_eq!(GateVerdict::Admit.tristate(), 1);
        assert_eq!(GateVerdict::Abstain { rule_id: "R" }.tristate(), 0);
        assert_eq!(GateVerdict::Refuse { rule_id: "R" }.tristate(), -1);
        assert!(GateVerdict::Admit.admitted());
        assert!(!GateVerdict::Abstain { rule_id: "R" }.admitted());
        assert!(!GateVerdict::Refuse { rule_id: "R" }.admitted());
        assert_eq!(GateVerdict::Refuse { rule_id: "R" }.code(), "REFUSE");
        assert_eq!(GateVerdict::Abstain { rule_id: "R" }.code(), "ABSTAIN");
    }
}
