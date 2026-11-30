use carbon_core::instruction::InstructionDecoder;
use carbon_meteora_dbc_decoder::{
    instructions::{CpiEvent, MeteoraDbcInstruction},
    MeteoraDbcDecoder, PROGRAM_ID,
};
use solana_instruction::{AccountMeta, Instruction};
use solana_pubkey::Pubkey;

#[test]
fn idl_022_events_and_instructions_require_their_exact_layouts() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("idl_022.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let name = case["variant"].as_str().unwrap();
        let data = case["hex"]
            .as_str()
            .unwrap()
            .as_bytes()
            .chunks_exact(2)
            .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
            .collect::<Vec<_>>();
        let mut ix = Instruction {
            program_id: PROGRAM_ID,
            data,
            accounts: vec![
                AccountMeta::new_readonly(Pubkey::default(), false);
                case["accounts"].as_u64().unwrap() as usize
            ],
        };
        let decoded = MeteoraDbcDecoder
            .decode_instruction(&ix)
            .unwrap_or_else(|| panic!("missed {name}"));
        if let MeteoraDbcInstruction::CpiEvent { data, .. } = decoded {
            assert_eq!(case["event"], true);
            let variant = match &data {
                CpiEvent::EvtClaimProtocolFee2(_) => "EvtClaimProtocolFee2",
                CpiEvent::EvtCloseTokenBadge(_) => "EvtCloseTokenBadge",
                CpiEvent::EvtCreateConfig3(_) => "EvtCreateConfig3",
                CpiEvent::EvtCreateConfigV2WithTransferHook(_) => {
                    "EvtCreateConfigV2WithTransferHook"
                }
                CpiEvent::EvtCreateTokenBadge(_) => "EvtCreateTokenBadge",
                CpiEvent::EvtCurveCompleteWithTransferHook(_) => "EvtCurveCompleteWithTransferHook",
                CpiEvent::EvtInitializePoolWithTransferHook(_) => {
                    "EvtInitializePoolWithTransferHook"
                }
                CpiEvent::EvtSwap2WithTransferHook(_) => "EvtSwap2WithTransferHook",
                CpiEvent::EvtSwap3WithTransferHook(_) => "EvtSwap3WithTransferHook",
                _ => panic!("unexpected CPI for {name}"),
            };
            assert_eq!(name, variant);
            assert_eq!(
                &borsh::to_vec(&data).unwrap()[1..],
                &ix.data[16..],
                "{name}"
            );
        } else {
            assert_eq!(case["event"], false);
            assert_eq!(format!("{decoded:?}").split_once(" {").unwrap().0, name);
        }
        ix.data.push(0);
        assert!(
            MeteoraDbcDecoder.decode_instruction(&ix).is_none(),
            "trailing {name}"
        );
        ix.data.truncate(ix.data.len() - 2);
        assert!(
            MeteoraDbcDecoder.decode_instruction(&ix).is_none(),
            "truncated {name}"
        );
    }
}
