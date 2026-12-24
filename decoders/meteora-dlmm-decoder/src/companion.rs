//! Pair a Swap2Evt with the extended CPI summary. No amounts are substituted
//! until the entire shared part, including fees and direction, agrees.
use crate::{
    events::swap2_evt::Swap2EvtEvent,
    instructions::{swap::Swap, swap2::Swap2, swap_exact_out2::SwapExactOut2},
};
use solana_pubkey::Pubkey;

const CPI: [u8; 8] = [228, 69, 165, 46, 81, 203, 154, 29];
const EXT: [u8; 8] = [243, 37, 128, 57, 200, 30, 159, 216];

pub struct Summary {
    pub event: Swap2EvtEvent,
    pub net_in: u64,
    pub net_out: u64,
}
impl Summary {
    pub fn decode(a: &[u8], b: &[u8]) -> Option<Self> {
        if a.len() != 163
            || b.len() != 179
            || a[..8] != CPI
            || b[..8] != CPI
            || b[8..16] != EXT
            || a[16..113] != b[16..113]
            || b[121..129] != a[121..129]
            || a[113..121] != b[137..145]
            || b[145..] != a[129..]
        {
            return None;
        }
        let event = Swap2EvtEvent::decode(&a[8..])?;
        let net_in = u64::from_le_bytes(b[113..121].try_into().ok()?);
        let net_out = u64::from_le_bytes(b[129..137].try_into().ok()?);
        if net_in > event.amount_in || net_out > event.amount_out {
            return None;
        }
        Some(Self {
            event,
            net_in,
            net_out,
        })
    }
}
pub struct SwapContext {
    pub pair: Pubkey,
    pub user: Pubkey,
    pub authority: Pubkey,
    pub x: Pubkey,
    pub y: Pubkey,
    pub reserve_x: Pubkey,
    pub reserve_y: Pubkey,
    pub user_in: Pubkey,
    pub user_out: Pubkey,
    pub host: Pubkey,
    pub amount: u64,
    pub exact_out: Option<u64>,
}
impl SwapContext {
    pub fn decode(data: &[u8], accounts: &[u8], keys: &[Pubkey]) -> Option<Self> {
        let (authority, amount, exact_out) = if let Some(s) = SwapExactOut2::decode(data) {
            if borsh::to_vec(&s).ok()?.len() + 8 != data.len() {
                return None;
            }
            (14, s.max_in_amount, Some(s.out_amount))
        } else if let Some(s) = Swap2::decode(data) {
            if borsh::to_vec(&s).ok()?.len() + 8 != data.len() {
                return None;
            }
            (14, s.amount_in, None)
        } else {
            if data.len() != 24 {
                return None;
            }
            (13, Swap::decode(data)?.amount_in, None)
        };
        let k = |i: usize| keys.get(*accounts.get(i)? as usize).copied();
        if k(authority + 1)? != crate::PROGRAM_ID {
            return None;
        }
        Some(Self {
            pair: k(0)?,
            user: k(10)?,
            authority: k(authority)?,
            x: k(6)?,
            y: k(7)?,
            reserve_x: k(2)?,
            reserve_y: k(3)?,
            user_in: k(4)?,
            user_out: k(5)?,
            host: k(9)?,
            exact_out,
            amount,
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn truncated_and_unknown() {
        assert!(Summary::decode(&[0; 163], &[0; 178]).is_none());
        assert!(Summary::decode(&[0; 163], &[0; 179]).is_none());
        assert!(SwapContext::decode(
            &[
                248, 198, 158, 145, 225, 117, 135, 200, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                0, 0
            ],
            &[],
            &[]
        )
        .is_none());
    }
}
