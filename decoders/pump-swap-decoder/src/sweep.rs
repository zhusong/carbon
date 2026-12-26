//! Compiled Pump AMM fee sweeps. Preserve physical indices for balance reconciliation.
use solana_pubkey::Pubkey;
#[derive(Clone, Copy)]
pub struct Sweep {
    pub payer: u8,
    pub config: u8,
    pub pool: u8,
    pub mint: u8,
    pub token: u8,
    pub source: u8,
    pub recipient: u8,
    pub destination: u8,
    pub system: u8,
    pub associated: u8,
    pub authority: u8,
    pub program: u8,
    pub creator: bool,
}
impl Sweep {
    pub fn decode(data: &[u8], accounts: &[u8]) -> Option<Self> {
        let creator = match data {
            [8, 48, 190, 7, 182, 68, 183, 229] => false,
            [32, 246, 191, 52, 8, 201, 73, 186] => true,
            _ => return None,
        };
        let &[payer, config, pool, mint, token, source, recipient, destination, system, associated, authority, program] =
            accounts
        else {
            return None;
        };
        Some(Self {
            payer,
            config,
            pool,
            mint,
            token,
            source,
            recipient,
            destination,
            system,
            associated,
            authority,
            program,
            creator,
        })
    }
}
#[derive(borsh::BorshDeserialize)]
pub struct Event {
    pub timestamp: i64,
    pub pool: Pubkey,
    pub base_mint: Pubkey,
    pub mint: Pubkey,
    pub recipient: Pubkey,
    pub payer: Pubkey,
    pub amount: u64,
    pub creator: bool,
}
impl Event {
    pub fn decode_cpi(data: &[u8]) -> Option<Self> {
        borsh::from_slice(data.strip_prefix(&[
            228, 69, 165, 46, 81, 203, 154, 29, 130, 164, 36, 97, 228, 130, 135, 165,
        ])?)
        .ok()
    }
}
