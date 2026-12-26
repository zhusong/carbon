//! Pump curve fee calls and their Anchor self-CPI. A native payment
//! uses the system sentinel in the event, not the WSOL mint of the call.
//! Keep compiled indices so consumers can bind transaction balance rows.
use solana_pubkey::Pubkey;

pub const PROTOCOL: [u8; 8] = [8, 48, 190, 7, 182, 68, 183, 229];
pub const CREATOR: [u8; 8] = [32, 246, 191, 52, 8, 201, 73, 186];

#[derive(Debug, PartialEq, Eq)]
pub struct CurveSweep<T = u8> {
    pub creator: bool,
    pub payer: T,
    pub global: T,
    pub base: T,
    pub quote: T,
    pub token: T,
    pub associated: T,
    pub system: T,
    pub curve: T,
    pub vault: T,
    pub recipient: T,
    pub destination: T,
    pub authority: T,
    pub program: T,
}

impl<T: Copy> CurveSweep<T> {
    pub fn decode(data: &[u8], accounts: &[T]) -> Option<Self> {
        let creator = match <[u8; 8]>::try_from(data).ok()? {
            PROTOCOL => false,
            CREATOR => true,
            _ => return None,
        };
        let &[payer, global, base, quote, token, associated, system, curve, vault, recipient, destination, authority, program] =
            accounts
        else {
            return None;
        };
        Some(Self {
            creator,
            payer,
            global,
            base,
            quote,
            token,
            associated,
            system,
            curve,
            vault,
            recipient,
            destination,
            authority,
            program,
        })
    }
}

#[derive(Debug, PartialEq, Eq, borsh::BorshDeserialize)]
pub struct CurveSweepEvent {
    pub timestamp: i64,
    pub base: Pubkey,
    pub curve: Pubkey,
    pub quote: Pubkey,
    pub recipient: Pubkey,
    pub amount: u64,
    pub creator: bool,
}
impl CurveSweepEvent {
    pub fn decode_cpi(data: &[u8]) -> Option<Self> {
        Self::decode_body(data.strip_prefix(&[228, 69, 165, 46, 81, 203, 154, 29])?)
    }
    pub fn decode_body(data: &[u8]) -> Option<Self> {
        borsh::from_slice(data.strip_prefix(&[116, 43, 77, 189, 17, 122, 72, 43])?).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_layout_and_fee_kind() {
        let accounts: Vec<u8> = (0..13).collect();
        let call = CurveSweep::decode(&PROTOCOL, &accounts).unwrap();
        assert_eq!((call.curve, call.recipient, call.creator), (7, 9, false));
        assert!(CurveSweep::decode(&CREATOR, &accounts).unwrap().creator);
        assert!(CurveSweep::decode(&CREATOR, &accounts[..12]).is_none());
        assert!(CurveSweep::decode(&[0; 8], &accounts).is_none());
        let mut data = vec![
            228, 69, 165, 46, 81, 203, 154, 29, 116, 43, 77, 189, 17, 122, 72, 43,
        ];
        data.resize(152, 0);
        data.extend(552397u64.to_le_bytes());
        data.push(0);
        assert_eq!(CurveSweepEvent::decode_cpi(&data).unwrap().amount, 552397);
        data[160] = 2;
        assert!(CurveSweepEvent::decode_cpi(&data).is_none());
        data[160] = 1;
        data.push(0);
        assert!(CurveSweepEvent::decode_cpi(&data).is_none());
    }
}
