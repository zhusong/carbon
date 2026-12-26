use carbon_jupiter_swap_decoder::receipt::*;
#[test]
fn receipt_layout() {
    let mut data = ROUTE_V2.to_vec();
    data.resize(30, 0);
    data.extend(4u32.to_le_bytes());
    for (tag, n) in [(75, 4), (194, 1), (40, 0), (108, 0)] {
        data.push(tag);
        data.resize(data.len() + n, 0);
        data.extend([1, 0, 1, 2]);
    }
    assert_eq!(
        Route::decode(&data).unwrap().steps[1].venue,
        Venue::PumpSwapSellV4
    );
    for i in 0..data.len() {
        assert!(Route::decode(&data[..i]).is_err());
    }
    for (pos, v) in [(30, 255), (34, 255), (35, 1), (44, 1)] {
        let mut bad = data.clone();
        bad[pos] = v;
        assert!(Route::decode(&bad).is_err());
    }
    data.push(0);
    assert!(Route::decode(&data).is_err());
    let mut e = vec![
        228, 69, 165, 46, 81, 203, 154, 29, 152, 47, 78, 235, 192, 96, 110, 106, 1, 0, 0, 0,
    ];
    e.resize(132, 0);
    assert!(swaps(&e, 1).is_some());
    assert!(swaps(&e[..100], 1).is_none());
    assert!(swaps(&e, 2).is_none());
    assert!(swaps(&e, usize::MAX).is_none());
}
