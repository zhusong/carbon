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
