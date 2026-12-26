//! Exact compiled SPL Token and Token-2022 base instructions.
//! These views keep physical indices. Callers validate program identity,
//! custody and the number of remaining accounts allowed by each protocol.
use crate::instructions::{Burn, InitializeAccount3, Transfer, TransferChecked};
pub const CLOSE: [u8; 1] = [9];
pub const SYNC_NATIVE: [u8; 1] = [17];
pub fn is_transfer(data: &[u8]) -> bool {
    matches!(data.first(), Some(3 | 12))
}
pub fn is_checked(data: &[u8]) -> bool {
    data.first() == Some(&12)
}
pub fn checked_amount(data: &[u8]) -> Option<TransferChecked> {
    if data.len() != 10 {
        return None;
    }
    TransferChecked::decode(data)
}
pub fn ordinary_amount(data: &[u8]) -> Option<u64> {
    if data.len() != 9 {
        return None;
    }
    Some(Transfer::decode(data)?.amount)
}
pub fn burn_amount(data: &[u8]) -> Option<u64> {
    if data.len() != 9 {
        return None;
    }
    Some(Burn::decode(data)?.amount)
}
pub fn initialize3(data: &[u8]) -> Option<InitializeAccount3> {
    if data.len() != 33 {
        return None;
    }
    InitializeAccount3::decode(data)
}
#[derive(Debug, Clone, Copy)]
pub struct Payment {
    pub source: u8,
    pub destination: u8,
    pub authority: u8,
    pub amount: u64,
    pub checked: Option<(u8, u8)>,
    pub remaining: usize,
}
impl Payment {
    pub fn decode(data: &[u8], accounts: &[u8]) -> Option<Self> {
        match accounts {
            &[source, mint, destination, authority, ref rest @ ..] if is_checked(data) => {
                let t = checked_amount(data)?;
                Some(Self {
                    source,
                    destination,
                    authority,
                    amount: t.amount,
                    checked: Some((mint, t.decimals)),
                    remaining: rest.len(),
                })
            }
            &[source, destination, authority, ref rest @ ..] => Some(Self {
                source,
                destination,
                authority,
                amount: ordinary_amount(data)?,
                checked: None,
                remaining: rest.len(),
            }),
            _ => None,
        }
    }
    pub fn single(data: &[u8], accounts: &[u8]) -> Option<Self> {
        Self::decode(data, accounts).filter(|t| t.remaining == 0)
    }
    pub fn checked_single(data: &[u8], accounts: &[u8]) -> Option<Self> {
        Self::single(data, accounts).filter(|t| t.checked.is_some())
    }
}
pub const INITIALIZE: [u8; 1] = [1];
pub const IMMUTABLE_OWNER: [u8; 1] = [22];
pub const IMMUTABLE_SIZE: [u8; 3] = [21, 7, 0];
pub fn sets_close_authority(data: &[u8]) -> bool {
    data.len() == 35 && data.starts_with(&[6, 3, 1])
}
pub fn approves(data: &[u8]) -> bool {
    data.len() == 9 && crate::instructions::approve::Approve::decode(data).is_some()
}
pub fn unwrap_lamports(data: &[u8]) -> Option<u64> {
    Some(u64::from_le_bytes(
        data.strip_prefix(&[45, 1])?.try_into().ok()?,
    ))
}
