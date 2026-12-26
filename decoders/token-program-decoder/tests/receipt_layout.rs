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
