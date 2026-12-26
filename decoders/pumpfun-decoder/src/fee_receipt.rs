//! Receipt formats with a quote mint appended after the original event.
//! Check the vector bound before decoding any shareholder data.
use crate::events::{
    collect_creator_fee_event::CollectCreatorFeeEventEvent as Collection,
    distribute_creator_fees_event::DistributeCreatorFeesEventEvent as Distribution,
};
use solana_pubkey::Pubkey;
pub const DISTRIBUTE_V2_NO_PAYOUT: [u8; 9] = [255, 203, 19, 79, 244, 68, 8, 159, 1];
pub fn collection(data: &[u8]) -> Option<(Collection, Pubkey)> {
    let (event, quote) = data.split_at_checked(56)?;
    Some((
        Collection::decode(event)?,
        Pubkey::new_from_array(quote.try_into().ok()?),
    ))
}
pub fn distribution(data: &[u8]) -> Option<(Distribution, Pubkey)> {
    let count = match data.len() {
        222 => 1u32,
        256 => 2,
        _ => return None,
    };
    if data[144..148] != count.to_le_bytes() {
        return None;
    }
    let (event, quote) = data.split_at(data.len() - 32);
    Some((
        Distribution::decode(event)?,
        Pubkey::new_from_array(quote.try_into().ok()?),
    ))
}
pub struct CollectionAccounts<T> {
    pub creator: T,
    pub destination: T,
    pub authority: T,
    pub source: T,
    pub mint: T,
    pub token: T,
    pub associated: T,
    pub system: T,
    pub event: T,
    pub program: T,
}
impl<T: Copy> CollectionAccounts<T> {
    pub fn parse(rows: &[T]) -> Option<Self> {
        let &[creator, destination, authority, source, mint, token, associated, system, event, program] =
            rows
        else {
            return None;
        };
        Some(Self {
            creator,
            destination,
            authority,
            source,
            mint,
            token,
            associated,
            system,
            event,
            program,
        })
    }
}
