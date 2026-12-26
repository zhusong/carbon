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

#[test]
fn allocation_and_assignment_are_exact() {
    use carbon_system_program_decoder::receipt as wire;
    let mut data = 8u32.to_le_bytes().to_vec();
    data.extend(170u64.to_le_bytes());
    assert_eq!(wire::allocate(&data), Some(170));
    assert_eq!(wire::funding_prefix(&data), None);
    data.push(0);
    assert_eq!(wire::allocate(&data), None);
    data[0] = 0;
    assert_eq!(wire::funding_prefix(&data), Some(170));
    assert!(wire::create(&data).is_none());
    data[0] = 2;
    assert_eq!(wire::funding_prefix(&data), Some(170));
    assert!(wire::payment(&data).is_none());
    data[0] = 1;
    data.resize(36, 0);
    assert!(wire::assign(&data).is_some());
    data.pop();
    assert!(wire::assign(&data).is_none());
}

#[test]
fn native_curve_funding_requires_two_accounts() {
    let mut data = 2u32.to_le_bytes().to_vec();
    data.extend(879180u64.to_le_bytes());
    let p = Payment::decode(&data, &[0, 10]).unwrap();
    assert_eq!((p.source, p.destination, p.amount), (0, 10, 879180));
    assert!(Payment::decode(&data, &[0]).is_none());
    assert!(Payment::decode(&data, &[0, 10, 12]).is_none());
    data.push(0);
    assert!(Payment::decode(&data, &[0, 10]).is_none());
}
