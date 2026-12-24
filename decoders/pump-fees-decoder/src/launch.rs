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
        if !matches!(data.len(), 46 | 80) {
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
    if !matches!(data.len(), 159 | 193) || data[..8] != CPI {
        return None;
    }
    let v = Updated::decode(&data[8..])?;
    (borsh::to_vec(&v).ok()?.len() + 16 == data.len()).then_some(v)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_missing_roles_and_versions() {
        assert!(Donation::decode(&[244, 139, 16, 88, 14, 255, 122, 26], &[0; 10]).is_none());
        assert!(Update::decode(&[0; 46], &[0; 20]).is_none());
        assert!(created(&[]).is_none());
        assert!(updated(&[0; 193]).is_none());
    }
}
