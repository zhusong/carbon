//! Shared account roles for compiled instructions. Used before allocating
//! AccountMeta vectors during discovery and by the event-to-parent binder.
use super::{BuyExactQuoteInV3, BuyV3, CurveV3Accounts as V3, SellV3};

#[derive(Debug, Clone, Copy)]
pub struct CurveLayout {
    pub version: u8,
    pub base: usize,
    pub quote: Option<usize>,
    pub pool: usize,
    pub base_vault: usize,
    pub quote_vault: Option<usize>,
    pub user: usize,
    pub user_base: usize,
    pub user_quote: Option<usize>,
    pub program: usize,
    pub authority: usize,
    pub base_program: usize,
    pub minimum: usize,
    pub buy: bool,
    pub names: &'static [&'static str],
}

impl CurveLayout {
    /// Unknown selectors are unrelated. Known but malformed trades still need
    /// to be reported by callers instead of being silently skipped.
    pub fn identify(data: &[u8]) -> Option<Self> {
        let selector: [u8; 8] = data.get(..8)?.try_into().ok()?;
        let (version, buy, names): (u8, bool, &'static [&'static str]) = match selector {
            [102, 6, 61, 18, 1, 218, 235, 234] => (1, true, &["buy"]),
            [56, 252, 116, 8, 158, 223, 205, 95] => (1, true, &["buy_exact_sol_in"]),
            [51, 230, 133, 164, 1, 127, 131, 173] => (1, false, &["sell"]),
            [184, 23, 238, 97, 103, 197, 211, 61] => (2, true, &["buy", "buy_v2"]),
            [194, 171, 28, 70, 104, 77, 91, 47] => {
                (2, true, &["buy_exact_quote_in", "buy_exact_quote_in_v2"])
            }
            [93, 246, 130, 60, 231, 233, 64, 178] => (2, false, &["sell", "sell_v2"]),

            BuyV3::DISCRIMINATOR => (3, true, &["buy", "buy_v3"]),
            BuyExactQuoteInV3::DISCRIMINATOR => {
                (3, true, &["buy_exact_quote_in", "buy_exact_quote_in_v3"])
            }
            SellV3::DISCRIMINATOR => (3, false, &["sell", "sell_v3"]),
            _ => return None,
        };
        Some(match version {
            1 => Self {
                version,
                base: 2,
                quote: None,
                pool: 3,
                base_vault: 4,
                quote_vault: None,
                user: 6,
                user_base: 5,
                user_quote: None,
                program: 11,
                authority: 10,
                base_program: if buy { 8 } else { 9 },
                minimum: 12,
                buy,
                names,
            },
            2 => Self {
                version,
                base: 1,
                quote: Some(2),
                pool: 10,
                base_vault: 11,
                quote_vault: Some(12),
                user: 13,
                user_base: 14,
                user_quote: Some(15),
                program: if buy { 26 } else { 25 },
                authority: if buy { 25 } else { 24 },
                base_program: 3,
                minimum: if buy { 27 } else { 26 },
                buy,
                names,
            },

            _ => Self {
                version,
                base: V3::BASE_MINT,
                quote: Some(V3::QUOTE_MINT),
                pool: V3::BONDING_CURVE,
                base_vault: V3::ASSOCIATED_BASE_BONDING_CURVE,
                quote_vault: Some(V3::ASSOCIATED_QUOTE_BONDING_CURVE),
                user: V3::USER,
                user_base: V3::ASSOCIATED_BASE_USER,
                user_quote: Some(V3::ASSOCIATED_QUOTE_USER),
                program: V3::PROGRAM,
                authority: V3::EVENT_AUTHORITY,
                base_program: V3::BASE_TOKEN_PROGRAM,
                minimum: V3::LEN,
                buy,
                names,
            },
        })
    }

    pub fn accepts(&self, data: &[u8], count: usize) -> bool {
        if count < self.minimum || data.len() < 24 {
            return false;
        }
        if self.version != 3 {
            return true;
        }
        if data.starts_with(&BuyExactQuoteInV3::DISCRIMINATOR) && self.buy {
            BuyExactQuoteInV3::valid_args(&data[8..])
        } else if self.buy {
            BuyV3::valid_args(&data[8..])
        } else {
            SellV3::valid_args(&data[8..])
        }
    }
}
