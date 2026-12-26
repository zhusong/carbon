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
