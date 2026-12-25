//! Closed native launch layouts. Unknown versions do not participate in
//! the launch proof. CPI event encodings must consume their entire payload.
use crate::{
    events::{
        create_fee_sharing_config_event::CreateFeeSharingConfigEventEvent as Created,
        update_fee_shares_event::UpdateFeeSharesEventEvent as Updated,
    },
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
pub struct Update {
    pub v2: bool,
    pub shares: Vec<Shareholder>,
}
impl Update {
    pub fn decode(data: &[u8], accounts: &[u8]) -> Option<Self> {
        let v2 = match data.get(..8)? {
            [189, 13, 136, 99, 187, 164, 237, 35] if accounts.len() == 19 => false,
            [111, 251, 49, 6, 78, 78, 106, 18] if accounts.len() == 20 => true,
            _ => return None,
        };
        // V2 carries a Borsh vector. Bound the count before allocating and
        // consume exactly the declared number of pubkey + u16 rows.
        let n = u32::from_le_bytes(data.get(8..12)?.try_into().ok()?) as usize;
        if !(1..=if v2 { 4 } else { 2 }).contains(&n) || data.len() != 12 + n * 34 {
            return None;
        }
        let shares: Vec<Shareholder> = borsh::from_slice(&data[8..]).ok()?;
        Some(Self { v2, shares })
    }
}
pub fn created(data: &[u8]) -> Option<Created> {
    if data.len() != 192 || data[..8] != CPI {
        return None;
    }
    let v = Created::decode(&data[8..])?;
    (borsh::to_vec(&v).ok()?.len() + 16 == data.len()).then_some(v)
}
pub fn updated(data: &[u8]) -> Option<Updated> {
    if !matches!(data.len(), 159 | 193 | 227 | 261) || data[..8] != CPI {
        return None;
    }
    let v = Updated::decode(&data[8..])?;
    (borsh::to_vec(&v).ok()?.len() + 16 == data.len()).then_some(v)
}
#[cfg(test)]
mod tests {
    use super::*;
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
