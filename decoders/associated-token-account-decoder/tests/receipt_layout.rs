use carbon_associated_token_account_decoder::receipt::*;
#[test]
fn receipt_layout() {
    for d in [&[][..], &[0], &[1]] {
        assert_eq!(Creation::decode(d, &[0, 1, 2, 3]).unwrap().mint, 3);
    }
    assert!(Creation::decode(&[2], &[0; 6]).is_none());
    assert!(Creation::decode(&[0], &[0; 3]).is_none());
}

#[test]
fn idempotent_creation_needs_both_programs() {
    let keys = [0, 1, 2, 3, 4, 5, 6];
    let a = IdempotentCreation::decode(&[1], &keys).unwrap();
    assert_eq!(
        (a.account, a.owner, a.mint, a.system, a.token),
        (1, 2, 3, 4, 5)
    );
    assert!(IdempotentCreation::decode(&[1], &keys[..6]).is_some());
    assert!(IdempotentCreation::decode(&[1], &keys[..5]).is_none());
    assert!(IdempotentCreation::decode(&[0], &keys).is_none());
    assert!(IdempotentCreation::decode(&[1, 0], &keys).is_none());
}
