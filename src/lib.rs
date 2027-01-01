//! # constraint-gate
//!
//! The HARD-CONSTRAINT ADMISSION primitive: a proposed agent action that
//! violates a rule is STRUCTURALLY refused — not flagged-later. This is the
//! boundary/membrane + refusal organ of the constitutional stack: constraint
//! as IDENTITY. An action that CANNOT be admitted is constitutionally
//! different from one merely told not to.
//!
//! ## The thesis: ternary {-1, 0, +1} as ontology
//!
//! The gate's verdict is three-valued, never binary:
//!
//! | GateVerdict | trit | honest-core Verdict | meaning |
//! |---|---|---|---|
//! | Admit | +1 | Accept | every rule is satisfied; the proposal may proceed |
//! | Refuse { rule_id } | -1 | Refuse(Refusal::Infeasible) carrying a Cert whose rule field names the violated rule | a rule is violated; the proposal structurally cannot proceed |
//! | Abstain { rule_id } | 0 | Inconclusive | a rule's truth is undecidable from the given information; refuse-closed — NEVER silently admitted |
//!
//! The third value is the heart. Undecidability is not a gap to be papered
//! over with a coin flip: a proposal whose fields leave a rule undecidable is
//! refused closed, and its receipt records INCONCLUSIVE — a record that can
//! never be read downstream as an acceptance (Verdict::accepted is false for
//! it by construction).
//!
//! [`GateVerdict::to_admission`] is the additive certificate slot: an
//! Abstain becomes honest-core `Admission::PartiallyAdmitted`, whose
//! refused certificate names the undecidable rule. That admission is
//! never an acceptance. The receipt mapping stays the table above.
//!
//! ## Composition (not duplication)
//!
//! - honest-core 0.1.4 (by version): the closed Verdict/Refusal vocabulary,
//!   the typed Cert/Value bounds the refusals carry, and the additive
//!   Admission type that gives Abstain a certificate slot.
//! - receipt-ledger 0.2.0 (by version): every admission decision emits a
//!   Receipt into a hash-chained Ledger, so the ruling is itself auditable
//!   (payload digest of the proposal, verdict, logical time). Exported
//!   images decode with [`decode_ledger`].
//! - constraint-theory-core: NOT a dependency — every published version
//!   declares MSRV 1.75, above this crate's 1.70. Its finite-domain CSP ideas
//!   (variable domains, arc-consistency membership checks) are mapped onto
//!   Domain and Rule in docs/constraint-theory-core-mapping.md, following the
//!   receipt-ledger map-without-depending precedent.
//! - Zero third-party dependencies beyond our own crates.
//!
//! ## Example
//!
//! ```
//! use constraint_gate::{admit, Domain, GateVerdict, Proposal, Rule};
//!
//! let rules = vec![Rule::domain(
//!     "R-SPEND-CAP",
//!     "spend",
//!     Domain::Range { min: 0, max: 100 },
//! )];
//! let ok = Proposal::new("robot-1", "move-pallet", vec![("spend", 60)]);
//! assert_eq!(admit(&ok, &rules), GateVerdict::Admit);
//!
//! let over = Proposal::new("robot-1", "move-pallet", vec![("spend", 150)]);
//! assert_eq!(
//!     admit(&over, &rules),
//!     GateVerdict::Refuse { rule_id: "R-SPEND-CAP" }
//! );
//!
//! // The field a rule needs is missing: undecidable -> refuse-closed.
//! let silent = Proposal::new("robot-1", "move-pallet", vec![]);
//! assert_eq!(
//!     admit(&silent, &rules),
//!     GateVerdict::Abstain { rule_id: "R-SPEND-CAP" }
//! );
//! ```
#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod decode;
pub mod gate;
pub mod proposal;
pub mod receipt;
pub mod rule;

pub use decode::decode_ledger;
pub use gate::{admit, Admission, Gate, GateVerdict};
pub use proposal::Proposal;
pub use receipt::{
    admission_for, DECISION_ACTION_KIND, GATE_CERT_KIND, HARD_CONSTRAINT_UNIT, LOOKED_UNIT,
    UNDECIDABLE_UNIT,
};
pub use rule::{Domain, RelOp, Rule, RuleOutcome};

pub use honest_core::{
    Admission as HonestAdmission, Cert, Digest, PartialFault, Refusal, Value, Verdict,
};
pub use receipt_ledger::{digest_hex, payload_sha256, DecodeError, Hlc, Ledger, Receipt};

/// The canonical encoding tag every Proposal row starts with
/// (Proposal::encode_vec).
pub const PROPOSAL_TAG: &[u8] = b"CGPT1";

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
pub struct ReadmeDoctests;
