use carbon_pumpfun_decoder::multi_hop::*;
#[test]
fn receipt_layout() {
    assert!(Call::parse(&[0; 18]).is_some());
    assert!(Call::parse(&[0; 17]).is_none());
    assert!(Call::parse(&[0; 19]).is_none());
}
#[test]
fn bounded_fees() {
    use carbon_pumpfun_decoder::fee_receipt::*;
    let mut e = vec![165, 55, 129, 112, 4, 179, 202, 40];
    e.resize(222, 0);
    e[144] = 1;
    assert_eq!(distribution(&e).unwrap().0.shareholders.len(), 1);
    e[144] = 255;
    assert!(distribution(&e).is_none());
    e.resize(256, 0);
    e[144] = 2;
    assert_eq!(distribution(&e).unwrap().0.shareholders.len(), 2);
    e.push(0);
    assert!(distribution(&e).is_none());
    let mut c = vec![122, 2, 127, 1, 14, 191, 12, 175];
    c.resize(88, 0);
    assert!(collection(&c).is_some());
    c.pop();
    assert!(collection(&c).is_none());
}
