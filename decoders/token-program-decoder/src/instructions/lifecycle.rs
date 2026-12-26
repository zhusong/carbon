//! Common SPL Token and Token-2022 account evidence from compiled instructions.
//! Only resolves the roles needed to identify ephemeral accounts, not authorization.
use super::{CloseAccount, InitializeAccount, InitializeAccount2, InitializeAccount3};
use solana_pubkey::Pubkey;

pub enum Owner {
    Index(u8),
    Address(Pubkey),
}
pub enum Lifecycle {
    Initialized { account: u8, mint: u8, owner: Owner },
    Closed { account: u8 },
}

impl Lifecycle {
    pub fn decode(data: &[u8], indices: &[u8]) -> Option<Self> {
        let &account = indices.first()?;
        if CloseAccount::decode(data).is_some() {
            return Some(Self::Closed { account });
        }
        let &mint = indices.get(1)?;
        let owner = if InitializeAccount::decode(data).is_some() {
            Owner::Index(*indices.get(2)?)
        } else if let Some(ix) = InitializeAccount2::decode(data) {
            Owner::Address(ix.owner)
        } else {
            Owner::Address(InitializeAccount3::decode(data)?.owner)
        };
        Some(Self::Initialized {
            account,
            mint,
            owner,
        })
    }
}
