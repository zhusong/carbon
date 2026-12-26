use carbon_meteora_dlmm_decoder::instructions::swap2::{Settlement, Swap2};
#[test]
fn plain_leg() {
    let mut d = vec![65, 75, 63, 76, 235, 91, 91, 136];
    d.resize(28, 0);
    assert!(Swap2::plain(&d).is_some());
    d[24] = 255;
    assert!(Swap2::plain(&d).is_none());
    assert!(Settlement::parse(&[0; 15]).is_none());
}
