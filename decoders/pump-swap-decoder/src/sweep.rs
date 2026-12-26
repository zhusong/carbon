//! Compiled Pump AMM fee sweeps. Preserve physical indices for balance reconciliation.
use solana_pubkey::Pubkey;
#[derive(Clone, Copy)]
pub struct Sweep<T = u8> {
    pub payer: T,
    pub config: T,
    pub pool: T,
    pub mint: T,
    pub token: T,
    pub source: T,
    pub recipient: T,
    pub destination: T,
    pub system: T,
    pub associated: T,
    pub authority: T,
    pub program: T,
    pub creator: bool,
}
impl<T: Copy> Sweep<T> {
    pub fn decode(data: &[u8], accounts: &[T]) -> Option<Self> {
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
        Self::decode_body(data.strip_prefix(&[228, 69, 165, 46, 81, 203, 154, 29])?)
    }
    pub fn decode_body(data: &[u8]) -> Option<Self> {
        borsh::from_slice(data.strip_prefix(&[130, 164, 36, 97, 228, 130, 135, 165])?).ok()
    }
}

/// Creator vault relay into the Pump curve's distribution vault.
pub const TRANSFER: [u8; 8] = [1, 33, 78, 185, 33, 67, 44, 92];

pub struct CreatorRelay {
    pub payer: u8,
    pub mint: u8,
    pub token: u8,
    pub system: u8,
    pub associated: u8,
    pub sharing_config: u8,
    pub authority: u8,
    pub source: u8,
    pub recipient: u8,
    pub destination: u8,
    pub event_authority: u8,
    pub program: u8,
}
impl CreatorRelay {
    pub fn decode(data: &[u8], accounts: &[u8]) -> Option<Self> {
        if data != TRANSFER {
            return None;
        }
        let &[payer, mint, token, system, associated, sharing_config, authority, source, recipient, destination, event_authority, program] =
            accounts
        else {
            return None;
        };
        Some(Self {
            payer,
            mint,
            token,
            system,
            associated,
            sharing_config,
            authority,
            source,
            recipient,
            destination,
            event_authority,
            program,
        })
    }
}
