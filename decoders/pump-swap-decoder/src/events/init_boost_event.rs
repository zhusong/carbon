use solana_pubkey::Pubkey;

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, PartialEq, borsh::BorshSerialize, borsh::BorshDeserialize)]
pub struct InitBoostEvent {
    pub timestamp: i64,
    pub mint: Pubkey,
    pub bonding_curve: Pubkey,
    pub pool: Pubkey,
    pub virtual_quote_reserves: i128,
    pub real_quote_reserves_after: u64,
}

impl InitBoostEvent {
    pub fn decode(data: &[u8]) -> Option<Self> {
        let payload = data.strip_prefix(&[174, 124, 74, 249, 4, 81, 246, 17][..])?;
        borsh::from_slice(payload).ok()
    }
}
