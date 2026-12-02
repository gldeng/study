# Mission: Rust for the BAM Multi-Asset Arbitrage Technology interview

## Why
Pass the 45-minute live-coding round (HackerRank) with Wilson Jimenez on **2026-12-03, 22:00 SGT** for BAM's Multi-Asset Arbitrage Technology Engineer role (Singapore). This is the first concrete step in the broader plan to work as a Rust trading-systems engineer (see `../Rust 交易系统开发：求职路线.md`).

## Success looks like
- Write a clean, std-only Rust solution under time pressure, with HackerRank stdin/stdout, while narrating design trade-offs
- Implement implied vol (Black–Scholes + Newton/bisection) from a blank file and explain it at a "basic concept" level
- Answer Rust language-feature questions (ownership, traits/generics, error handling, Send/Sync, async vs. sync) clearly
- Discuss design of a market-data / options data pipeline and data delivery (middleware), plus Rust→WASM for UI at a talking level

## Constraints
- About one day of prep before the interview
- Already writes Rust professionally (internal DeFi framework) and has market-making production experience
- Interviewer is mainly a frontend developer: values general understanding, good design and code quality, plus some Rust language features (from a contact on the team)

## Out of scope
- TypeScript / React deep-dive (the JD lists React/CSS only as "a plus" and doesn't mention TypeScript)
- Low-latency lock-free work and LeetCode-hard algorithms, which belong to the longer-term roadmap
