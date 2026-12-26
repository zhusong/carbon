//! Identity evidence for both legacy and idempotent creation.
pub struct Creation {
    pub account: u8,
    pub owner: u8,
    pub mint: u8,
}
impl Creation {
    pub fn decode(data: &[u8], indices: &[u8]) -> Option<Self> {
        if !is_create(data) {
            return None;
        }
        let &[_, account, owner, mint, ..] = indices else {
            return None;
        };
        Some(Self {
            account,
            owner,
            mint,
        })
    }
}

pub const CREATE: [u8; 1] = [0];
pub const IDEMPOTENT: [u8; 1] = [1];
pub fn is_create(data: &[u8]) -> bool {
    data.is_empty() || data == CREATE || data == IDEMPOTENT
}

/// The idempotent creation interface, including both program identities.
/// A trailing rent account may be present on older callers.
pub struct IdempotentCreation {
    pub account: u8,
    pub owner: u8,
    pub mint: u8,
    pub system: u8,
    pub token: u8,
}
impl IdempotentCreation {
    pub fn decode(data: &[u8], accounts: &[u8]) -> Option<Self> {
        if data != IDEMPOTENT {
            return None;
        }
        let &[_, account, owner, mint, system, token, ..] = accounts else {
            return None;
        };
        Some(Self {
            account,
            owner,
            mint,
            system,
            token,
        })
    }
}

/// Probe the creation target before validating the opcode and full layout.
/// Malformed instructions targeting a protected account must still be checked.
pub fn creation_target(indices: &[u8]) -> Option<u8> {
    indices.get(1).copied()
}
