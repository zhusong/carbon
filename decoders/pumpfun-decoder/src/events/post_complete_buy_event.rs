use solana_pubkey::Pubkey;

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, PartialEq, borsh::BorshSerialize, borsh::BorshDeserialize)]
pub struct PostCompleteBuyEvent {
    pub user: Pubkey,
    pub mint: Pubkey,
    pub bonding_curve: Pubkey,
    pub quote_mint: Pubkey,
    pub timestamp: i64,
    pub base_out: u64,
    pub quote_in: u64,
    pub fee_basis_points: u64,
    pub fee: u64,
    pub creator_fee_basis_points: u64,
    pub creator_fee: u64,
    pub buyback_fee: u64,
    pub pool_base_reserves_before: u64,
    pub pool_quote_reserves_before: u64,
    pub pool_base_reserves_after: u64,
    pub pool_quote_reserves_after: u64,
    pub block0_fee: u64,
}

impl PostCompleteBuyEvent {
    pub fn decode(data: &[u8]) -> Option<Self> {
        let payload = data.strip_prefix(&[111, 176, 109, 139, 49, 108, 213, 251][..])?;
        match payload.len() {
            // The old layout ends before the eight-byte block0_fee.
            224 => {
                use std::io::Read;
                let mut reader = payload.chain(&[0u8; 8][..]);
                borsh::BorshDeserialize::deserialize_reader(&mut reader).ok()
            }
            232 => borsh::from_slice(payload).ok(),
            _ => None,
        }
    }
}
