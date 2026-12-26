//! Exact settlement evidence. Extra bytes are not a valid proof.
use crate::instructions::{create_account::CreateAccount, transfer_sol::TransferSol};
pub fn create(data: &[u8]) -> Option<CreateAccount> {
    if data.len() != 52 {
        return None;
    }
    CreateAccount::decode(data)
}
pub fn payment(data: &[u8]) -> Option<u64> {
    if data.len() != 12 {
        return None;
    }
    Some(TransferSol::decode(data)?.amount)
}
pub fn is_seeded_create(data: &[u8]) -> bool {
    data.starts_with(&[3, 0, 0, 0])
}

/// Only the opening amount is used when summing earlier account funding.
/// This is not a complete create-account or transfer proof.
pub fn funding_prefix(data: &[u8]) -> Option<u64> {
    let amount = data
        .strip_prefix(&[0, 0, 0, 0])
        .or_else(|| data.strip_prefix(&[2, 0, 0, 0]))?;
    Some(u64::from_le_bytes(amount.get(..8)?.try_into().ok()?))
}

pub fn allocate(data: &[u8]) -> Option<u64> {
    if data.len() != 12 {
        return None;
    }
    Some(crate::instructions::allocate::Allocate::decode(data)?.space)
}
pub fn assign(data: &[u8]) -> Option<solana_pubkey::Pubkey> {
    if data.len() != 36 {
        return None;
    }
    Some(crate::instructions::assign::Assign::decode(data)?.program_address)
}

pub struct Payment {
    pub source: u8,
    pub destination: u8,
    pub amount: u64,
}
impl Payment {
    pub fn decode(data: &[u8], accounts: &[u8]) -> Option<Self> {
        let &[source, destination] = accounts else {
            return None;
        };
        Some(Self {
            source,
            destination,
            amount: payment(data)?,
        })
    }
}
