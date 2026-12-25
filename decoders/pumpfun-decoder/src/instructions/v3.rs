//! Pump curve V3. The three IDL instructions share the same ordered accounts.
//! Older buys omit the final OptionBool. A present flag must be a Borsh bool.
use crate::types::OptionBool;
use carbon_core::deserialize::ArrangeAccounts;
use solana_instruction::AccountMeta;
use solana_pubkey::Pubkey;

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CurveV3Accounts {
    pub global: Pubkey,
    pub base_mint: Pubkey,
    pub quote_mint: Pubkey,
    pub base_token_program: Pubkey,
    pub quote_token_program: Pubkey,
    pub bonding_curve: Pubkey,
    pub associated_base_bonding_curve: Pubkey,
    pub associated_quote_bonding_curve: Pubkey,
    pub user: Pubkey,
    pub associated_base_user: Pubkey,
    pub associated_quote_user: Pubkey,
    pub user_volume_accumulator: Pubkey,
    pub fee_config: Pubkey,
    pub buyback_fee_recipient: Pubkey,
    pub system_program: Pubkey,
    pub event_authority: Pubkey,
    pub program: Pubkey,
    pub remaining: Vec<AccountMeta>,
}

impl CurveV3Accounts {
    pub const LEN: usize = 17;
    pub const GLOBAL: usize = 0;
    pub const BASE_MINT: usize = 1;
    pub const QUOTE_MINT: usize = 2;
    pub const BASE_TOKEN_PROGRAM: usize = 3;
    pub const QUOTE_TOKEN_PROGRAM: usize = 4;
    pub const BONDING_CURVE: usize = 5;
    pub const ASSOCIATED_BASE_BONDING_CURVE: usize = 6;
    pub const ASSOCIATED_QUOTE_BONDING_CURVE: usize = 7;
    pub const USER: usize = 8;
    pub const ASSOCIATED_BASE_USER: usize = 9;
    pub const ASSOCIATED_QUOTE_USER: usize = 10;
    pub const USER_VOLUME_ACCUMULATOR: usize = 11;
    pub const FEE_CONFIG: usize = 12;
    pub const BUYBACK_FEE_RECIPIENT: usize = 13;
    pub const SYSTEM_PROGRAM: usize = 14;
    pub const EVENT_AUTHORITY: usize = 15;
    pub const PROGRAM: usize = 16;

    pub fn arrange(accounts: &[AccountMeta]) -> Option<Self> {
        let remaining = accounts.get(Self::LEN..)?.to_vec();
        Some(Self {
            global: accounts[Self::GLOBAL].pubkey,
            base_mint: accounts[Self::BASE_MINT].pubkey,
            quote_mint: accounts[Self::QUOTE_MINT].pubkey,
            base_token_program: accounts[Self::BASE_TOKEN_PROGRAM].pubkey,
            quote_token_program: accounts[Self::QUOTE_TOKEN_PROGRAM].pubkey,
            bonding_curve: accounts[Self::BONDING_CURVE].pubkey,
            associated_base_bonding_curve: accounts[Self::ASSOCIATED_BASE_BONDING_CURVE].pubkey,
            associated_quote_bonding_curve: accounts[Self::ASSOCIATED_QUOTE_BONDING_CURVE].pubkey,
            user: accounts[Self::USER].pubkey,
            associated_base_user: accounts[Self::ASSOCIATED_BASE_USER].pubkey,
            associated_quote_user: accounts[Self::ASSOCIATED_QUOTE_USER].pubkey,
            user_volume_accumulator: accounts[Self::USER_VOLUME_ACCUMULATOR].pubkey,
            fee_config: accounts[Self::FEE_CONFIG].pubkey,
            buyback_fee_recipient: accounts[Self::BUYBACK_FEE_RECIPIENT].pubkey,
            system_program: accounts[Self::SYSTEM_PROGRAM].pubkey,
            event_authority: accounts[Self::EVENT_AUTHORITY].pubkey,
            program: accounts[Self::PROGRAM].pubkey,
            remaining,
        })
    }
}

pub type BuyExactQuoteInV3InstructionAccounts = CurveV3Accounts;

#[derive(Debug, Clone, PartialEq, borsh::BorshSerialize, borsh::BorshDeserialize)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct BuyExactQuoteInV3 {
    pub spendable_quote_in: u64,
    pub min_tokens_out: u64,
    pub partial_fill: OptionBool,
}
impl BuyExactQuoteInV3 {
    pub const DISCRIMINATOR: [u8; 8] = [225, 247, 80, 30, 213, 179, 132, 136];

    #[inline]
    pub fn decode(data: &[u8]) -> Option<Self> {
        let args = data.strip_prefix(&Self::DISCRIMINATOR)?;
        if !Self::valid_args(args) {
            return None;
        }
        // Some successful ExactQuoteIn calls repeat the enabled flag.
        // Keep the canonical payload and accept only that exact suffix.
        borsh::from_slice(&args[..args.len().min(17)]).ok()
    }

    pub(super) fn valid_args(args: &[u8]) -> bool {
        BuyV3::valid_args(args) || (args.len() == 18 && args[16..] == [1, 1])
    }
}

impl ArrangeAccounts for BuyExactQuoteInV3 {
    type ArrangedAccounts = CurveV3Accounts;
    fn arrange_accounts(accounts: &[AccountMeta]) -> Option<Self::ArrangedAccounts> {
        CurveV3Accounts::arrange(accounts)
    }
}

pub type BuyV3InstructionAccounts = CurveV3Accounts;

#[derive(Debug, Clone, PartialEq, borsh::BorshSerialize, borsh::BorshDeserialize)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct BuyV3 {
    pub amount: u64,
    pub max_sol_cost: u64,
    pub partial_fill: OptionBool,
}
impl BuyV3 {
    pub const DISCRIMINATOR: [u8; 8] = [7, 5, 29, 196, 245, 23, 101, 80];

    #[inline]
    pub fn decode(data: &[u8]) -> Option<Self> {
        let args = data.strip_prefix(&Self::DISCRIMINATOR)?;
        if !Self::valid_args(args) {
            return None;
        }
        borsh::from_slice(args).ok()
    }

    pub(super) fn valid_args(args: &[u8]) -> bool {
        args.len() == 16 || (args.len() == 17 && args[16] <= 1)
    }
}

impl ArrangeAccounts for BuyV3 {
    type ArrangedAccounts = CurveV3Accounts;
    fn arrange_accounts(accounts: &[AccountMeta]) -> Option<Self::ArrangedAccounts> {
        CurveV3Accounts::arrange(accounts)
    }
}

pub type SellV3InstructionAccounts = CurveV3Accounts;

#[derive(Debug, Clone, PartialEq, borsh::BorshSerialize, borsh::BorshDeserialize)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SellV3 {
    pub amount: u64,
    pub min_sol_output: u64,
}
impl SellV3 {
    pub const DISCRIMINATOR: [u8; 8] = [28, 146, 222, 119, 38, 196, 105, 213];

    #[inline]
    pub fn decode(data: &[u8]) -> Option<Self> {
        let args = data.strip_prefix(&Self::DISCRIMINATOR)?;
        if !Self::valid_args(args) {
            return None;
        }
        borsh::from_slice(&args[..16]).ok()
    }

    pub(super) fn valid_args(args: &[u8]) -> bool {
        args.len() == 16 || (args.len() == 17 && args[16] == 0)
    }
}

impl ArrangeAccounts for SellV3 {
    type ArrangedAccounts = CurveV3Accounts;
    fn arrange_accounts(accounts: &[AccountMeta]) -> Option<Self::ArrangedAccounts> {
        CurveV3Accounts::arrange(accounts)
    }
}
