//! Transfer-hook variant of EvtSwap3, with the same Borsh payload.
use super::evt_swap3::EvtSwap3Event;

#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(transparent)
)]
#[derive(Debug, Clone, borsh::BorshSerialize, borsh::BorshDeserialize, PartialEq)]
pub struct EvtSwap3WithTransferHookEvent(pub EvtSwap3Event);

impl EvtSwap3WithTransferHookEvent {
    pub fn decode(data: &[u8]) -> Option<Self> {
        let payload = data.strip_prefix(&[156, 88, 188, 49, 227, 146, 165, 93][..])?;
        borsh::from_slice(payload).ok()
    }
}
