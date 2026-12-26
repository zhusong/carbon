use carbon_token_program_decoder::instructions::{
    lifecycle::{Lifecycle, Owner},
    Batch, Transfer,
};
#[test]
fn batch_boundaries_and_single_authority_are_strict() {
    let data = [255, 1, 1, 9, 3, 9, 3, 1, 0, 0, 0, 0, 0, 0, 0];
    let items = Batch::decode(&data).unwrap().data;
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].number_of_accounts, 1);
    let mut n = 0;
    Batch::visit_movements(&data, &[5, 3, 2, 1], 6, |a, d| {
        let (ix, s, t, u) = Transfer::decode_single(d, a)?;
        assert_eq!((ix.amount, s, t, u), (1, 3, 2, 1));
        n += 1;
        Some(())
    })
    .unwrap();
    assert_eq!(n, 1);
    for bad in [&[255, 1, 1, 255][..], &[255, 1, 0], &data[..14]] {
        assert!(Batch::decode(bad).is_none());
    }
    for bad in [&[5, 3, 2][..], &[5, 3, 2, 1, 0], &[6, 3, 2, 1]] {
        assert!(Batch::visit_movements(&data, bad, 6, |_, _| Some(())).is_none());
    }
    assert!(Transfer::decode_single(&data[6..], &[0, 1, 2, 3]).is_none());
}
#[test]
fn lifecycle_resolves_compiled_and_embedded_owners() {
    assert!(matches!(
        Lifecycle::decode(&[1], &[7, 1, 2]),
        Some(Lifecycle::Initialized {
            account: 7,
            mint: 1,
            owner: Owner::Index(2)
        })
    ));
    for tag in [16, 18] {
        let mut data = [7; 33];
        data[0] = tag;
        assert!(
            matches!(Lifecycle::decode(&data,&[7,1]),Some(Lifecycle::Initialized{owner:Owner::Address(a),..}) if a.to_bytes()==[7;32])
        );
        assert!(Lifecycle::decode(&data[..32], &[7, 1]).is_none());
    }
    assert!(matches!(
        Lifecycle::decode(&[9], &[7]),
        Some(Lifecycle::Closed { account: 7 })
    ));
}
