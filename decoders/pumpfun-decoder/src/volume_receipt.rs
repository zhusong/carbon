//! Exact Pump volume maintenance layouts. The caller checks program, depth,
//! authority and binds this invocation to the settled trade and accumulator.
use crate::events::{
    close_user_volume_accumulator_event::CloseUserVolumeAccumulatorEventEvent as Closed,
    init_user_volume_accumulator_event::InitUserVolumeAccumulatorEventEvent as Initialized,
};
use crate::instructions::{
    close_user_volume_accumulator::CloseUserVolumeAccumulator as Close,
    init_user_volume_accumulator::InitUserVolumeAccumulator as Init,
};
use solana_pubkey::Pubkey;

pub struct InitRoles<T> {
    pub payer: T,
    pub user: T,
    pub accumulator: T,
    pub system: T,
    pub authority: T,
    pub program: T,
}
pub struct CloseRoles<T> {
    pub user: T,
    pub accumulator: T,
    pub authority: T,
    pub program: T,
}
impl<T: Copy> InitRoles<T> {
    pub fn decode(data: &[u8], accounts: &[T]) -> Option<Self> {
        let &[payer, user, accumulator, system, authority, program] = accounts else {
            return None;
        };
        if data.len() != 8 {
            return None;
        }
        Init::decode(data)?;
        Some(Self {
            payer,
            user,
            accumulator,
            system,
            authority,
            program,
        })
    }
}
impl<T: Copy> CloseRoles<T> {
    pub fn decode(data: &[u8], accounts: &[T]) -> Option<Self> {
        let &[user, accumulator, authority, program] = accounts else {
            return None;
        };
        if data.len() != 8 {
            return None;
        }
        Close::decode(data)?;
        Some(Self {
            user,
            accumulator,
            authority,
            program,
        })
    }
}
impl InitRoles<Pubkey> {
    pub fn matches_event(&self, data: &[u8]) -> bool {
        data.len() == 80
            && Initialized::decode(data)
                .is_some_and(|e| e.payer == self.payer && e.user == self.user)
    }
}
impl CloseRoles<Pubkey> {
    pub fn matches_event(&self, data: &[u8]) -> bool {
        data.len() == 80 && Closed::decode(data).is_some_and(|e| e.user == self.user)
    }
}
#[test]
fn exact_layouts_cannot_be_substituted() {
    let init = [94, 6, 202, 115, 255, 96, 232, 183];
    let close = [249, 69, 164, 218, 150, 103, 84, 138];
    let roles = [13u8, 1, 21, 5, 2, 8];
    assert_eq!(InitRoles::decode(&init, &roles).unwrap().accumulator, 21);
    assert!(InitRoles::decode(&init, &roles[..5]).is_none());
    assert!(InitRoles::decode(&close, &roles).is_none());
    assert_eq!(
        CloseRoles::decode(&close, &roles[..4]).unwrap().accumulator,
        1
    );
    assert!(CloseRoles::decode(&close, &roles[..3]).is_none());
    assert!(CloseRoles::decode(&close, &roles).is_none());
    assert!(CloseRoles::decode(&init, &roles[..4]).is_none());
    assert!(CloseRoles::decode(&close[..7], &roles[..4]).is_none());
}
