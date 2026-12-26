use carbon_core::deserialize::ArrangeAccounts;
use solana_instruction::AccountMeta;
use solana_pubkey::Pubkey;
fn roles(n: usize) -> Vec<AccountMeta> {
    (0..n)
        .map(|i| AccountMeta::new(Pubkey::new_from_array([i as u8; 32]), false))
        .collect()
}

use carbon_raydium_amm_v4_decoder::instructions::{Deposit, SwapBaseIn, SwapBaseOut, Withdraw};
#[test]
fn limits_are_untagged_and_not_partial() {
    for limit in [0u64, 1, 256, u64::MAX] {
        let mut d = vec![3];
        d.resize(25, 0);
        assert_eq!(Deposit::decode(&d).unwrap().other_amount_min, None);
        d.extend(limit.to_le_bytes());
        assert_eq!(Deposit::decode(&d).unwrap().other_amount_min, Some(limit));
        d.pop();
        assert!(Deposit::decode(&d).is_none());
        let mut w = vec![4];
        w.resize(9, 0);
        w.extend(limit.to_le_bytes());
        assert!(Withdraw::decode(&w).is_none());
        w.extend(0u64.to_le_bytes());
        let a = Withdraw::decode(&w).unwrap();
        assert_eq!((a.min_coin_amount, a.min_pc_amount), (Some(limit), Some(0)));
    }
    assert!(Deposit::arrange_accounts(&roles(15)).is_none());
    assert!(Withdraw::arrange_accounts(&roles(19)).is_none());
}
#[test]
fn target_orders_is_in_the_middle() {
    for count in [17, 18] {
        let a = roles(count);
        let x = SwapBaseIn::arrange_accounts(&a).unwrap();
        let y = SwapBaseOut::arrange_accounts(&a).unwrap();
        assert_eq!(x.amm_target_orders, (count == 18).then_some(a[4].pubkey));
        assert_eq!(x.amm_target_orders, y.amm_target_orders);
        assert_eq!(x.amm_coin_vault, a[count - 13].pubkey);
        assert_eq!(y.user_source_owner, a.last().unwrap().pubkey);
    }
    assert!(SwapBaseIn::arrange_accounts(&roles(16)).is_none());
    let mut d = vec![9];
    d.resize(16, 0);
    assert!(SwapBaseIn::decode(&d).is_none());
}

#[test]
fn only_full_swap_supports_extra_payload() {
    use carbon_core::instruction::InstructionDecoder;
    use carbon_raydium_amm_v4_decoder::{RaydiumAmmV4Decoder, PROGRAM_ID};
    for tag in [9, 11] {
        let mut ix = solana_instruction::Instruction {
            program_id: PROGRAM_ID,
            accounts: roles(17),
            data: vec![tag; 17],
        };
        assert!(RaydiumAmmV4Decoder.decode_instruction(&ix).is_some());
        ix.data.push(42);
        assert!(RaydiumAmmV4Decoder.decode_instruction(&ix).is_none());
        ix.accounts = roles(18);
        assert!(RaydiumAmmV4Decoder.decode_instruction(&ix).is_some());
    }
}
