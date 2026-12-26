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

#[test]
fn creator_relay_is_exact() {
    use carbon_pump_swap_decoder::sweep::CreatorRelay;
    // Slot 484455618, outer 5, pump-creator-distribution.
    let data = [1, 33, 78, 185, 33, 67, 44, 92];
    let keys = [0, 11, 22, 10, 17, 15, 2, 3, 8, 5, 20, 21];
    let r = CreatorRelay::decode(&data, &keys).unwrap();
    assert_eq!(
        (
            r.payer,
            r.mint,
            r.token,
            r.system,
            r.associated,
            r.sharing_config
        ),
        (0, 11, 22, 10, 17, 15)
    );
    assert_eq!(
        (
            r.authority,
            r.source,
            r.recipient,
            r.destination,
            r.event_authority,
            r.program
        ),
        (2, 3, 8, 5, 20, 21)
    );
    assert!(CreatorRelay::decode(&data[..7], &keys).is_none());
    assert!(CreatorRelay::decode(&[0; 8], &keys).is_none());
    assert!(CreatorRelay::decode(&[&data[..], &[0]].concat(), &keys).is_none());
    assert!(CreatorRelay::decode(&data, &keys[..11]).is_none());
    assert!(CreatorRelay::decode(&data, &[0; 13]).is_none());
}

#[test]
fn route_accounts_bind_the_bridge_quote_vault() {
    // Slot 461625111, group 2, CPI ordinal 11.
    let keys = [
        0, 7, 8, 27, 24, 4, 12, 19, 20, 14, 31, 22, 15, 23, 25, 29, 26, 18, 10, 13, 9, 30, 26, 2,
        1, 11,
    ]
    .map(|i| solana_pubkey::Pubkey::new_from_array([i; 32]));
    let r = RouteAccounts::parse(&keys).unwrap();
    assert_eq!(
        (r.user, r.buyback, r.curve_event_authority),
        (keys[0], keys[6], keys[15])
    );
    let bridge = Hop::from(r.legs[1]);
    assert_eq!((bridge.pool, bridge.quote_vault), (keys[23], keys[25]));
    assert!(RouteAccounts::parse(&keys[..25]).is_none());
    assert!(RouteAccounts::parse(&keys[..16]).is_none());
}
