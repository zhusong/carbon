use carbon_core::{account_utils::next_account, deserialize::ArrangeAccounts};
use solana_pubkey::Pubkey;

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct InitBoost;

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct InitBoostInstructionAccounts {
    pub pool: Pubkey,
    pub global_config: Pubkey,
    pub creator: Pubkey,
    pub base_mint: Pubkey,
    pub quote_mint: Pubkey,
    pub pool_base_token_account: Pubkey,
    pub pool_quote_token_account: Pubkey,
    pub boost_vault_authority: Pubkey,
    pub boost_vault: Pubkey,
    pub quote_token_program: Pubkey,
    pub system_program: Pubkey,
    pub associated_token_program: Pubkey,
    pub event_authority: Pubkey,
    pub program: Pubkey,
}

impl InitBoost {
    pub fn decode(data: &[u8]) -> Option<Self> {
        (data == [140, 233, 33, 94, 132, 90, 194, 143]).then_some(Self)
    }
}

impl ArrangeAccounts for InitBoost {
    type ArrangedAccounts = InitBoostInstructionAccounts;

    fn arrange_accounts(accounts: &[solana_instruction::AccountMeta]) -> Option<Self::ArrangedAccounts> {
        let mut iter = accounts.iter();
        Some(InitBoostInstructionAccounts {
            pool: next_account(&mut iter)?,
            global_config: next_account(&mut iter)?,
            creator: next_account(&mut iter)?,
            base_mint: next_account(&mut iter)?,
            quote_mint: next_account(&mut iter)?,
            pool_base_token_account: next_account(&mut iter)?,
            pool_quote_token_account: next_account(&mut iter)?,
            boost_vault_authority: next_account(&mut iter)?,
            boost_vault: next_account(&mut iter)?,
            quote_token_program: next_account(&mut iter)?,
            system_program: next_account(&mut iter)?,
            associated_token_program: next_account(&mut iter)?,
            event_authority: next_account(&mut iter)?,
            program: next_account(&mut iter)?,
        })
    }
}
