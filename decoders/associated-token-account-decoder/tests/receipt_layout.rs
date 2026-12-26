use carbon_associated_token_account_decoder::receipt::*;
#[test]
fn receipt_layout() {
    for d in [&[][..], &[0], &[1]] {
        assert_eq!(Creation::decode(d, &[0, 1, 2, 3]).unwrap().mint, 3);
    }
    assert!(Creation::decode(&[2], &[0; 6]).is_none());
    assert!(Creation::decode(&[0], &[0; 3]).is_none());
}
