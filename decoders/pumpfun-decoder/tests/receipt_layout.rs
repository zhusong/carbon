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

#[test]
fn split_direction_length_and_selector_are_not_advisory() {
    let mut data = SELECTOR.to_vec();
    data.extend(71u64.to_le_bytes());
    data.extend(2u32.to_le_bytes());
    data.extend([1, 0]);
    let leg = TaggedInput::decode(&data).unwrap();
    assert_eq!((leg.input, leg.directions), (71, &[1, 0][..]));
    for n in 0..data.len() {
        assert!(TaggedInput::decode(&data[..n]).is_none());
    }
    data.push(0);
    assert!(TaggedInput::decode(&data).is_none());
    data.pop();
    data[21] = 3;
    assert!(TaggedInput::decode(&data).is_none());
    data[21] = 0;
    data[0] ^= 1;
    assert!(TaggedInput::decode(&data).is_none());
    assert_eq!(input_prefix(&data), None);
}

#[test]
fn distribution_requires_paired_accounts_and_exact_variant() {
    use carbon_pumpfun_decoder::fee_receipt::DistributionAccounts;
    // Slot 484455618, outer 6.
    let mut data = [255, 203, 19, 79, 244, 68, 8, 159, 1];
    let keys = [0, 13, 6, 15, 8, 10, 18, 14, 5, 11, 22, 17, 0, 1];
    let p = DistributionAccounts::decode(&data, &keys).unwrap();
    assert_eq!(
        (
            p.payer,
            p.base,
            p.curve,
            p.sharing_config,
            p.vault,
            p.source,
            p.mint,
            p.token
        ),
        (0, 13, 6, 15, 8, 5, 11, 22)
    );
    assert_eq!((p.owners, p.destinations), (&[0][..], &[1][..]));
    let two = [0, 13, 6, 15, 8, 10, 18, 14, 5, 11, 22, 17, 0, 2, 1, 3];
    let p = DistributionAccounts::decode(&data, &two).unwrap();
    assert_eq!((p.owners, p.destinations), (&[0, 2][..], &[1, 3][..]));
    for len in [11, 12, 13, 15, 17, 18] {
        assert!(DistributionAccounts::decode(&data, &vec![0; len]).is_none());
    }
    assert!(DistributionAccounts::decode(&data[..8], &keys).is_none());
    assert!(DistributionAccounts::decode(&[&data[..], &[0]].concat(), &keys).is_none());
    data[8] = 0;
    assert!(DistributionAccounts::decode(&data, &keys).is_none());
}

#[test]
fn native_buyback_rejects_event_bodies_and_wrong_roles_count() {
    // Slot 461625111, group 2, CPI ordinals 12 and 15.
    let keys = [
        23, 25, 27, 0, 0, 7, 11, 12, 19, 20, 14, 29, 15, 26, 18, 10, 13, 9,
    ];
    let c = Call::parse(&keys).unwrap();
    assert_eq!(&c.header.ordered()[..], &keys[..13]);
    assert_eq!(
        (c.header.source, c.header.destination, c.header.buyback),
        (7, 11, 12)
    );
    let accounts = [29, 10, 12];
    let mut data = vec![228, 69, 165, 46, 81, 203, 154, 29];
    let b = NativeBuyback::decode(&data, &accounts).unwrap();
    assert_eq!((b.authority, b.curve, b.recipient), (29, 10, 12));
    assert!(NativeBuyback::decode(&data, &accounts[..2]).is_none());
    assert!(NativeBuyback::decode(&data, &[0; 4]).is_none());
    assert!(NativeBuyback::decode(&data[..7], &accounts).is_none());
    data.push(0);
    assert!(NativeBuyback::decode(&data, &accounts).is_none());
    data.pop();
    data[0] ^= 1;
    assert!(NativeBuyback::decode(&data, &accounts).is_none());
    assert!(is_call(&SELECTOR));
    assert_eq!(input_prefix(&SELECTOR), None);
    assert!(!is_call(&SELECTOR[..7]));
}

#[test]
fn create_v2_quote_references_exclude_all_fixed_roles() {
    use carbon_pumpfun_decoder::instructions::create_v2::CreateV2;
    let mut data = vec![214, 144, 76, 236, 95, 139, 49, 180];
    data.resize(8 + 3 * 4 + 32 + 2, 0);
    let create = CreateV2::decode(&data).unwrap();
    let keys: Vec<u8> = (0..22).collect();
    assert_eq!(create.before_quote_curves(&keys), Some(&keys[..20]));
    assert!(create.before_quote_curves(&keys[..19]).is_none());
}
