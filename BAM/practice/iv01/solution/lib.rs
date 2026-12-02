//! REFERENCE SOLUTION — don't open until you've tried for 25 minutes.
//! To check it: cp solution/lib.rs src/lib.rs && cargo test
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
        match self {
            IvError::InvalidInput(why) => write!(f, "invalid input: {why}"),
            IvError::PriceOutOfBounds { price, lower, upper } => {
                write!(f, "price {price} outside no-arbitrage bounds [{lower}, {upper}]")
            }
            IvError::NoConvergence { iterations } => {
                write!(f, "no convergence after {iterations} iterations")
            }
        }
    }
}

impl std::error::Error for IvError {}

/// Standard normal pdf.
pub fn norm_pdf(x: f64) -> f64 {
    (-0.5 * x * x).exp() / (2.0 * std::f64::consts::PI).sqrt()
}

/// Standard normal cdf via erf (Abramowitz & Stegun 7.1.26, |error| < 1.5e-7).
pub fn norm_cdf(x: f64) -> f64 {
    0.5 * (1.0 + erf(x / std::f64::consts::SQRT_2))
}

fn erf(x: f64) -> f64 {
    let sign = if x < 0.0 { -1.0 } else { 1.0 };
    let x = x.abs();
    let t = 1.0 / (1.0 + 0.3275911 * x);
    let poly = t
        * (0.254829592
            + t * (-0.284496736 + t * (1.421413741 + t * (-1.453152027 + t * 1.061405429))));
    sign * (1.0 - poly * (-x * x).exp())
}

impl OptionSpec {
    fn d1_d2(&self, sigma: f64) -> (f64, f64) {
        let sqrt_t = self.t.sqrt();
        let d1 = ((self.spot / self.strike).ln() + (self.r + 0.5 * sigma * sigma) * self.t)
            / (sigma * sqrt_t);
        (d1, d1 - sigma * sqrt_t)
    }

    /// Black–Scholes price for volatility `sigma`.
    pub fn price(&self, sigma: f64) -> f64 {
        let (d1, d2) = self.d1_d2(sigma);
        let df = (-self.r * self.t).exp();
        match self.kind {
            OptionKind::Call => self.spot * norm_cdf(d1) - self.strike * df * norm_cdf(d2),
            OptionKind::Put => self.strike * df * norm_cdf(-d2) - self.spot * norm_cdf(-d1),
        }
    }

    /// dPrice/dSigma — identical for calls and puts.
    pub fn vega(&self, sigma: f64) -> f64 {
        let (d1, _) = self.d1_d2(sigma);
        self.spot * norm_pdf(d1) * self.t.sqrt()
    }

    /// No-arbitrage bounds on the price.
    fn bounds(&self) -> (f64, f64) {
        let df_k = self.strike * (-self.r * self.t).exp();
        match self.kind {
            OptionKind::Call => ((self.spot - df_k).max(0.0), self.spot),
            OptionKind::Put => ((df_k - self.spot).max(0.0), df_k),
        }
    }

    /// Implied volatility: Newton–Raphson, falling back to bisection
    /// whenever a Newton step would leave the current bracket.
    pub fn implied_vol(&self, market_price: f64) -> Result<f64, IvError> {
        if !(self.spot > 0.0 && self.strike > 0.0 && self.t > 0.0) {
            return Err(IvError::InvalidInput("spot, strike and t must be > 0"));
        }
        if !market_price.is_finite() {
            return Err(IvError::InvalidInput("price must be finite"));
        }
        let (lower, upper) = self.bounds();
        if market_price <= lower || market_price >= upper {
            return Err(IvError::PriceOutOfBounds { price: market_price, lower, upper });
        }

        const TOL: f64 = 1e-8;
        const MAX_ITER: usize = 100;
        let (mut lo, mut hi) = (1e-6_f64, 5.0_f64);
        let mut sigma = 0.2;

        for _ in 0..MAX_ITER {
            let diff = self.price(sigma) - market_price;
            if diff.abs() < TOL {
                return Ok(sigma);
            }
            // price is increasing in sigma, so shrink the bracket
            if diff > 0.0 { hi = sigma } else { lo = sigma }

            let v = self.vega(sigma);
            let newton = sigma - diff / v;
            sigma = if v > 1e-12 && newton > lo && newton < hi {
                newton
            } else {
                0.5 * (lo + hi)
            };
        }
        Err(IvError::NoConvergence { iterations: MAX_ITER })
    }
}

/// HackerRank-style line parser: "C 100 100 1 0.05 10.4506"
/// -> kind spot strike t r price
pub fn parse_line(line: &str) -> Result<(OptionSpec, f64), String> {
    let parts: Vec<&str> = line.split_whitespace().collect();
    if parts.len() != 6 {
        return Err(format!("expected 6 fields, got {}", parts.len()));
    }
    let kind = match parts[0] {
        "C" => OptionKind::Call,
        "P" => OptionKind::Put,
        other => return Err(format!("unknown kind {other}")),
    };
    let nums: Vec<f64> = parts[1..]
        .iter()
        .map(|s| s.parse::<f64>().map_err(|e| format!("bad number {s}: {e}")))
        .collect::<Result<_, _>>()?;
    let spec = OptionSpec { kind, spot: nums[0], strike: nums[1], t: nums[2], r: nums[3] };
    Ok((spec, nums[4]))
}
