//! The proposal: the action being considered for admission.

use honest_core::Digest;

/// A proposed agent action: who proposed it, what kind of action it is, and
/// the finite-domain field assignments it declares.
///
/// A rule reads the fields it names; a field the proposal does not declare is
/// information the gate does not have (see [`crate::RuleOutcome::Undecidable`]).
/// Field names are expected to be unique per proposal; if a name repeats, the
/// first declaration in order wins for [`Proposal::field`], and the canonical
/// encoding keeps both rows adjacent and ordered (deterministic either way).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proposal {
    /// Who proposed the action (a stable label; may be empty — the gate does
    /// not judge proposers, only fields).
    pub actor: &'static str,
    /// What kind of action is proposed (a stable label).
    pub action_kind: &'static str,
    /// The declared field assignments, in caller order. Values are exact
    /// integers — the finite-domain substrate shared with
    /// constraint-theory-core's CSP domains (booleans are 0/1 in a
    /// `Domain::Set(&[0, 1])`).
    pub fields: Vec<(&'static str, i64)>,
}

impl Proposal {
    /// A proposal from `actor` to perform `action_kind` with the given field
    /// assignments.
    pub fn new(
        actor: &'static str,
        action_kind: &'static str,
        fields: Vec<(&'static str, i64)>,
    ) -> Self {
        Self {
            actor,
            action_kind,
            fields,
        }
    }

    /// The value declared for `name`, if the proposal declares it. The first
    /// declaration in order wins.
    pub fn field(&self, name: &str) -> Option<i64> {
        self.fields
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, v)| *v)
    }

    /// The canonical encoding of the proposal: version tag (`CGPT1`),
    /// length-prefixed UTF-8, little-endian i64 values, fields sorted by name
    /// (stable for duplicates), no floats — the family's certificate-row
    /// conventions. Two proposals with the same declarations encode to the
    /// same bytes regardless of field insertion order.
    pub fn encode_vec(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(crate::PROPOSAL_TAG);
        put_str(&mut out, self.actor);
        put_str(&mut out, self.action_kind);
        let mut sorted = self.fields.clone();
        sorted.sort_by_key(|(name, _)| *name);
        out.extend_from_slice(&(sorted.len() as u32).to_le_bytes());
        for (name, value) in &sorted {
            put_str(&mut out, name);
            out.extend_from_slice(&value.to_le_bytes());
        }
        out
    }

    /// SHA-256 of the canonical encoding — the payload digest a receipt
    /// carries for this proposal.
    pub fn digest(&self) -> Digest {
        crate::payload_sha256(&self.encode_vec())
    }
}

fn put_str(out: &mut Vec<u8>, s: &str) {
    out.extend_from_slice(&(s.len() as u32).to_le_bytes());
    out.extend_from_slice(s.as_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encoding_starts_with_the_tag_and_is_order_canonical() {
        let a = Proposal::new("r", "k", vec![("spend", 60), ("mode", 1)]);
        let b = Proposal::new("r", "k", vec![("mode", 1), ("spend", 60)]);
        assert_eq!(a.encode_vec(), b.encode_vec());
        assert_eq!(&a.encode_vec()[..5], crate::PROPOSAL_TAG);
    }

    #[test]
    fn field_lookup_is_first_declaration_in_order() {
        let p = Proposal::new("r", "k", vec![("x", 1), ("x", 2)]);
        assert_eq!(p.field("x"), Some(1));
        assert_eq!(p.field("missing"), None);
    }

    #[test]
    fn digest_is_sha256_of_the_canonical_bytes() {
        let p = Proposal::new("r", "k", vec![("x", 1)]);
        assert_eq!(p.digest(), crate::payload_sha256(&p.encode_vec()));
    }
}
