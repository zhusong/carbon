//! Fork compatibility: retain the deployed boost/burn instruction on Carbon 2.

use borsh::{BorshDeserialize, BorshSerialize};

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(BorshSerialize, BorshDeserialize, Debug, PartialEq, Eq, Clone, Hash)]
pub struct BoostBuyAndBurn {
    pub quote_amount_in: u64,
    pub min_base_amount_burned: u64,
}

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, PartialEq, Eq, Clone, Hash)]
pub struct BoostBuyAndBurnInstructionAccounts<T = solana_pubkey::Pubkey> {
    pub pool: T,
    pub authority: T,
    pub global_config: T,
    pub base_mint: T,
    pub quote_mint: T,
    pub pool_base_token_account: T,
    pub pool_quote_token_account: T,
    pub boost_vault_authority: T,
    pub boost_vault: T,
    pub base_token_program: T,
    pub quote_token_program: T,
    pub event_authority: T,
    pub program: T,
}

impl carbon_core::deserialize::ArrangeAccounts for BoostBuyAndBurn {
    type ArrangedAccounts = BoostBuyAndBurnInstructionAccounts;

    fn arrange_accounts(
        accounts: &[solana_instruction::AccountMeta],
    ) -> Option<Self::ArrangedAccounts> {
        let prefix = accounts.first_chunk::<13>()?;
        Self::compiled(&prefix.each_ref().map(|a| a.pubkey))
    }
}

impl BoostBuyAndBurn {
    pub fn compiled<T: Copy>(accounts: &[T]) -> Option<BoostBuyAndBurnInstructionAccounts<T>> {
        let &[pool, authority, global_config, base_mint, quote_mint, pool_base_token_account, pool_quote_token_account, boost_vault_authority, boost_vault, base_token_program, quote_token_program, event_authority, program] =
            accounts
        else {
            return None;
        };
        Some(BoostBuyAndBurnInstructionAccounts {
            pool,
            authority,
            global_config,
            base_mint,
            quote_mint,
            pool_base_token_account,
            pool_quote_token_account,
            boost_vault_authority,
            boost_vault,
            base_token_program,
            quote_token_program,
            event_authority,
            program,
        })
    }

    pub fn decode(data: &[u8]) -> Option<Self> {
        if data.get(..8)? != [105, 68, 6, 175, 0, 7, 35, 162] {
            return None;
        }
        Self::deserialize(&mut &data[8..]).ok()
    }
}
