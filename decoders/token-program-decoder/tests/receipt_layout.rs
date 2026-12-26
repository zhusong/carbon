use carbon_token_program_decoder::receipt::*;
#[test]
fn receipt_layout() {
    let d = [12, 1, 0, 0, 0, 0, 0, 0, 0, 6];
    let p = Payment::checked_single(&d, &[1, 4, 2, 3]).unwrap();
    assert_eq!(p.checked, Some((4, 6)));
    assert_eq!(p.amount, 1);
    assert!(Payment::single(&d, &[1, 4, 2, 3, 0]).is_none());
    assert!(Payment::decode(&d[..9], &[1, 4, 2, 3]).is_none());
    assert!(Payment::single(&[3, 1, 0, 0, 0, 0, 0, 0, 0], &[1, 2, 3]).is_some());
}
#[test]
fn issuance() {
    for opcode in [0, 20] {
        let mut data = [0; 35];
        data[0] = opcode;
        data[1] = 6;
        assert_eq!(MintInitialization::decode(&data, &[8]).unwrap().decimals, 6);
        assert!(MintInitialization::decode(&data[..34], &[8]).is_none());
    }
    let data = [14, 7, 0, 0, 0, 0, 0, 0, 0, 6];
    let t = MintIssue::decode(&data, &[4, 8, 9]).unwrap();
    assert_eq!((t.amount, t.decimals, t.authority), (7, Some(6), 9));
    assert!(MintIssue::decode(&data, &[4, 8]).is_none());
}

#[test]
fn account_owner_uses_the_instruction_version() {
    use carbon_token_program_decoder::receipt::*;
    let mut data = vec![18];
    assert_eq!(lifecycle(&data), Some(Lifecycle::Initialize));
    assert!(Initialization::decode(&data, &[5, 32, 0]).is_none());
    data.resize(33, 1);
    let init = Initialization::decode(&data, &[5, 32, 0]).unwrap();
    assert_eq!((init.account, init.mint, init.remaining), (5, 32, 1));
    assert!(matches!(init.owner,AccountOwner::Address(key) if key.to_bytes()==[1;32]));
    data[0] = 16;
    assert!(Initialization::decode(&data, &[5, 32]).is_none());
    assert_eq!(
        Initialization::decode(&data, &[5, 32, 3])
            .unwrap()
            .remaining,
        0
    );
    assert_eq!(
        Initialization::decode(&[1], &[5, 32, 9, 1]).unwrap().owner,
        AccountOwner::Index(9)
    );
    assert_eq!(lifecycle(&[6, 2]), Some(Lifecycle::ChangeOwner));
    assert_eq!(lifecycle(&[6, 3]), None);
    assert_eq!(lifecycle(&[9, 1]), Some(Lifecycle::Close));
    assert!(is_checked_burn(&[15]));
    assert!(is_burn(&[8]));
}

#[test]
fn native_close_and_sync_require_exact_accounts() {
    assert_eq!(sync_native_account(&[17], &[12]), Some(12));
    assert_eq!(sync_native_account(&[17], &[12, 0]), None);
    assert_eq!(sync_native_account(&[17, 0], &[12]), None);
    assert_eq!(single_close_authority(&[9], &[12, 3, 4]), Some(4));
    assert_eq!(single_close_authority(&[9], &[12, 3]), None);
    assert_eq!(single_close_authority(&[9], &[12, 3, 4, 5]), None);
    assert_eq!(single_close_authority(&[9, 0], &[12, 3, 4]), None);
}
