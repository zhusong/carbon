use carbon_pump_swap_decoder::multi_hop::*;
#[test]
fn receipt_layout() {
    use carbon_pump_swap_decoder::sweep::Event;
    let mut d = SELECTOR.to_vec();
    d.resize(24, 0);
    let keys = [solana_pubkey::Pubkey::default(); 21];
    assert_eq!(Route::decode(&d, &keys).unwrap().hops.len(), 1);
    assert!(Route::decode(&d, &keys[..20]).is_none());
    d.push(0);
    assert!(Route::decode(&d, &keys).is_none());
    let mut e = vec![
        228, 69, 165, 46, 81, 203, 154, 29, 130, 164, 36, 97, 228, 130, 135, 165,
    ];
    e.resize(193, 0);
    assert!(Event::decode_cpi(&e).is_some());
    e[192] = 2;
    assert!(Event::decode_cpi(&e).is_none());
    e[192] = 1;
    e.push(0);
    assert!(Event::decode_cpi(&e).is_none());
}
