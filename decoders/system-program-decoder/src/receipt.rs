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
