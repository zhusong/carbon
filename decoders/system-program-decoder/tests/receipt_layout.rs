use carbon_system_program_decoder::receipt::*;
#[test]
fn receipt_layout() {
    let mut d = [0; 12];
    d[0] = 2;
    d[4] = 8;
    assert_eq!(payment(&d), Some(8));
    assert!(payment(&d[..11]).is_none());
    assert!(create(&[0; 52]).is_some());
}
