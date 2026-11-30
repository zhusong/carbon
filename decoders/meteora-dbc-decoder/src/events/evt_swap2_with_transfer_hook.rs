//! Transfer-hook variant of EvtSwap2, with the same Borsh payload.
use super::evt_swap2::EvtSwap2Event;

#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(transparent)
)]
#[derive(Debug, Clone, borsh::BorshSerialize, borsh::BorshDeserialize, PartialEq)]
pub struct EvtSwap2WithTransferHookEvent(pub EvtSwap2Event);

impl EvtSwap2WithTransferHookEvent {
    pub fn decode(data: &[u8]) -> Option<Self> {
        let payload = data.strip_prefix(&[134, 59, 168, 120, 94, 51, 114, 231][..])?;
        borsh::from_slice(payload).ok()
    }
}
