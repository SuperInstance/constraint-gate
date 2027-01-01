//! Decode of an exported gate ledger image.
//!
//! The image is the receipt-ledger 0.2.0 export. Decode rides
//! [`Ledger::from_bytes`]: bad magic, truncation, trailing bytes, a
//! non-canonical row, and a broken chain are refused. A record fault
//! names the exact 0-based index.

use receipt_ledger::{DecodeError, Ledger};

/// Strict decode of a ledger image written by [`Ledger::to_bytes`].
///
/// This is [`Ledger::from_bytes`]. Genesis bytes stay out of band, as
/// they are in the receipt-ledger image.
pub fn decode_ledger(bytes: &[u8]) -> Result<Ledger, DecodeError> {
    Ledger::from_bytes(bytes)
}
