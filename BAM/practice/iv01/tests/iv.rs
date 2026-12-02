use iv01::*;

fn atm(kind: OptionKind) -> OptionSpec {
    OptionSpec { kind, spot: 100.0, strike: 100.0, t: 1.0, r: 0.05 }
}

// ---------- Step 1: pricing ----------
#[test]
fn s1_norm_cdf_known_values() {
    assert!((norm_cdf(0.0) - 0.5).abs() < 1e-7);
    assert!((norm_cdf(1.96) - 0.9750021).abs() < 1e-6);
    assert!((norm_cdf(-1.0) - 0.1586553).abs() < 1e-6);
}

#[test]
fn s1_call_price_textbook_value() {
    // S=K=100, T=1, r=5%, sigma=20%  ->  10.4506
    assert!((atm(OptionKind::Call).price(0.2) - 10.4506).abs() < 1e-3);
}

#[test]
fn s1_put_call_parity() {
    let (c, p) = (atm(OptionKind::Call).price(0.3), atm(OptionKind::Put).price(0.3));
    let rhs = 100.0 - 100.0 * (-0.05f64).exp(); // C - P = S - K e^{-rT}
    assert!((c - p - rhs).abs() < 1e-6);
}

#[test]
fn s1_vega_matches_finite_difference() {
    let o = atm(OptionKind::Call);
    let h = 1e-5;
    let fd = (o.price(0.25 + h) - o.price(0.25 - h)) / (2.0 * h);
    assert!((o.vega(0.25) - fd).abs() < 1e-4);
}

// ---------- Step 2: implied vol ----------
#[test]
fn s2_round_trip_many_cases() {
    for kind in [OptionKind::Call, OptionKind::Put] {
        for strike in [60.0, 90.0, 100.0, 110.0, 160.0] {
            for t in [0.05, 0.5, 2.0] {
                for sigma in [0.05, 0.2, 0.8, 2.0] {
                    let o = OptionSpec { kind, spot: 100.0, strike, t, r: 0.03 };
                    let p = o.price(sigma);
                    let (lo, hi) = match kind {
                        OptionKind::Call => ((100.0 - strike * (-0.03 * t).exp()).max(0.0), 100.0),
                        OptionKind::Put => ((strike * (-0.03 * t).exp() - 100.0).max(0.0), strike * (-0.03 * t).exp()),
                    };
                    if p - lo < 1e-6 || hi - p < 1e-6 { continue; } // price carries no vol info
                    let iv = o.implied_vol(p).unwrap_or_else(|e| panic!("{kind:?} K={strike} t={t} s={sigma}: {e}"));
                    assert!((iv - sigma).abs() < 1e-4, "{kind:?} K={strike} t={t}: want {sigma}, got {iv}");
                }
            }
        }
    }
}

#[test]
fn s2_rejects_price_below_intrinsic() {
    // deep ITM call worth at least S - K e^{-rT} ≈ 54.9
    let o = OptionSpec { kind: OptionKind::Call, spot: 100.0, strike: 50.0, t: 1.0, r: 0.05 };
    assert!(matches!(o.implied_vol(40.0), Err(IvError::PriceOutOfBounds { .. })));
}

#[test]
fn s2_rejects_call_above_spot() {
    assert!(matches!(atm(OptionKind::Call).implied_vol(150.0), Err(IvError::PriceOutOfBounds { .. })));
}

#[test]
fn s2_rejects_bad_inputs() {
    let mut o = atm(OptionKind::Call);
    o.t = 0.0;
    assert!(matches!(o.implied_vol(10.0), Err(IvError::InvalidInput(_))));
    assert!(matches!(atm(OptionKind::Call).implied_vol(f64::NAN), Err(IvError::InvalidInput(_))));
}

#[test]
fn s2_errors_have_readable_messages() {
    let e = atm(OptionKind::Call).implied_vol(150.0).unwrap_err();
    let msg = e.to_string(); // needs impl Display
    assert!(!msg.is_empty());
    let _boxed: Box<dyn std::error::Error> = Box::new(e); // needs impl Error
}

// ---------- Step 3: parsing ----------
#[test]
fn s3_parse_line_ok() {
    let (o, px) = parse_line("P 100 105 0.5 0.01 7.25").unwrap();
    assert_eq!(o.kind, OptionKind::Put);
    assert_eq!((o.spot, o.strike, o.t, o.r, px), (100.0, 105.0, 0.5, 0.01, 7.25));
}

#[test]
fn s3_parse_line_errors() {
    assert!(parse_line("X 1 2 3 4 5").is_err());
    assert!(parse_line("C 1 2 3").is_err());
    assert!(parse_line("C 1 2 abc 4 5").is_err());
}
