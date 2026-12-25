use carbon_pumpfun_decoder::events::create_event::CreateEventEvent;
#[test]
fn create_legacy_cashback_and_explicit_zero() {
    let mut d = vec![27, 114, 169, 77, 222, 235, 99, 118];
    d.resize(8 + 12 + 128 + 8 + 32 + 32 + 1, 0);
    let old = CreateEventEvent::decode(&d).unwrap();
    assert_eq!(old.cashback_setting(), None);
    d.push(0);
    assert_eq!(
        CreateEventEvent::decode(&d).unwrap().cashback_setting(),
        Some(false)
    );
    d.push(0);
    assert!(CreateEventEvent::decode(&d).is_none());
    d.extend([0; 39]);
    assert_eq!(
        CreateEventEvent::decode(&d).unwrap().effective_quote_mint(),
        old.quote_mint
    );
    d.truncate(d.len() - 41);
    d.push(2);
    assert!(CreateEventEvent::decode(&d).is_none());
}
