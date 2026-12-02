# Rust interview prep Resources

## Knowledge

- [The Rust Programming Language, Ch. 9 Error Handling](https://doc.rust-lang.org/book/ch09-00-error-handling.html)
  Canonical text on Result, `?` and when to panic. Use for: error-handling judgement questions.
- [Rust API Guidelines checklist](https://rust-lang.github.io/api-guidelines/checklist.html)
  Official list of idiom and quality conventions (C-GOOD-ERR, C-COMMON-TRAITS…). Use for: "what does good Rust look like" talking points.
- [std::io docs: BufRead, BufWriter](https://doc.rust-lang.org/std/io/index.html)
  Use for: fast stdin/stdout on HackerRank.
- [Wikipedia: Black–Scholes model](https://en.wikipedia.org/wiki/Black%E2%80%93Scholes_model)
  Formulas for price, Greeks and parity. Use for: options basics.
- [Wikipedia: Implied volatility](https://en.wikipedia.org/wiki/Implied_volatility)
  Definition and numerical solution. Use for: IV concept and solver choice.
- [Wikipedia: Error function, approximations](https://en.wikipedia.org/wiki/Error_function#Approximation_with_elementary_functions)
  Abramowitz & Stegun formulas. Use for: N(x) without crates.
- [IBKR Campus: Newton–bisection hybrid for IV](https://www.interactivebrokers.com/campus/?p=229862)
  Practitioner write-up of the robust hybrid solver.
- [Choi, Huh & Su (2023), Tighter uniform bounds for BS implied vol](https://arxiv.org/abs/2302.08758)
  State of the art for robust IV root-finding. Use for: "how would you make it production-grade".
- Book: _Rust for Rustaceans_, Jon Gjengset. Use for: deeper trait/generics/unsafe questions.
- Book: _Rust Atomics and Locks_, Mara Bos ([free online](https://marabos.nl/atomics/)). Use for: Send/Sync, memory ordering.

## Wisdom (Communities)

- [users.rust-lang.org](https://users.rust-lang.org/)
  Official Rust forum, well moderated. Use for: code review of practice solutions.
- [r/rust](https://www.reddit.com/r/rust/)
  Large, active. Use for: ecosystem/design opinions.
- Ex-colleague on the BAM team. Use for: what the round actually emphasises (already consulted 2026-12-02).

## Gaps
- No confirmed info on HackerRank's current Rust version or crate availability. Assume std only.
