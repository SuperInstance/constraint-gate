//! Rules: hard constraints over a proposal's fields, evaluated
//! three-valuedly.

use crate::proposal::Proposal;

/// The three-valued outcome of evaluating one rule against one proposal.
///
/// This is the ternary ontology at the rule layer: a rule is either satisfied,
/// violated, or — the heart — undecidable from the given information. An
/// undecidable rule is never collapsed into "satisfied": the gate refuses
/// closed on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RuleOutcome {
    /// The rule holds for this proposal.
    Satisfied,
    /// The rule is definitely violated.
    Violated,
    /// The rule's truth cannot be decided from the information the proposal
    /// gives (for example the field it reads is not declared, or the rule
    /// needs evidence the proposal does not carry).
    Undecidable,
}

impl RuleOutcome {
    /// The stable wire code.
    pub const fn code(self) -> &'static str {
        match self {
            Self::Satisfied => "SATISFIED",
            Self::Violated => "VIOLATED",
            Self::Undecidable => "UNDECIDABLE",
        }
    }

    /// The trit in {-1, 0, +1}: satisfied +1, undecidable 0, violated -1.
    pub const fn tristate(self) -> i8 {
        match self {
            Self::Satisfied => 1,
            Self::Undecidable => 0,
            Self::Violated => -1,
        }
    }
}

/// A finite domain of admissible integer values — the CSP variable domain of
/// constraint-theory-core, restricted to the decidable membership fragment
/// (see docs/constraint-theory-core-mapping.md).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Domain {
    /// Every integer in `[min, max]`, inclusive.
    Range {
        /// Lower bound (inclusive).
        min: i64,
        /// Upper bound (inclusive).
        max: i64,
    },
    /// An explicit finite set of admissible values.
    Set(&'static [i64]),
}

impl Domain {
    /// Whether `v` is in the domain. Membership is the decidable fragment of
    /// constraint propagation: a value in the domain supports the assignment;
    /// a value outside it refutes it; there is no third case here — the third
    /// case (no value at all) lives in [`Rule::evaluate`].
    pub const fn contains(&self, v: i64) -> bool {
        match self {
            Self::Range { min, max } => v >= *min && v <= *max,
            Self::Set(values) => {
                let mut i = 0;
                let mut found = false;
                while i < values.len() && !found {
                    if values[i] == v {
                        found = true;
                    }
                    i += 1;
                }
                found
            }
        }
    }
}

/// A comparison between two declared integer fields.
///
/// Used by [`Rule::relational`]. The operator is part of the rule; it is
/// not a silent default.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RelOp {
    /// Left equals right.
    Eq,
    /// Left differs from right.
    Ne,
    /// Left is strictly less than right.
    Lt,
    /// Left is less than or equal to right.
    Le,
    /// Left is strictly greater than right.
    Gt,
    /// Left is greater than or equal to right.
    Ge,
}

impl RelOp {
    /// Whether `left op right` holds.
    pub const fn holds(self, left: i64, right: i64) -> bool {
        match self {
            Self::Eq => left == right,
            Self::Ne => left != right,
            Self::Lt => left < right,
            Self::Le => left <= right,
            Self::Gt => left > right,
            Self::Ge => left >= right,
        }
    }

    /// The stable wire code: `EQ`, `NE`, `LT`, `LE`, `GT`, or `GE`.
    pub const fn code(self) -> &'static str {
        match self {
            Self::Eq => "EQ",
            Self::Ne => "NE",
            Self::Lt => "LT",
            Self::Le => "LE",
            Self::Gt => "GT",
            Self::Ge => "GE",
        }
    }
}

/// How a rule decides.
#[derive(Clone, Copy, Debug)]
enum RuleKind {
    /// Finite-domain membership: the named field must be declared and its
    /// value must be in the domain. A missing field is [`RuleOutcome::
    /// Undecidable`], never a silent pass.
    Domain { field: &'static str, domain: Domain },
    /// An arbitrary checked predicate over the whole proposal, returning its
    /// own three-valued outcome.
    Predicate(fn(&Proposal) -> RuleOutcome),
    /// A cross-field comparison. Either field missing is
    /// [`RuleOutcome::Undecidable`].
    Relational {
        left: &'static str,
        op: RelOp,
        right: &'static str,
    },
}

/// A hard constraint over a proposal's fields.
///
/// Build one with [`Rule::domain`] (finite-domain membership),
/// [`Rule::predicate`] (an arbitrary checked predicate), or
/// [`Rule::relational`] (a cross-field comparison). Rules are `Copy`;
/// evaluation is deterministic and side-effect-free, so the same proposal and
/// rule set always produce the same verdict.
#[derive(Clone, Copy, Debug)]
pub struct Rule {
    id: &'static str,
    kind: RuleKind,
}

impl Rule {
    /// A finite-domain rule: the field `field` must be declared and its value
    /// must lie in `domain`. If the proposal does not declare the field, the
    /// rule is [`RuleOutcome::Undecidable`] — the gate refuses closed.
    pub const fn domain(id: &'static str, field: &'static str, domain: Domain) -> Self {
        Self {
            id,
            kind: RuleKind::Domain { field, domain },
        }
    }

    /// A predicate rule: `check` decides the proposal three-valuedly. Return
    /// [`RuleOutcome::Undecidable`] when the proposal's information is not
    /// enough to decide.
    pub const fn predicate(id: &'static str, check: fn(&Proposal) -> RuleOutcome) -> Self {
        Self {
            id,
            kind: RuleKind::Predicate(check),
        }
    }

    /// A cross-field rule: both `left` and `right` must be declared, and
    /// `left op right` must hold. If either field is missing, the rule is
    /// [`RuleOutcome::Undecidable`] — the gate refuses closed. Existing
    /// [`Rule::domain`] and [`Rule::predicate`] rules are unchanged.
    pub const fn relational(
        id: &'static str,
        left: &'static str,
        op: RelOp,
        right: &'static str,
    ) -> Self {
        Self {
            id,
            kind: RuleKind::Relational { left, op, right },
        }
    }

    /// The rule's stable id — the exact token a refusal names.
    pub const fn id(&self) -> &'static str {
        self.id
    }

    /// Evaluate the rule against the proposal. Deterministic, side-effect-free.
    pub fn evaluate(&self, proposal: &Proposal) -> RuleOutcome {
        match self.kind {
            RuleKind::Domain { field, domain } => match proposal.field(field) {
                Some(v) if domain.contains(v) => RuleOutcome::Satisfied,
                Some(_) => RuleOutcome::Violated,
                None => RuleOutcome::Undecidable,
            },
            RuleKind::Predicate(check) => check(proposal),
            RuleKind::Relational { left, op, right } => {
                match (proposal.field(left), proposal.field(right)) {
                    (Some(a), Some(b)) if op.holds(a, b) => RuleOutcome::Satisfied,
                    (Some(_), Some(_)) => RuleOutcome::Violated,
                    _ => RuleOutcome::Undecidable,
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(fields: Vec<(&'static str, i64)>) -> Proposal {
        Proposal::new("r", "k", fields)
    }

    #[test]
    fn domain_membership_three_cases() {
        let rule = Rule::domain("R", "spend", Domain::Range { min: 0, max: 100 });
        assert_eq!(
            rule.evaluate(&p(vec![("spend", 50)])),
            RuleOutcome::Satisfied
        );
        assert_eq!(
            rule.evaluate(&p(vec![("spend", 150)])),
            RuleOutcome::Violated
        );
        assert_eq!(
            rule.evaluate(&p(vec![("spend", -1)])),
            RuleOutcome::Violated
        );
        // missing field: undecidable, never satisfied
        assert_eq!(rule.evaluate(&p(vec![])), RuleOutcome::Undecidable);
    }

    #[test]
    fn set_domain_membership() {
        let rule = Rule::domain("R", "mode", Domain::Set(&[0, 1, 7]));
        assert_eq!(rule.evaluate(&p(vec![("mode", 7)])), RuleOutcome::Satisfied);
        assert_eq!(rule.evaluate(&p(vec![("mode", 2)])), RuleOutcome::Violated);
        assert_eq!(rule.evaluate(&p(vec![("mode", 0)])), RuleOutcome::Satisfied);
    }

    #[test]
    fn predicate_rule_returns_its_own_outcome() {
        fn needs_evidence(proposal: &Proposal) -> RuleOutcome {
            match proposal.field("evidence") {
                Some(_) => RuleOutcome::Satisfied,
                None => RuleOutcome::Undecidable,
            }
        }
        let rule = Rule::predicate("R-EV", needs_evidence);
        assert_eq!(
            rule.evaluate(&p(vec![("evidence", 1)])),
            RuleOutcome::Satisfied
        );
        assert_eq!(rule.evaluate(&p(vec![])), RuleOutcome::Undecidable);
    }

    #[test]
    fn outcome_trits_and_codes() {
        assert_eq!(RuleOutcome::Satisfied.tristate(), 1);
        assert_eq!(RuleOutcome::Undecidable.tristate(), 0);
        assert_eq!(RuleOutcome::Violated.tristate(), -1);
        assert_eq!(RuleOutcome::Undecidable.code(), "UNDECIDABLE");
    }

    #[test]
    fn relational_missing_field_is_undecidable() {
        let rule = Rule::relational("R-LE", "spend", RelOp::Le, "limit");
        assert_eq!(
            rule.evaluate(&p(vec![("spend", 60), ("limit", 100)])),
            RuleOutcome::Satisfied
        );
        assert_eq!(
            rule.evaluate(&p(vec![("spend", 150), ("limit", 100)])),
            RuleOutcome::Violated
        );
        assert_eq!(
            rule.evaluate(&p(vec![("spend", 60)])),
            RuleOutcome::Undecidable
        );
        assert_eq!(RelOp::Le.code(), "LE");
    }
}
