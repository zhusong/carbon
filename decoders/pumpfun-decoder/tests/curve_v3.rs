use carbon_core::instruction::InstructionDecoder;
use carbon_pumpfun_decoder::{instructions::*, PumpfunDecoder, PROGRAM_ID};
use solana_instruction::{AccountMeta, Instruction};
use solana_pubkey::Pubkey;

fn input(selector: [u8; 8]) -> Instruction {
    let mut data = selector.to_vec();
    data.extend(42u64.to_le_bytes());
    data.extend(93u64.to_le_bytes());
    Instruction {
        program_id: PROGRAM_ID,
        data,
        accounts: (0..17)
            .map(|n| AccountMeta::new(Pubkey::new_from_array([n; 32]), n == 8))
            .collect(),
    }
}

#[test]
fn v3_legacy_and_explicit_flags_keep_the_exact_roles() {
    for flag in [None, Some(0), Some(1)] {
        for selector in [
            [7, 5, 29, 196, 245, 23, 101, 80],
            [225, 247, 80, 30, 213, 179, 132, 136],
        ] {
            let mut ix = input(selector);
            ix.data.extend(flag);
            ix.accounts.push(AccountMeta::new(Pubkey::default(), false));
            let (accounts, a, b, partial) = match PumpfunDecoder.decode_instruction(&ix).unwrap() {
                PumpfunInstruction::BuyV3 { accounts, data, .. }
                    if selector == BuyV3::DISCRIMINATOR =>
                {
                    (accounts, data.amount, data.max_sol_cost, data.partial_fill)
                }
                PumpfunInstruction::BuyExactQuoteInV3 { accounts, data, .. }
                    if selector == BuyExactQuoteInV3::DISCRIMINATOR =>
                {
                    (
                        accounts,
                        data.spendable_quote_in,
                        data.min_tokens_out,
                        data.partial_fill,
                    )
                }
                _ => panic!("unexpected decoder"),
            };
            assert_eq!((a, b, partial.0), (42, 93, flag == Some(1)));
            let ordered = [
                accounts.global,
                accounts.base_mint,
                accounts.quote_mint,
                accounts.base_token_program,
                accounts.quote_token_program,
                accounts.bonding_curve,
                accounts.associated_base_bonding_curve,
                accounts.associated_quote_bonding_curve,
                accounts.user,
                accounts.associated_base_user,
                accounts.associated_quote_user,
                accounts.user_volume_accumulator,
                accounts.fee_config,
                accounts.buyback_fee_recipient,
                accounts.system_program,
                accounts.event_authority,
                accounts.program,
            ];
            for (n, key) in ordered.iter().enumerate() {
                assert_eq!(*key, ix.accounts[n].pubkey);
            }
            assert_eq!(accounts.remaining, ix.accounts[17..]);
        }
    }
    let ix = input([28, 146, 222, 119, 38, 196, 105, 213]);
    let Some(PumpfunInstruction::SellV3 { data, accounts, .. }) =
        PumpfunDecoder.decode_instruction(&ix)
    else {
        panic!()
    };
    assert_eq!((data.amount, data.min_sol_output), (42, 93));
    assert_eq!(accounts.bonding_curve, ix.accounts[5].pubkey);
}

#[test]
fn rejects_truncated_arguments_missing_accounts_and_invalid_flags() {
    for selector in [
        BuyV3::DISCRIMINATOR,
        BuyExactQuoteInV3::DISCRIMINATOR,
        SellV3::DISCRIMINATOR,
    ] {
        let mut ix = input(selector);
        ix.data.push(2);
        assert!(PumpfunDecoder.decode_instruction(&ix).is_none());
        ix.data.truncate(23);
        assert!(PumpfunDecoder.decode_instruction(&ix).is_none());
        ix = input(selector);
        ix.accounts.pop();
        assert!(PumpfunDecoder.decode_instruction(&ix).is_none());
        ix = input(selector);
        ix.program_id = Pubkey::default();
        assert!(PumpfunDecoder.decode_instruction(&ix).is_none());
    }
}

#[test]
fn explicit_quote_and_settlement_groups_must_be_complete() {
    use carbon_pumpfun_decoder::events::trade_event::TradeEventEvent;
    let mut data = vec![
        228, 69, 165, 46, 81, 203, 154, 29, 189, 219, 127, 211, 78, 230, 97, 238,
    ];
    // Empty ix name and shareholder list, then an explicit SPL quote.
    data.resize(16 + 255 + 32 + 4, 0);
    data.extend([7; 32]);
    for n in 1u64..=8 {
        data.extend(n.to_le_bytes());
    }
    let (event, tail) = TradeEventEvent::decode_settlement(&data).unwrap();
    assert_eq!(event.quote_mint, Pubkey::new_from_array([7; 32]));
    assert_eq!(
        (
            event.quote_amount,
            tail.holder_rewards_bps,
            tail.holder_rewards,
            tail.creator_fee_unclaimed,
            tail.quote_transfer_fee,
            tail.block0_fee
        ),
        (1, 4, 5, 6, 7, 8)
    );
    for cut in [1, 9, 17, 25, 33, 41] {
        assert!(TradeEventEvent::decode_settlement(&data[..data.len() - cut]).is_none());
    }
}

#[test]
fn padded_v3_calls_are_selector_specific() {
    for (selector, suffix, valid) in [
        (SellV3::DISCRIMINATOR, &[0][..], true),
        (SellV3::DISCRIMINATOR, &[1], false),
        (SellV3::DISCRIMINATOR, &[0, 0], false),
        (BuyExactQuoteInV3::DISCRIMINATOR, &[1, 1], true),
        (BuyExactQuoteInV3::DISCRIMINATOR, &[1, 0], false),
        (BuyV3::DISCRIMINATOR, &[1, 1], false),
    ] {
        let mut ix = input(selector);
        ix.data.extend_from_slice(suffix);
        assert_eq!(PumpfunDecoder.decode_instruction(&ix).is_some(), valid);
    }
}
