//! Meteora DBC event emitted by the swap instruction alongside its older versions.
use solana_pubkey::Pubkey;

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, borsh::BorshSerialize, borsh::BorshDeserialize, PartialEq)]
pub struct EvtSwap3Event {
    pub pool: Pubkey,
    pub config: Pubkey,
    pub trade_direction: u8,
    pub swap_mode: u8,
    pub has_referral: bool,
    pub fee_on_base_token: bool,
    pub included_transfer_fee_amount_in: u64,
    pub excluded_transfer_fee_amount_in: u64,
    pub included_transfer_fee_amount_out: u64,
    pub excluded_transfer_fee_amount_out: u64,
    pub trading_fee: u64,
    pub protocol_fee: u64,
    pub referral_fee: u64,
    pub next_sqrt_price: u128,
    pub quote_reserve: u64,
    pub current_timestamp: u64,
}

impl EvtSwap3Event {
    pub fn decode(data: &[u8]) -> Option<Self> {
        let payload = data.strip_prefix(&[187, 119, 248, 13, 175, 255, 64, 63][..])?;
        borsh::from_slice(payload).ok()
    }
}
