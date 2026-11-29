//! Use the SPL instruction builder as an independent wire-format oracle.
use {
    carbon_core::instruction::InstructionDecoder,
    carbon_token_2022_decoder::{
        instructions::{transfer_checked_with_fee::TransferCheckedWithFee, Token2022Instruction},
        Token2022Decoder,
    },
    solana_instruction::Instruction,
    solana_pubkey::Pubkey,
    spl_token_2022::extension::transfer_fee::instruction::transfer_checked_with_fee,
};

fn sdk_transfer(amount: u64, decimals: u8, fee: u64) -> Instruction {
    let keys = [1, 2, 3, 4].map(|seed| Pubkey::new_from_array([seed; 32]));
    transfer_checked_with_fee(
        &spl_token_2022::ID,
        &keys[0],
        &keys[1],
        &keys[2],
        &keys[3],
        &[],
        amount,
        decimals,
        fee,
    )
    .unwrap()
}

#[test]
fn dispatch_preserves_the_sdk_amount_decimals_and_fee() {
    for (amount, decimals, fee) in [(1_000_000, 6, 2_500), (u64::MAX, 9, 0)] {
        let instruction = sdk_transfer(amount, decimals, fee);
        let Some(Token2022Instruction::TransferCheckedWithFee { data, .. }) =
            Token2022Decoder.decode_instruction(&instruction)
        else {
            panic!("expected TransferCheckedWithFee");
        };
        assert_eq!(
            (data.amount, data.decimals, data.fee),
            (amount, decimals, fee)
        );
    }
}

#[test]
fn dispatch_rejects_every_truncated_sdk_payload() {
    let instruction = sdk_transfer(1_000_000, 6, 2_500);
    for length in 0..instruction.data.len() {
        let mut truncated = instruction.clone();
        truncated.data.truncate(length);
        assert!(
            Token2022Decoder.decode_instruction(&truncated).is_none(),
            "accepted a truncated {length}-byte transfer"
        );
    }
}

#[test]
fn both_discriminators_must_match_before_reading_the_amount() {
    let instruction = sdk_transfer(1_000_000, 6, 2_500);
    for index in [0, 1] {
        let mut data = instruction.data.clone();
        data[index] ^= 1;
        assert!(TransferCheckedWithFee::decode(&data).is_none());
    }
}
