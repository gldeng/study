# Lesson plan: BAM live-coding round (2026-12-03, 22:00 SGT)

What we know the round tests (from the JD and a contact on the team):
- 45-minute HackerRank live coding, interviewer is mainly a frontend developer
- Rust language features, general understanding, good design and code quality
- Domain: options data pipeline (implied parameters), how data is delivered (middleware), Rust+WASM UI

Each lesson opens with a 3-minute recall quiz on earlier lessons (spaced retrieval). Exercises are cargo crates in `practice/` with tests as the feedback loop.

| # | Lesson | Rust features practised | Domain | Exercise | Time | When |
|---|---|---|---|---|---|---|
| 0001 | Implied vol in idiomatic Rust ✅ written | enums, `Result` + custom errors, stdin/stdout | Black–Scholes, IV solver | `iv01` | 45m | Today |
| 0002 | Traits & generics for clean design | traits, generics vs `dyn Trait`, `impl Trait`, iterators/closures | Pricing models, option chains | Refactor IV into a `PricingModel` trait; solve a whole chain with iterators | 40m | Today |
| 0003 | Ownership in a streaming pipeline | borrowing vs cloning, `&str`/`String`, lifetimes, `HashMap` entry API | Tick stream → per-symbol aggregates (VWAP / OHLC bars) | `bars03`: classic HackerRank-shaped problem | 45m | Today |
| 0004 | Delivering data: concurrency & middleware | `Send`/`Sync`, `Arc`/`Mutex`, channels, threads vs async | Producer → transform → subscribers; conflation, backpressure | Conflating publisher (latest value per key) | 45m | Tomorrow AM |
| 0005 | Interleaved drills | everything above, mixed | Order book (`BTreeMap`), token-bucket rate limiter, sliding window | Three 15-min drills, no notes | 45m | Tomorrow PM |
| 0006 | Mock round + talk track | — | Unseen problem, then review | 45m timed, then 20m debrief: Rust vs Python, Rust→WASM (wasm-bindgen, JS-boundary cost), PyO3 | 65m | Tomorrow, ≥3h before the interview |

Total ≈ 5 hours. Final hour before the interview: reread `reference/` only, with no new material.

Reference sheets added as we go: `rust-live-coding.html` (exists), `rust-features-qa.html` (0002–0004), `talk-track.html` (0006).

Deliberately skipped: TypeScript/React, lock-free/atomics, LeetCode-hard.
