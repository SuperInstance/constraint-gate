//! Ledger-image decode. Kill K-TAMPER: PRE-REGISTRATION.md.

mod common;

use common::{scenario, step_rules, ts};
use constraint_gate::{decode_ledger, digest_hex, Gate, Proposal};
use receipt_ledger::Outcome;

const GOLDEN_ROOT: &str = "7e080ea34b780a87a6e9ec97852817949442ddce0778f18bbcec9396eb59fad1";

/// Offset of record `index`'s stored head in a receipt-ledger image.
/// Layout: magic 4, version 1, count 8, root 32, then row_len ‖ row ‖ head.
fn head_offset(image: &[u8], index: usize) -> usize {
    let mut pos = 4 + 1 + 8 + 32;
    for i in 0..=index {
        let row_len = u64::from_le_bytes(image[pos..pos + 8].try_into().unwrap()) as usize;
        pos += 8 + row_len;
        if i == index {
            return pos;
        }
        pos += 32;
    }
    unreachable!("index is inside the image")
}

#[test]
fn clean_image_roundtrips_and_resume_continues_the_chain() {
    let s = scenario();
    let image = s.ledger.to_bytes();
    let decoded = decode_ledger(&image).expect("clean image decodes");
    assert_eq!(decoded.to_bytes(), image);
    assert_eq!(digest_hex(&decoded.root()), GOLDEN_ROOT);
    let anchor = decoded.anchor();
    assert_eq!(
        decoded.verify(Some(&anchor)),
        Ok(Outcome::Anchored { records: 4 })
    );

    let mut gate = Gate::resume("admission", step_rules(), &image).expect("resume");
    assert_eq!(gate.ledger().len(), 4);
    let next = Proposal::new("robot-1", "move-pallet", vec![("spend", 40)]);
    let adm = gate.admit(&next, ts(4)).unwrap();
    assert!(adm.verdict.admitted());
    assert_eq!(gate.ledger().len(), 5);
    let anchor = gate.ledger().anchor();
    assert_eq!(
        gate.ledger().verify(Some(&anchor)),
        Ok(Outcome::Anchored { records: 5 })
    );
}

#[test]
fn k_tampered_image_is_refused_at_the_exact_index() {
    let image = scenario().ledger.to_bytes();
    let planted = 4usize;
    let mut named = 0usize;
    for index in 0..planted {
        let mut tampered = image.clone();
        let off = head_offset(&tampered, index);
        tampered[off] ^= 1;
        let err = decode_ledger(&tampered).expect_err("tampered image must be refused");
        assert_eq!(
            err.record_index(),
            Some(index),
            "tamper at record {index} named {:?}",
            err.record_index()
        );
        named += 1;
    }
    println!("tamper named/planted {named}/{planted}");
    assert_eq!(named, planted);
}

#[test]
fn bad_magic_is_refused() {
    let mut image = scenario().ledger.to_bytes();
    image[0] ^= 0xff;
    assert!(decode_ledger(&image).is_err());
}
