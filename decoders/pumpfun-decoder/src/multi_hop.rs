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

/// The common header only proves input. Do not treat this as evidence
/// of a particular route shape or claim ownership of the trailing bytes.
pub fn input_prefix(data: &[u8]) -> Option<u64> {
    let body = data.strip_prefix(&SELECTOR)?;
    Some(u64::from_le_bytes(body.get(..8)?.try_into().ok()?))
}

/// Exact tags in the split-buy CPI. Bound the vector by the receipt
/// before reading it. This variant has no extensions.
pub struct TaggedInput<'a> {
    pub input: u64,
    pub directions: &'a [u8],
}
impl<'a> TaggedInput<'a> {
    pub fn decode(data: &'a [u8]) -> Option<Self> {
        let input = input_prefix(data)?;
        let (size, directions) = data.get(16..)?.split_at_checked(4)?;
        if directions.is_empty()
            || size != u32::try_from(directions.len()).ok()?.to_le_bytes()
            || directions.iter().any(|d| *d > 2)
        {
            return None;
        }
        Some(Self { input, directions })
    }
}
