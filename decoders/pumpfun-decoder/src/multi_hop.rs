//! Ordered CPI account roles. Do not infer the number of hops from events.
pub const SELECTOR: [u8; 8] = [225, 154, 117, 22, 215, 86, 246, 103];
pub struct Call<'a> {
    pub user: u8,
    pub legs: &'a [[u8; 5]],
}
impl<'a> Call<'a> {
    pub fn parse(accounts: &'a [u8]) -> Option<Self> {
        let (&user, remaining) = (accounts.get(3)?, accounts.get(13..)?);
        let (legs, tail) = remaining.as_chunks::<5>();
        if legs.is_empty() || !tail.is_empty() {
            return None;
        }
        Some(Self { user, legs })
    }
}

pub fn matches_legs(
    accounts: &[u8],
    keys: &[solana_pubkey::Pubkey],
    user: solana_pubkey::Pubkey,
    expected: impl ExactSizeIterator<Item = [solana_pubkey::Pubkey; 5]>,
) -> bool {
    let Some(row) = Call::parse(accounts) else {
        return false;
    };
    keys.get(row.user as usize) == Some(&user)
        && row.legs.len() == expected.len()
        && row.legs.iter().zip(expected).all(|(row, want)| {
            row.iter()
                .zip(want)
                .all(|(&i, p)| keys.get(i as usize) == Some(&p))
        })
}
