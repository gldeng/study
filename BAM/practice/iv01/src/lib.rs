//! Lesson 0001 — Implied volatility in idiomatic Rust.
//! Work top to bottom. Run `cargo test s1` after Step 1, `cargo test s2` after Step 2, etc.
//! No external crates: assume HackerRank gives you std only.
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OptionKind {
    Call,
    Put,
}

#[derive(Debug, Clone, Copy)]
pub struct OptionSpec {
    pub kind: OptionKind,
    pub spot: f64,
    pub strike: f64,
    pub t: f64, // years to expiry
    pub r: f64, // continuously compounded risk-free rate
}

#[derive(Debug, Clone, PartialEq)]
pub enum IvError {
    InvalidInput(&'static str),
    PriceOutOfBounds { price: f64, lower: f64, upper: f64 },
    NoConvergence { iterations: usize },
}

impl fmt::Display for IvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // TODO (Step 2): match on self, write!(f, ...) a human-readable message per variant
        todo!()
    }
}

impl std::error::Error for IvError {}

// ---------------- Step 1: pricing ----------------

/// Standard normal pdf: e^{-x²/2} / √(2π)
pub fn norm_pdf(x: f64) -> f64 {
    (-0.5 * x * x).exp() / (2.0 * std::f64::consts::PI).sqrt()
}

fn erf(x: f64) -> f64 {
    // Abramowitz & Stegun 7.1.26
    // let t = 1.0 / (1.0 + 0.5 * x.abs());
    // let tau = t * (-x * x
    //     - 1.26551223
    //     + t * (1.00002368
    //         + t * (0.37409196
    //             + t * (0.09678418
    //                 + t * (-0.18628806
    //                     + t * (0.27886807
    //                         + t * (-1.13520398
    //                             + t * (1.48851587
    //                                 + t * (-0.82215223 + t * 0.17087277)))))))))
    // .exp();
    // if x >= 0.0 {
    //     1.0 - tau
    // } else {
    //     tau - 1.0
    // }
    let sign = if x.is_sign_positive() { 1.0 } else { -1.0 };
    let x = x.abs();
    let t = 1.0 / (1.0 + 0.3275911 * x);
    sign * (1.0 - t
        * (0.254829592
            + t * (-0.284496736 + t * (1.421413741 + t * (-1.453152027 + t * 1.061405429))))
        * (-x * x).exp())
}

/// Standard normal cdf. std has no erf — implement Abramowitz & Stegun 7.1.26
/// (see the lesson) and use N(x) = ½(1 + erf(x/√2)).
pub fn norm_cdf(x: f64) -> f64 {
    0.5 * (1.0 + erf(x / 2.0f64.sqrt()))
}

impl OptionSpec {
    /// Black–Scholes price for volatility `sigma`.
    pub fn price(&self, sigma: f64) -> f64 {
        todo!()
    }

    /// ∂price/∂σ (same for calls and puts).
    pub fn vega(&self, sigma: f64) -> f64 {
        todo!()
    }

    // ---------------- Step 2: implied vol ----------------

    /// Find sigma such that price(sigma) == market_price.
    /// Validate inputs, check no-arbitrage bounds, then Newton with a bisection fallback.
    pub fn implied_vol(&self, market_price: f64) -> Result<f64, IvError> {
        todo!()
    }
}

// ---------------- Step 3: parsing ----------------

/// "C 100 100 1 0.05 10.4506" -> (spec, market_price).  Fields: kind spot strike t r price
pub fn parse_line(line: &str) -> Result<(OptionSpec, f64), String> {
    todo!()
}
