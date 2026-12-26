//! Closed launch layouts. Unknown versions do not participate in
//! the launch proof. CPI event encodings must consume their entire payload.
use crate::{
    events::{
        create_fee_sharing_config_event::CreateFeeSharingConfigEventEvent as Created,
        social_fee_pda_created::SocialFeePdaCreatedEvent,
        update_fee_shares_event::UpdateFeeSharesEventEvent as Updated,
    },
    instructions::create_social_fee_pda::CreateSocialFeePda,
    types::Shareholder,
};
pub const CONFIG: [u8; 8] = [195, 78, 86, 76, 111, 52, 251, 213];
const CPI: [u8; 8] = [228, 69, 165, 46, 81, 203, 154, 29];
pub struct Donation {
    pub payer: u8,
    pub beneficiary: u8,
    pub mint: u8,
    pub curve: u8,
    pub sharing: u8,
}
impl Donation {
    pub fn decode(data: &[u8], a: &[u8]) -> Option<Self> {
        if data != [244, 139, 16, 88, 14, 255, 122, 26] || a.len() != 11 {
            return None;
        }
        Some(Self {
            payer: a[2],
            beneficiary: a[5],
            mint: a[7],
            curve: a[8],
            sharing: a[10],
        })
    }
}
const UPDATE_V2: [u8; 8] = [111, 251, 49, 6, 78, 78, 106, 18];
pub const SHARING_SPACE: u64 = 1024;
pub const SOCIAL_SPACE: u64 = 179;

// Local evidence covers 1..=4 in the original V2 proof and a complete
// five-row instruction + event in the funded launch. The IDL uses Vec,
// so this is a receipt support bound, not a protocol-wide maximum.
const MAX_FUNDED_SHARES: usize = 5;
const SHARE_BYTES: usize = 32 + 2;

// Validate both the declared count and the exact enclosing length before
// allowing Borsh to reserve any space for the vector.
fn check_vector(data: &[u8], offset: usize, suffix: usize, max: usize) -> Option<()> {
    let count = u32::from_le_bytes(data.get(offset..offset + 4)?.try_into().ok()?) as usize;
    ((1..=max).contains(&count) && data.len() == offset + 4 + count * SHARE_BYTES + suffix)
        .then_some(())
}

pub struct Update {
    pub v2: bool,
    pub shares: Vec<Shareholder>,
}
impl Update {
    pub fn decode(data: &[u8], accounts: &[u8]) -> Option<Self> {
        let v2 = match data.get(..8)? {
            [189, 13, 136, 99, 187, 164, 237, 35] if accounts.len() == 19 => false,
            d if d == UPDATE_V2 && accounts.len() == 20 => true,
            _ => return None,
        };
        check_vector(data, 8, 0, if v2 { 4 } else { 2 })?;
        let shares: Vec<Shareholder> = borsh::from_slice(&data[8..]).ok()?;
        Some(Self { v2, shares })
    }
}
/// Funded setup between CreateFeeSharingConfig and UpdateFeeSharesV2.
/// Only the *old* shareholder appears in the suffix. SPL quotes also
/// supply that shareholder's token account, even on a zero distribution.
pub struct FundedUpdate {
    pub event: u8,
    pub program: u8,
    pub payer: u8,
    pub global: u8,
    pub mint: u8,
    pub sharing: u8,
    pub curve: u8,
    pub vault: u8,
    pub source: u8,
    pub system: u8,
    pub pump: u8,
    pub pump_event: u8,
    pub amm: u8,
    pub amm_event: u8,
    pub quote: u8,
    pub token: u8,
    pub associated: u8,
    pub amm_vault: u8,
    pub amm_source: u8,
    pub owner: u8,
    pub destination: Option<u8>,
    pub shares: Vec<Shareholder>,
}

impl FundedUpdate {
    pub fn decode(data: &[u8], accounts: &[u8]) -> Option<Self> {
        let &[event, program, payer, global, mint, sharing, curve, vault, source, system, pump, pump_event, amm, amm_event, quote, token, associated, amm_vault, amm_source, owner, ref tail @ ..] =
            accounts
        else {
            return None;
        };
        let destination = match tail {
            [] => None,
            &[dest] => Some(dest),
            _ => return None,
        };
        if data.get(..8)? != UPDATE_V2 {
            return None;
        }
        check_vector(data, 8, 0, MAX_FUNDED_SHARES)?;
        Some(Self {
            event,
            program,
            payer,
            global,
            mint,
            sharing,
            curve,
            vault,
            source,
            system,
            pump,
            pump_event,
            amm,
            amm_event,
            quote,
            token,
            associated,
            amm_vault,
            amm_source,
            owner,
            destination,
            shares: borsh::from_slice(&data[8..]).ok()?,
        })
    }
}

pub fn social(data: &[u8]) -> Option<CreateSocialFeePda> {
    if !(14..=33).contains(&data.len()) || data[8..12] != ((data.len() - 13) as u32).to_le_bytes() {
        return None;
    }
    CreateSocialFeePda::decode(data)
}

pub fn social_created(data: &[u8]) -> Option<SocialFeePdaCreatedEvent> {
    if !(94..=113).contains(&data.len())
        || data[..8] != CPI
        || data[24..28] != ((data.len() - 93) as u32).to_le_bytes()
    {
        return None;
    }
    SocialFeePdaCreatedEvent::decode(&data[8..])
}

pub fn created(data: &[u8]) -> Option<Created> {
    check_vector(data, 153, 1, 1)?;
    if data[..8] != CPI || data[88] != 0 {
        return None;
    }
    Created::decode(&data[8..])
}
pub fn updated(data: &[u8]) -> Option<Updated> {
    check_vector(data, 120, 1, MAX_FUNDED_SHARES)?;
    if data[..8] != CPI || data.last() != Some(&2) {
        return None;
    }
    Updated::decode(&data[8..])
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn funded_suffix_is_independent_of_new_shares_and_bounded_before_decode() {
        let accounts = (0..22).collect::<Vec<u8>>();
        for count in 0..=MAX_FUNDED_SHARES + 1 {
            let mut data = UPDATE_V2.to_vec();
            data.extend((count as u32).to_le_bytes());
            data.resize(12 + count * SHARE_BYTES, 1);
            let mut event = CPI.to_vec();
            event.extend([21, 186, 196, 184, 91, 228, 225, 203]);
            event.resize(120, 0);
            event.extend_from_slice(&data[8..]);
            event.push(2);
            let supported = (1..=MAX_FUNDED_SHARES).contains(&count);
            assert_eq!(updated(&event).is_some(), supported);
            for len in 19..=22 {
                let acc = &accounts[..len];
                let decoded = FundedUpdate::decode(&data, acc);
                assert_eq!(decoded.is_some(), supported && matches!(len, 20 | 21));
                if let Some(v) = decoded {
                    assert_eq!(v.owner, 19);
                    assert_eq!(v.destination, acc.get(20).copied());
                    assert_eq!(v.shares, updated(&event).unwrap().new_shareholders);
                }
                assert!(FundedUpdate::decode(&data[..data.len() - 1], acc).is_none());
            }
            assert!(updated(&event[..event.len() - 1]).is_none());
            *event.last_mut().unwrap() = 3;
            assert!(updated(&event).is_none());
            *event.last_mut().unwrap() = 2;
            for wrong in [0, count as u32 + 1, u32::MAX] {
                event[120..124].copy_from_slice(&wrong.to_le_bytes());
                data[8..12].copy_from_slice(&wrong.to_le_bytes());
                assert!(updated(&event).is_none());
                assert!(FundedUpdate::decode(&data, &accounts[..21]).is_none());
            }
        }
    }

    #[test]
    fn social_creation_requires_exact_strings_and_cpi() {
        let mut call = vec![144, 224, 59, 211, 78, 248, 202, 220];
        call.extend(9u32.to_le_bytes());
        call.extend(b"123456789");
        call.push(2);
        let mut event = CPI.to_vec();
        event.extend([183, 183, 218, 147, 24, 124, 137, 169]);
        event.extend(1i64.to_le_bytes());
        event.extend_from_slice(&call[8..]);
        event.extend([7; 64]);
        assert_eq!(
            social(&call).unwrap().user_id,
            social_created(&event).unwrap().user_id
        );
        assert!(social(&call[..call.len() - 1]).is_none());
        assert!(social_created(&event[..event.len() - 1]).is_none());
        event[0] ^= 1;
        assert!(social_created(&event).is_none());
        event[0] ^= 1;
        event[24..28].copy_from_slice(&u32::MAX.to_le_bytes());
        call[8..12].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(social_created(&event).is_none());
        assert!(social(&call).is_none());
    }

    #[test]
    fn update_v2_multiple_recipients_is_exact() {
        for count in 0..=5 {
            let mut bytes = vec![111, 251, 49, 6, 78, 78, 106, 18];
            let shares = (0..count)
                .map(|_| Shareholder {
                    address: solana_pubkey::Pubkey::new_unique(),
                    share_bps: 2500,
                })
                .collect::<Vec<_>>();
            bytes.extend(borsh::to_vec(&shares).unwrap());
            let decoded = Update::decode(&bytes, &[0; 20]);
            if (1..=4).contains(&count) {
                assert_eq!(decoded.unwrap().shares, shares);
            } else {
                assert!(decoded.is_none());
            }
            bytes.push(0);
            assert!(Update::decode(&bytes, &[0; 20]).is_none());
            bytes.truncate(bytes.len() - 2);
            assert!(Update::decode(&bytes, &[0; 20]).is_none());
        }
    }
    #[test]
    fn rejects_missing_roles_and_versions() {
        assert!(Donation::decode(&[244, 139, 16, 88, 14, 255, 122, 26], &[0; 10]).is_none());
        assert!(Update::decode(&[0; 46], &[0; 20]).is_none());
        assert!(created(&[]).is_none());
        assert!(updated(&[0; 193]).is_none());
    }
}

/// The native launch carries one old shareholder and no SPL payout suffix.
/// The config and update must refer to the very same compiled accounts.
pub struct NativeConfig {
    pub payer: u8,
    pub global: u8,
    pub mint: u8,
    pub sharing: u8,
    pub curve: u8,
    pub pump: u8,
    pub pump_event: u8,
    pub event: u8,
    pub vault: u8,
    pub source: Option<u8>,
    pub update: Update,
}
impl NativeConfig {
    pub fn decode(data: &[u8], setup: &[u8], change: &[u8], accounts: &[u8]) -> Option<Self> {
        let &[_, _, payer, global, mint, sharing, _, curve, pump, pump_event, _, _, _] = setup
        else {
            return None;
        };
        if data != CONFIG {
            return None;
        }
        let update = Update::decode(change, accounts)?;
        if accounts[2..6] != setup[2..6] || accounts[6] != curve || accounts.last() != Some(&payer)
        {
            return None;
        }
        Some(Self {
            payer,
            global,
            mint,
            sharing,
            curve,
            pump,
            pump_event,
            event: accounts[0],
            vault: accounts[7],
            source: update.v2.then_some(accounts[8]),
            update,
        })
    }
}

#[test]
fn native_config_rejects_changed_identity_and_trailing_accounts() {
    let setup = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
    let mut accounts = [
        0, 1, 2, 3, 4, 5, 7, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 2,
    ];
    let mut data = UPDATE_V2.to_vec();
    data.extend(1u32.to_le_bytes());
    data.extend([1; 32]);
    data.extend(10000u16.to_le_bytes());
    let parse = |a: &[u8]| NativeConfig::decode(&CONFIG, &setup, &data, a);
    assert_eq!(parse(&accounts).unwrap().source, Some(10));
    assert!(parse(&accounts[..19]).is_none());
    assert!(parse(&[&accounts[..], &[2]].concat()).is_none());
    for i in [2, 3, 4, 5, 6, 19] {
        accounts[i] ^= 1;
        assert!(parse(&accounts).is_none());
        accounts[i] ^= 1;
    }
}
