//! Identity evidence for both legacy and idempotent creation.
pub struct Creation {
    pub account: u8,
    pub owner: u8,
    pub mint: u8,
}
impl Creation {
    pub fn decode(data: &[u8], indices: &[u8]) -> Option<Self> {
        if !matches!(data, [] | [0] | [1]) {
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
