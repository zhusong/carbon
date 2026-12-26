//! Physical roles shared by TransferChecked and TransferCheckedWithFee.
//! Keep account positions even with remaining signer or hook accounts.
use crate::instructions::{
    transfer_checked::TransferChecked, transfer_checked_with_fee::TransferCheckedWithFee,
};

pub struct CheckedRoles {
    pub source: u8,
    pub mint: u8,
    pub destination: u8,
    pub authority: u8,
}

impl CheckedRoles {
    pub fn from_indices(accounts: &[u8]) -> Option<Self> {
        let &[source, mint, destination, authority, ..] = accounts else {
            return None;
        };
        Some(Self {
            source,
            mint,
            destination,
            authority,
        })
    }
}

/// The generated decoders accept trailing bytes. Receipts require an exact frame.
pub fn checked_amount(data: &[u8]) -> Option<(u64, u8, Option<u64>)> {
    match data.len() {
        10 => TransferChecked::decode(data).map(|v| (v.amount, v.decimals, None)),
        19 => TransferCheckedWithFee::decode(data).map(|v| (v.amount, v.decimals, Some(v.fee))),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn checked_roles_do_not_shift_for_hooks_or_truncated_calls() {
        assert!(CheckedRoles::from_indices(&[3, 4, 7]).is_none());
        let r = CheckedRoles::from_indices(&[3, 4, 7, 1, 8]).unwrap();
        assert_eq!((r.source, r.mint, r.destination, r.authority), (3, 4, 7, 1));
        let mut bytes = vec![26, 1];
        bytes.extend(40u64.to_le_bytes());
        bytes.push(6);
        bytes.extend(5u64.to_le_bytes());
        assert_eq!(checked_amount(&bytes), Some((40, 6, Some(5))));
        assert!(checked_amount(&bytes[..18]).is_none());
        bytes.push(0);
        assert!(checked_amount(&bytes).is_none());
    }
}

/// Single-authority physical legs supported by routed Token-2022 receipts.
/// Multi-signer, transfer hook, and fee-bearing layouts require separate proof.
pub enum ReceiptLeg {
    Immutable {
        account: u8,
    },
    Open {
        account: u8,
        mint: u8,
        owner: solana_pubkey::Pubkey,
    },
    Harvest {
        mint: u8,
        account: u8,
    },
    SetClose {
        account: u8,
        authority: u8,
    },
    Close {
        account: u8,
        authority: u8,
    },
    Checked {
        roles: CheckedRoles,
        amount: u64,
        decimals: u8,
    },
}
impl ReceiptLeg {
    pub fn decode(data: &[u8], accounts: &[u8]) -> Option<Self> {
        use crate::instructions::{
            close_account::CloseAccount,
            harvest_withheld_tokens_to_mint::HarvestWithheldTokensToMint,
            initialize_account3::InitializeAccount3,
            initialize_immutable_owner::InitializeImmutableOwner, set_authority::SetAuthority,
        };
        match (data.len(), accounts) {
            (1, &[account]) => {
                InitializeImmutableOwner::decode(data).map(|_| Self::Immutable { account })
            }
            (33, &[account, mint]) => Some(Self::Open {
                account,
                mint,
                owner: InitializeAccount3::decode(data)?.owner,
            }),
            (2, &[mint, account]) => {
                HarvestWithheldTokensToMint::decode(data).map(|_| Self::Harvest { mint, account })
            }
            (35, &[account, authority]) => {
                let a = SetAuthority::decode(data)?;
                (a.authority_type == crate::types::AuthorityType::CloseAccount
                    && a.new_authority.is_some())
                .then_some(Self::SetClose { account, authority })
            }
            (1, &[account, _, authority]) => {
                CloseAccount::decode(data).map(|_| Self::Close { account, authority })
            }
            (10, [_, _, _, _]) => {
                let t = TransferChecked::decode(data)?;
                Some(Self::Checked {
                    roles: CheckedRoles::from_indices(accounts)?,
                    amount: t.amount,
                    decimals: t.decimals,
                })
            }
            _ => None,
        }
    }
}
#[test]
fn receipt_legs_bind_owner_and_reject_extra_accounts() {
    let data = [9];
    assert!(matches!(
        ReceiptLeg::decode(&data, &[3, 5, 7]),
        Some(ReceiptLeg::Close {
            account: 3,
            authority: 7
        })
    ));
    assert!(ReceiptLeg::decode(&data, &[3, 5, 7, 8]).is_none());
    let mut t = vec![12];
    t.extend(88u64.to_le_bytes());
    t.push(6);
    assert!(matches!(
        ReceiptLeg::decode(&t, &[1, 2, 3, 4]),
        Some(ReceiptLeg::Checked {
            amount: 88,
            decimals: 6,
            ..
        })
    ));
    t.push(0);
    assert!(ReceiptLeg::decode(&t, &[1, 2, 3, 4]).is_none());
}
