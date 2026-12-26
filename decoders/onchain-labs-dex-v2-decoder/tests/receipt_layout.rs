use carbon_onchain_labs_dex_v2_decoder::receipt::*;
#[test]
fn receipt_layout() {
    let mut e = ANCHOR_EVENT.to_vec();
    e.extend([0x40, 0xc6, 0xcd, 0xe8, 0x26, 0x08, 0x71, 0xe2, 0x96, 2]);
    e.resize(34, 0);
    assert!(Swap::pump_multi_hop(&e).is_some());
    assert!(Swap::decode(&e).is_none());
    e.remove(16);
    assert!(Swap::decode(&e).is_some());
    assert!(Swap::pump_multi_hop(&e).is_none());
    e[0] = 0;
    assert!(Swap::decode(&e).is_none());
    assert!(Accounts::parse(&[1; 11]).is_none());
}
