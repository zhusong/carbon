use carbon_pumpfun_decoder::multi_hop::*;
#[test]
fn receipt_layout() {
    assert!(Call::parse(&[0; 18]).is_some());
    assert!(Call::parse(&[0; 17]).is_none());
    assert!(Call::parse(&[0; 19]).is_none());
}
