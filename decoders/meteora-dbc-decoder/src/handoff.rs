//! Compiled account identities for DBC SPL launch and creator transfer.
//! This is a layout probe, not proof of the pool's registration.
use crate::instructions::{
    initialize_virtual_pool_with_spl_token::InitializeVirtualPoolWithSplToken as Init,
    transfer_pool_creator::TransferPoolCreator as Transfer,
};
pub struct Launch {
    pub config: u8,
    pub creator: u8,
    pub mint: u8,
    pub pool: u8,
    pub payer: u8,
    pub event: u8,
    pub program: u8,
}
impl Launch {
    pub fn parse(data: &[u8], keys: &[u8]) -> Option<Self> {
        if !data.starts_with(&Init::SELECTOR) {
            return None;
        }
        let &[config, _, creator, mint, _, pool, _, _, _, _, payer, _, _, _, event, program, ..] =
            keys
        else {
            return None;
        };
        Some(Self {
            config,
            creator,
            mint,
            pool,
            payer,
            event,
            program,
        })
    }
}
pub struct Handoff {
    pub target: u8,
    pub cfg: u8,
    pub from: u8,
    pub to: u8,
    pub authority: u8,
    pub program: u8,
}
impl Handoff {
    pub fn parse(data: &[u8], keys: &[u8]) -> Option<Self> {
        if data != Transfer::SELECTOR {
            return None;
        }
        let &[target, cfg, from, to, authority, program] = keys else {
            return None;
        };
        Some(Self {
            target,
            cfg,
            from,
            to,
            authority,
            program,
        })
    }
}
