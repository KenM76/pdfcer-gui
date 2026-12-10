use pdfcer_align::SplitMix64;

#[test]
fn check_values() {
    let mut g = SplitMix64::new(0);
    assert_eq!(g.next_u64(), 0xE220_A839_7B1D_CDAF);
    assert_eq!(g.next_u64(), 0x6E78_9E6A_A1B9_65F4);
    assert_eq!(g.next_u64(), 0x06C4_5D18_8009_454F);
}

#[test]
fn unit_range() {
    let mut g = SplitMix64::new(u64::MAX);
    let draws: Vec<f64> = (0..10_000).map(|_| g.next_unit()).collect();
    assert!(draws.iter().all(|d| (0.0..1.0).contains(d)));
    let mean = draws.iter().sum::<f64>() / 10_000.0;
    assert!((mean - 0.5).abs() < 0.02);
}
