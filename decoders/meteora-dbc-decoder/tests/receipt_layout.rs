use carbon_meteora_dbc_decoder::handoff::{Handoff, Launch};
#[test]
fn physical_roles() {
    let keys: Vec<u8> = (0..16).collect();
    let d = [140, 85, 215, 176, 102, 54, 104, 79];
    let l = Launch::parse(&d, &keys).unwrap();
    assert_eq!((l.mint, l.pool, l.payer), (3, 5, 10));
    assert!(Launch::parse(&d, &keys[..15]).is_none());
    let mut c = vec![20, 7, 169, 33, 58, 147, 166, 33];
    let h = Handoff::parse(&c, &keys[..6]).unwrap();
    assert_eq!((h.from, h.to), (2, 3));
    assert!(Handoff::parse(&c, &keys[..7]).is_none());
    c.push(0);
    assert!(Handoff::parse(&c, &keys[..6]).is_none());
}
