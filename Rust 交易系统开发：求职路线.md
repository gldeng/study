# Rust 交易系统开发：求职路线

Nov 27, 2026 · @Steven Deng

## 定位

第一阶段只攻一个方向：**用 Rust 写交易系统的工程师**，不投 Quant Researcher 或 Trader。这是你最有差异化优势的切入点：Rust 经验 + 做市公司生产环境 + CEX 接入 + DeFi 执行，同时具备这几样的人不多。

要投的岗位名称大致是这几种：Rust Engineer – Trading Systems、Trading Systems Engineer、Quantitative Developer (Rust)、Exchange Connectivity Engineer、Platform Engineer (Rust)。

需要先认清一个现实：Jump、Citadel Securities、Optiver 这类传统大厂的核心系统仍以 C++ 为主，Rust 岗位很少。Rust 岗位集中在加密做市商、加密交易所和新一代小型高频公司。所以更实际的路线是：先用 Rust 进这些公司，积累低延迟交易系统的生产经验，后面想进大厂时再补 C++。

## 目标公司

下面是在公开招聘里能看到用 Rust 写交易系统的公司，在新加坡有岗位的排在前面。招聘信息变化快，投递前请再到官网确认。

| 公司 | 类型 | Rust 的用法（来自招聘信息） | 新加坡 |
| --- | --- | --- | --- |
| [FalconX](https://job-boards.greenhouse.io/falconx/jobs/4576579005) | 加密机构经纪与交易 | 用 Java + Rust 重建 OMS 和电子交易执行平台，要求 WebSocket、REST、FIX 协议层经验 | 有（Senior Trading Systems Developer） |
| [OKX](https://job-boards.greenhouse.io/okx/jobs/8014194003) | 加密交易所 | 交易引擎（Exchange OS）的 Rust 开发 | 有（香港/新加坡） |
| HashKey Capital Singapore（[Indeed](https://sg.indeed.com/q-rust-developer-jobs.html)） | 加密交易 | 多交易所事件驱动交易系统，性能关键组件用 Rust | 有 |
| [Bullet](https://web3.career/r/xEDOwUTM__CJygsa) | 交易所 | 交易所核心后端，标价 15–22.5 万美元 | 有 |
| [一家纽约/台北/新加坡高频自营](https://jobs.lever.co/AntiSocialSocialCapital/afacbfe8-386a-447d-9636-b8523ad4fdd7) | 高频自营 | Rust/C++ 策略开发 | 有 |
| [Flowdesk](https://jobs.workable.com/jobs/601d5bd9-d2bd-4bee-902b-dabe272db983.md) | 加密做市 | HFT 团队以 Rust 为主：OMS、行情处理、策略接入；同时看重异步和同步两种 Rust | 工程岗在伦敦/迪拜，[新加坡有 OTC 量化开发岗](https://job-boards.eu.greenhouse.io/flowdesk/jobs/5007186101) |
| [Keyrock](https://builtin.com/job/rust-engineer-trading/6803011) | 加密做市 | 技术栈以 Rust 为主；岗位覆盖期权 HFT、CEX/DEX 交易所连接；接受愿意转 Rust 的 C++ 工程师 | 工程岗多为欧美时区远程 |
| [Blockhouse](https://jobgether.com/offer/69e8e9eac646310ee3977a84-experienced-rust-engineer----trading-systems) | 加密系统化交易 | 生产级 Rust 交易引擎，跨 CEX 和 DEX 永续 | 美国时区远程 |
| [Databento](https://databento.com/blog/live-subscription-gateway-rust) | 市场数据服务商 | 实时行情网关用 Rust 写 | 未确认 |

传统大厂的 Rust 岗位数量很少。一个统计量化公司 Rust 招聘的页面显示，DRW、Optiver、Jump、SIG、IMC、Flow Traders 都有岗位，但每家只有个位数（[Kadoa](https://www.kadoa.com/quant/tech/rust)）。可以定期关注，但不要把它们当作主要目标。

## 技能地图

招聘里反复出现的要求归纳为下表。你在领域知识上基本达标，要补的是“同步、低延迟风格的 Rust”和可展示的性能数据。

| 领域 | 具体要求 | 你已有的 | 要补的 |
| --- | --- | --- | --- |
| 异步 Rust | Tokio、async 运行时原理、WebSocket/REST 客户端 | 内部 DeFi 框架的 Rust 开发 | 读懂 Tokio 的调度和取消语义 |
| 同步 / 低延迟 Rust | 热路径无分配、忙轮询、线程绑核、无锁队列、内存序、缓存布局、必要时用 unsafe | 较少 | 重点补：做出并度量一个微秒级热路径 |
| 交易所连接 | WebSocket、REST、FIX、二进制协议（protobuf、SBE）、重连与状态恢复 | 接过一家 CEX：品种定义、余额、交易追踪 | FIX 协议、二进制协议解析 |
| 行情处理 | 增量订单簿维护、序列号校验、多交易所标准化 | 从业务侧熟悉 | 自己写一个高吞吐的 feed handler |
| OMS 与风控 | 订单状态机、仓位与库存、下单前风控、限流、kill switch | 做市和 taker 策略的生产经验 | 系统化地写一遍 |
| 回放与仿真 | 和实盘同一份代码的确定性回放 | 策略优化经验 | 事件源式架构 |
| 系统与网络 | Linux、socket 编程、TCP/UDP、性能分析（perf、火焰图）、云上部署（AWS） | 一般 | perf 和延迟直方图分析 |
| DeFi / 链上 | DEX 连接、链上 CLOB、交易提交 | Kuru CLOB、EVM/Sui/Solana 的清算和 AMM | 这是你的差异化优势，保持即可 |

Flowdesk 的招聘里特别点名重视异步和非异步（同步、裸机风格）Rust 两方面的经验（[来源](https://jobs.workable.com/jobs/601d5bd9-d2bd-4bee-902b-dabe272db983.md)）。大多数人只会异步 Rust，把同步低延迟这一块补上就是你的差异。

## 作品项目：一套开源的 Rust 交易系统

核心是做一个公开的 GitHub 项目，分 6 步搭建，每一步单独都能在面试里讲。你不能展示上一家公司的代码，这个项目就是你的公开证据。

1. **行情网关**：接入两家交易所（如 Binance、OKX）的 WebSocket，维护增量 L2 订单簿，处理序列号断档、断线重连和快照恢复，输出统一的数据结构。
   - 交付：解析和订单簿更新的延迟直方图（p50/p99/p99.9），用 HDR Histogram 度量。
2. **订单簿与撮合引擎**：实现价格-时间优先的撮合引擎，对比几种数据结构（BTreeMap、数组价位、slab 分配）。
   - 交付：用 criterion 做基准测试，写一篇对比分析。
3. **低延迟热路径**：把行情 → 策略 → 下单的关键路径改成同步、单线程绑核、忙轮询、零分配，线程间用无锁 SPSC 队列。
   - 交付：和 Tokio 版本的延迟对比，配火焰图，说明每一步优化省了多少。
4. **OMS 与风控**：订单状态机、仓位与库存、下单前风控（最大仓位、价格偏离、频率限制）、kill switch，并和交易所回报对账。
   - 交付：用 testnet 或极小资金跑一个简单做市策略，证明全链路能稳定运行。
5. **确定性回放**：录制行情，用和实盘同一份策略代码回放，结果逐笔一致。
   - 交付：一篇架构文章，讲清楚事件源式设计和时钟抽象。
6. **DEX 连接器（发挥你的强项）**：加一个链上 CLOB 或 Solana DEX 的连接器，处理交易提交、确认和重组。
   - 交付：做成 CEX/DEX 混合的连接层，正好对应 Keyrock 这类公司招聘里的需求。

可以参考但不要照抄的开源项目：NautilusTrader（Rust 内核 + Python）、[hftbacktest](https://github.com/nkaz001/hftbacktest)（含排队和延迟建模的高频回测）、[Botvana](https://github.com/featherenvy/botvana)（每核一线程的架构）。

## 12 周安排

按全职求职、每周 30 小时左右估算。第 4 周就开始投递，不要等项目全部完成。

| 周 | 项目 | 学习 | 求职 |
| --- | --- | --- | --- |
| 1–2 | 项目 1：行情网关 | 《Rust Atomics and Locks》；Tokio 内部原理 | 更新简历；列目标公司清单 |
| 3–4 | 项目 2：订单簿与撮合 | 《Rust for Rustaceans》；缓存和内存布局 | 第一批投递（新加坡本地岗位） |
| 5–7 | 项目 3：低延迟热路径 | perf、火焰图、线程绑核；Linux 网络 | 发第一篇技术文章；第二批投递 |
| 8–9 | 项目 4：OMS 与风控 | FIX 协议基础 | 面试与跟进 |
| 10–11 | 项目 5：确定性回放 | 事件源式架构 | 发第二篇文章；远程岗位投递 |
| 12 | 项目 6：DEX 连接器 | 与面试中收到的反馈对照补短板 | 整理作品集 |

如果提前拿到合适的 offer，项目 5–6 可以放到入职后慢慢做。

## 面试准备

交易系统工程师的面试一般分四块：Rust 深度、系统设计、编程、经历深挖。概率题和心算对这类岗位不是重点，偶尔会考基础题。

**Rust 深度题**

- [ ] 所有权与生命周期、`Send`/`Sync`、`Pin`、trait object 与泛型的取舍。
- [ ] async 的实现：Future 状态机、waker、Tokio 调度器、取消安全。
- [ ] 原子操作和内存序（Relaxed/Acquire/Release/SeqCst），能手写一个 SPSC 环形队列并讲清楚内存序选择。
- [ ] 什么时候用 unsafe、怎么保证安全；分配器、对象池、`#[repr(C)]`、伪共享。

**系统设计题**

- [ ] 设计一个多交易所行情系统：标准化、分发、断线恢复、录制。
- [ ] 设计一个撮合引擎：数据结构、持久化、主备切换。
- [ ] 设计一个 OMS：订单状态机、交易所回报丢失时怎么对账、风控放在哪里。
- [ ] 端到端延迟分解：网络、内核、反序列化、策略、下单各占多少，怎么度量。

**编程题**

- [ ] LeetCode 中等题用 Rust 写，重点是堆、哈希、链表、LRU、区间。
- [ ] 现场实现题：限价订单簿、令牌桶限流器、滑动窗口 VWAP。

**经历深挖**：准备 3 个故事，每个讲清问题、你的设计、结果数字和反思：内部 Rust DeFi 框架的工作、CEX 接入、Kuru CLOB 的执行优化。不透露前公司的专有细节。

## 简历与投递

简历要把你定位成“有做市生产经验的 Rust 交易系统工程师”，而不是“写 Python 的策略工程师”。

- **一句话定位**：放在简历顶部，如“做市公司交易系统工程师，Rust/Python，CEX 与链上交易所连接”。
- **Rust 经历前置**：把内部 DeFi 框架的 Rust 工作和 CEX 接入写在前面，用数字说话（延迟、吞吐、支持的交易所或品种数量、故障率）。
- **放上作品项目**：GitHub 链接加一两个最有说服力的性能数字，如“订单簿更新 p99 < X 微秒”。
- **Python 经历换个说法**：策略和执行的工作强调对交易业务的理解，这是纯工程背景的候选人没有的。

投递顺序：

1. 新加坡本地岗位：FalconX、OKX、HashKey、以及通过猎头（Selby Jennings、Tribus 等）发布的“Rust Quant Developer | Crypto HFT”类岗位。
2. 时区可以接受的远程岗位：Keyrock、Blockhouse 等。注意很多只接受欧美时区。
3. 传统大厂的 Rust 岗位：数量少，设置提醒定期看。

内推往往比直接投递有效得多。你前公司的同事、DeFi 协议方、交易所对接人，都可能认识这些公司的人。

## 资源与来源

**书与材料**（根据常见推荐整理，版本未逐一核对）

- 《Rust Atomics and Locks》，Mara Bos：原子操作、内存序、无锁结构。
- 《Rust for Rustaceans》，Jon Gjengset：中高级 Rust、unsafe、库设计。
- 《Trading and Exchanges》，Larry Harris：市场结构，用来和交易员对话。
- Databento 博客里的 [Rust 与 C++ 在交易系统中的对比](https://databento.com/blog/rust-vs-cpp)：面试中被问“为什么用 Rust”时可以参考。
- CppCon 上关于低延迟交易系统的演讲：思路与语言无关，同样适用于 Rust。

**来源**（本文公司与技能信息所用的招聘页面）

- [FalconX – Senior Trading Systems Developer（新加坡）](https://job-boards.greenhouse.io/falconx/jobs/4576579005)
- [OKX – Rust Developer, Exchange OS Trading Engine](https://job-boards.greenhouse.io/okx/jobs/8014194003)
- [Indeed 新加坡 Rust 岗位列表（含 HashKey Capital）](https://sg.indeed.com/q-rust-developer-jobs.html)
- [Selby Jennings – Rust Quant Developer | Crypto HFT（新加坡）](https://www.selbyjennings.com/en-gb/job/rust-quant-developer-crypto-hft-pr590207_1778738943)
- [Flowdesk – Quantitative Developer (Low Latency)](https://jobs.workable.com/jobs/601d5bd9-d2bd-4bee-902b-dabe272db983.md)
- [Keyrock – Rust Engineer – Trading](https://builtin.com/job/rust-engineer-trading/6803011)
- [Keyrock – Rust Engineer, Strategic Market Making – Exchange Connectivity](https://builtin.com/job/rust-engineer-strategic-market-making-exchange-connectivity/7242282)
- [Blockhouse – Experienced Rust Engineer, Trading Systems](https://jobgether.com/offer/69e8e9eac646310ee3977a84-experienced-rust-engineer----trading-systems)
- [Kadoa – 招聘 Rust 开发的量化公司统计](https://www.kadoa.com/quant/tech/rust)
