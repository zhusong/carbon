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

pub fn initializes_mint(data: &[u8]) -> bool {
    matches!(data.first(), Some(0 | 20))
}
pub fn issues_tokens(data: &[u8]) -> bool {
    matches!(data.first(), Some(7 | 14))
}
pub struct MintInitialization {
    pub mint: u8,
    pub decimals: u8,
    pub authority: solana_pubkey::Pubkey,
}
impl MintInitialization {
    pub fn decode(data: &[u8], keys: &[u8]) -> Option<Self> {
        use crate::instructions::{
            initialize_mint::InitializeMint, initialize_mint2::InitializeMint2,
        };
        let mint = *keys.first()?;
        let (decimals, authority) = if let Some(t) = InitializeMint::decode(data) {
            (t.decimals, t.mint_authority)
        } else {
            let t = InitializeMint2::decode(data)?;
            (t.decimals, t.mint_authority)
        };
        Some(Self {
            mint,
            decimals,
            authority,
        })
    }
}
pub struct MintIssue {
    pub mint: u8,
    pub destination: u8,
    pub authority: u8,
    pub amount: u64,
    pub decimals: Option<u8>,
}
impl MintIssue {
    pub fn decode(data: &[u8], accounts: &[u8]) -> Option<Self> {
        use crate::instructions::{mint_to::MintTo, mint_to_checked::MintToChecked};
        let &[mint, destination, authority, ..] = accounts else {
            return None;
        };
        let (amount, decimals) = if let Some(t) = MintTo::decode(data) {
            (t.amount, None)
        } else {
            let t = MintToChecked::decode(data)?;
            (t.amount, Some(t.decimals))
        };
        Some(Self {
            mint,
            destination,
            authority,
            amount,
            decimals,
        })
    }
}

pub const HARVEST_WITHHELD: [u8; 2] = [26, 4];

pub fn is_checked_burn(data: &[u8]) -> bool {
    data.first() == Some(&15)
}
pub fn is_burn(data: &[u8]) -> bool {
    matches!(data.first(), Some(8 | 15))
}
pub fn is_close(data: &[u8]) -> bool {
    data.first() == CLOSE.first()
}

/// Only identifies operations which can change ownership before settlement.
/// Keep malformed recognized opcodes visible to the caller for rejection.
#[derive(Debug, PartialEq, Eq)]
pub enum Lifecycle {
    Initialize,
    Close,
    ChangeOwner,
}
pub fn lifecycle(data: &[u8]) -> Option<Lifecycle> {
    match data {
        [1 | 16 | 18, ..] => Some(Lifecycle::Initialize),
        [9, ..] => Some(Lifecycle::Close),
        [6, 2, ..] => Some(Lifecycle::ChangeOwner),
        _ => None,
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum AccountOwner {
    Index(u8),
    Address(solana_pubkey::Pubkey),
}
pub struct Initialization {
    pub account: u8,
    pub mint: u8,
    pub owner: AccountOwner,
    pub remaining: usize,
}
impl Initialization {
    pub fn decode(data: &[u8], keys: &[u8]) -> Option<Self> {
        use crate::instructions::initialize_account2::InitializeAccount2;
        let &[account, mint, ref rest @ ..] = keys else {
            return None;
        };
        let (owner, remaining) = if let Some(t) = initialize3(data) {
            (AccountOwner::Address(t.owner), rest.len())
        } else if data == INITIALIZE {
            (
                AccountOwner::Index(*rest.first()?),
                rest.len().checked_sub(2)?,
            )
        } else if data.len() == 33 {
            let t = InitializeAccount2::decode(data)?;
            (AccountOwner::Address(t.owner), rest.len().checked_sub(1)?)
        } else {
            return None;
        };
        Some(Self {
            account,
            mint,
            owner,
            remaining,
        })
    }
}

pub fn sync_native_account(data: &[u8], accounts: &[u8]) -> Option<u8> {
    let &[account] = accounts else { return None };
    (data == SYNC_NATIVE).then_some(account)
}

pub fn single_close_authority(data: &[u8], accounts: &[u8]) -> Option<u8> {
    let &[_, _, authority] = accounts else {
        return None;
    };
    (data == CLOSE).then_some(authority)
}

/// Candidate target for InitializeAccount, CloseAccount and SetAuthority.
/// Program identity and opcode must still be checked before claiming a change.
pub fn lifecycle_target(accounts: &[u8]) -> Option<u8> {
    accounts.first().copied()
}

/// Candidate endpoints only. Never use this probe as transfer evidence.
pub fn checked_endpoints(data: &[u8], indices: &[u8]) -> Option<(u8, u8)> {
    let &[source, _, destination, ..] = indices else {
        return None;
    };
    is_checked(data).then_some((source, destination))
}

#[cfg(test)]
mod endpoint_tests {
    use super::*;

    #[test]
    fn probe_does_not_hide_a_truncated_checked_payment() {
        let indices = [3, 2, 1];
        assert_eq!(checked_endpoints(&[12], &indices), Some((3, 1)));
        assert!(Payment::decode(&[12], &indices).is_none());
        assert!(checked_endpoints(&[3], &indices).is_none());
        assert!(checked_endpoints(&[12], &indices[..2]).is_none());
    }
}

/// A close must name the account, SOL destination and authority. Additional
/// signers do not move the destination. Preserve malformed targets for rejection.
pub fn close_destination(data: &[u8], accounts: &[u8], target: u8) -> Option<u8> {
    let &[account, destination, _, ..] = accounts else {
        return None;
    };
    (data == CLOSE && account == target).then_some(destination)
}

#[test]
fn close_receipt_requires_authority_and_exact_frame() {
    assert_eq!(close_destination(&CLOSE, &[1, 2, 3, 4], 1), Some(2));
    assert_eq!(close_destination(&CLOSE, &[1, 2], 1), None);
    assert_eq!(close_destination(&CLOSE, &[1, 2, 3], 2), None);
    assert_eq!(close_destination(&[9, 0], &[1, 2, 3], 1), None);
}
