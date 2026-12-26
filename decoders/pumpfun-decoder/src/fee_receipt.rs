//! Receipt formats with a quote mint appended after the original event.
//! Check the vector bound before decoding any shareholder data.
use crate::events::{
    collect_creator_fee_event::CollectCreatorFeeEventEvent as Collection,
    distribute_creator_fees_event::DistributeCreatorFeesEventEvent as Distribution,
};
use solana_pubkey::Pubkey;
pub const DISTRIBUTE_V2_NO_PAYOUT: [u8; 9] = [255, 203, 19, 79, 244, 68, 8, 159, 1];
pub fn collection(data: &[u8]) -> Option<(Collection, Pubkey)> {
    let (event, quote) = data.split_at_checked(56)?;
    Some((
        Collection::decode(event)?,
        Pubkey::new_from_array(quote.try_into().ok()?),
    ))
}
pub fn distribution(data: &[u8]) -> Option<(Distribution, Pubkey)> {
    let count = match data.len() {
        222 => 1u32,
        256 => 2,
        _ => return None,
    };
    if data[144..148] != count.to_le_bytes() {
        return None;
    }
    let (event, quote) = data.split_at(data.len() - 32);
    Some((
        Distribution::decode(event)?,
        Pubkey::new_from_array(quote.try_into().ok()?),
    ))
}
pub struct CollectionAccounts<T> {
    pub creator: T,
    pub destination: T,
    pub authority: T,
    pub source: T,
    pub mint: T,
    pub token: T,
    pub associated: T,
    pub system: T,
    pub event: T,
    pub program: T,
}
impl<T: Copy> CollectionAccounts<T> {
    pub fn parse(rows: &[T]) -> Option<Self> {
        let &[creator, destination, authority, source, mint, token, associated, system, event, program] =
            rows
        else {
            return None;
        };
        Some(Self {
            creator,
            destination,
            authority,
            source,
            mint,
            token,
            associated,
            system,
            event,
            program,
        })
    }
}

/// Supported token distributions have one or two owners followed by
/// the same number of destination accounts, in shareholder order.
pub struct DistributionAccounts<'a> {
    pub payer: u8,
    pub base: u8,
    pub curve: u8,
    pub sharing_config: u8,
    pub vault: u8,
    pub system: u8,
    pub event: u8,
    pub program: u8,
    pub source: u8,
    pub mint: u8,
    pub token: u8,
    pub associated: u8,
    pub owners: &'a [u8],
    pub destinations: &'a [u8],
}
impl<'a> DistributionAccounts<'a> {
    pub fn decode(data: &[u8], accounts: &'a [u8]) -> Option<Self> {
        Self::parse(data, accounts, false)
    }

    /// A newly installed sharing config has exactly one prior owner.
    /// The native launch omits the corresponding destination ATA.
    pub fn decode_launch(data: &[u8], accounts: &'a [u8]) -> Option<Self> {
        Self::parse(data, accounts, true)
    }

    fn parse(data: &[u8], accounts: &'a [u8], launch: bool) -> Option<Self> {
        if data != DISTRIBUTE_V2_NO_PAYOUT {
            return None;
        }
        let &[payer, base, curve, sharing_config, vault, system, event, program, source, mint, token, associated, ref rest @ ..] =
            accounts
        else {
            return None;
        };
        let count = match (launch, rest.len()) {
            (true, 1 | 2) | (false, 2) => 1,
            (false, 4) => 2,
            _ => return None,
        };
        let (owners, destinations) = rest.split_at(count);
        Some(Self {
            payer,
            base,
            curve,
            sharing_config,
            vault,
            system,
            event,
            program,
            source,
            mint,
            token,
            associated,
            owners,
            destinations,
        })
    }
}

#[cfg(test)]
mod launch_tests {
    use super::*;

    #[test]
    fn one_old_owner_with_optional_destination_only() {
        let accounts = (0..17).collect::<Vec<u8>>();
        for n in 0..=17 {
            let a = &accounts[..n];
            let call = DistributionAccounts::decode_launch(&DISTRIBUTE_V2_NO_PAYOUT, a);
            assert_eq!(call.is_some(), matches!(n, 13 | 14));
            if let Some(r) = call {
                assert_eq!(r.owners, &[12]);
                assert_eq!(r.destinations, &a[13..]);
            }
            assert_eq!(
                DistributionAccounts::decode(&DISTRIBUTE_V2_NO_PAYOUT, a).is_some(),
                matches!(n, 14 | 16)
            );
            assert!(
                DistributionAccounts::decode_launch(&DISTRIBUTE_V2_NO_PAYOUT[..8], a).is_none()
            );
        }
        let mut bad = DISTRIBUTE_V2_NO_PAYOUT;
        bad[8] = 0;
        assert!(DistributionAccounts::decode_launch(&bad, &accounts[..13]).is_none());
        let mut event = vec![0; 222];
        event[..8].copy_from_slice(&[165, 55, 129, 112, 4, 179, 202, 40]);
        event[144..148].copy_from_slice(&1u32.to_le_bytes());
        assert!(distribution(&event).is_some());
        event[144..148].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(distribution(&event).is_none());
    }
}

pub struct NativeCollection {
    pub creator: u8,
    pub vault: u8,
    pub system: u8,
    pub event: u8,
    pub program: u8,
}
impl NativeCollection {
    pub fn decode(data: &[u8], accounts: &[u8]) -> Option<Self> {
        let &[creator, vault, system, event, program] = accounts else {
            return None;
        };
        if data.len() != 8 {
            return None;
        }
        crate::instructions::collect_creator_fee::CollectCreatorFee::decode(data)?;
        Some(Self {
            creator,
            vault,
            system,
            event,
            program,
        })
    }
}

/// Stable account prefix of a CreateV2 issuance. An extension must
/// never shift the source mint, its authority or the curve inventory.
pub struct LaunchSupply {
    pub mint: u8,
    pub authority: u8,
    pub curve: u8,
    pub vault: u8,
    pub token: u8,
}
impl LaunchSupply {
    pub fn parse(accounts: &[u8]) -> Option<Self> {
        let &[mint, authority, curve, vault, _, _, _, token, ..] = accounts else {
            return None;
        };
        Some(Self {
            mint,
            authority,
            curve,
            vault,
            token,
        })
    }
}
#[test]
fn supply_requires_the_complete_prefix() {
    let a = [1, 2, 3, 4, 5, 6, 7, 8];
    assert!(LaunchSupply::parse(&a[..7]).is_none());
    let s = LaunchSupply::parse(&a).unwrap();
    assert_eq!(
        (s.mint, s.authority, s.curve, s.vault, s.token),
        (1, 2, 3, 4, 8)
    );
}
