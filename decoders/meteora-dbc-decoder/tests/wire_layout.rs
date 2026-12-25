use carbon_core::deserialize::ArrangeAccounts;
use solana_instruction::AccountMeta;
use solana_pubkey::Pubkey;
fn roles(n: usize) -> Vec<AccountMeta> {
    (0..n)
        .map(|i| AccountMeta::new(Pubkey::new_from_array([i as u8; 32]), false))
        .collect()
}
use carbon_meteora_dbc_decoder::{instructions::*, PROGRAM_ID};

#[test]
fn referral_and_event_trailer_do_not_shift() {
    let base = 12;
    macro_rules! check {
        ($ty:ty) => {{
            let mut a = roles(base + 2);
            assert!(<$ty>::arrange_accounts(&a).is_none());
            a[base + 1].pubkey = PROGRAM_ID;
            let c = <$ty>::arrange_accounts(&a).unwrap();
            assert_eq!(c.referral_token_account, None);
            assert_eq!(c.event_authority, a[base].pubkey);
            let r = AccountMeta::new(Pubkey::default(), false);
            a.insert(base, r.clone());
            let full = <$ty>::arrange_accounts(&a).unwrap();
            assert_eq!(full.referral_token_account, Some(r.pubkey));
            assert_eq!(full.payer, c.payer);
            assert_eq!(full.event_authority, c.event_authority);
            assert!(<$ty>::arrange_accounts(&a[..base + 1]).is_none());
        }};
    }
    check!(Swap);
    check!(Swap2);
    check!(Swap2WithTransferHook);
}
