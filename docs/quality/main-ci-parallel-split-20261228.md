# 主线 CI 并行拆分与统一门禁候选（2026-12-28）

基线 `audit/gap01-batch2-release-gate-20261228@e0d05b86c10a6e631a6fcd7f5cf320ea4263cb1a`。只改 main-regression workflow、其静态门禁测试和本说明，未改业务、构件、日用版、其他冻结分支、仓库规则或触发范围。不手动触发远端 CI。

## 真实发现

基线候选已有 [run #28](https://github.com/ybochuan/HealthDesk/actions/runs/52231987819) failure、0 jobs、同秒结束；#26/#27 同样。冻结 workflow 原样使用官方 actionlint 1.7.7（发行压缩包 SHA256 `023070a287cd8cccd71515fedc843f1985bf96c436b7effaecce67290e7e0757`，与官方校验同值）实证 exit1，line186:29：job env 的 `runner` context 本处不允许。故此前的 Release lane 并未实际运行，不能把静态测试14/14当作 CI 可解析或 Release 通过。本次移至 Release runner **step**，从 RUNNER_TEMP 构造原 `hd-main-release-target` 并写 GITHUB_ENV；早于 frontend/链接/启动。原真 Release 两个 run script 保持逐字符相同，已保留链接前与 smoke 后 SHA/tree、tracked core、实际 Cargo JSON/metadata、EXE/DLL provenance、OCR 和隔离启动，未加入缓存制品/安装或候选 feature。

## 结构与门禁

| 运行 lane | 原步骤迁移（均保持完整） | Windows timeout |
|---|---|---:|
| web-contract | P4/天气fixture/错误码/Q1–Q8、npm ci/test/build、封包静态测试、PowerShell parse、原Playwright V2与全部browser discovery/floor/run invariant，新增CI拓扑测试 | 60 min |
| rust-default | 独立 npm ci/build（Tauri frontendDist）、OCR/MSVC，再 Broker & Rust默认 lib/bins/build/精确OCR检查 | 100 min |
| candidate-isolated | 独立同锁frontend/OCR/MSVC，再 GAP-02 四组 combined private/R3、两个单feature、sexual-health compile | 90 min |
| candidate-p4 | 独立同锁frontend/OCR/MSVC，再原六feature combined P4指定lib/bins/build、OCR、Release check | 130 min |
| release-verify | 原独立零feature Release全部测试、真实链接和provenance/隔离smoke，修复运行时target | 150 min |

五个 Windows 2025 lane 无相互 needs、无条件跳过/允许失败。候选矩阵用两个显式 job ID，而非单策略矩阵汇总 result：每个独立 job 可作为 fail-closed needs，且合并依赖编译步骤不额外重复四份冷编译。历史 `verify` check 名称保留为 ubuntu-24.04（5分钟）的聚合 gate，`if: always()`，五个明确 needs；仅当全部 result 字符串恰为 success 才通过。failure/cancelled/skipped/neutral/空/缺失/未知均失败；另在取消时执行显式失败步骤。聚合无checkout、job permissions为空；其余保持 contents:read、checkout commit固定且 persist-credentials:false、Node24固定action、Rust stable-x86_64-pc-windows-msvc、原锁和OCR校验。原push/PR main路径过滤、workflow_dispatch及concurrency取消策略不变。路径未匹配本来不出workflow；如果未来将verify设为每个PR无条件必需，要另行处理文档-only PR的pending check。私库rulesets API 403（计划限制），因此未声称已设置branch protection。

独立 Rust job 自行构建前端和获得固定模型，避免 Web 的浏览器测试阻塞或跨lane传递制品。默认和候选不另改原target逻辑，各自 runner/checkout 隔离；Release target 独立临时目录。

## 缓存和实测边界

actions/setup-node 自动 package-manager 缓存明确关闭。actions/cache v5 固定提交 `caa296126883cff596d87d8935842f9db880ef25`（官方v5 ref实查）；仅缓存：
- npm 临时专用 `hd-npm-cache/_cacache`，不缓存 node_modules/dist、日志、npmrc/token；key包含OS、arch、Node24、精确package-lock、Playwright固定版本、workflow摘要。原 npm ci/test/build仍执行。
- Cargo registry 下载 `~/.cargo/registry/cache` 与索引 `~/.cargo/registry/index`；锁定Cargo源只见 crates.io。key含OS/arch、明确x86_64-pc-windows-msvc、实际rustc -vV/cargo -V的SHA256、核心/Broker/子测试锁文件摘要、独立lane（feature组合）与workflow摘要；无跨OS、无restore-prefix；绝不缓存target/已链接EXE、DLL、原生制品、源目录、密钥、凭证、OCR模型或制品provenance。缓存命中不等于测试通过，下载缓存未命中仍执行完整构建验证。

未真实运行 GitHub Cache、Windows CI 或验证命中率；上述是实际静态配置和拒错平台/错lane键的约束，不是远端命中证据。首轮冷缓存须验证实际cache key/cache-hit和下载/保存日志；如果缓存路径不存在/下载失败，先核对runner实际路径和依赖校验，不降低门禁。Cache可能重复保存（并发npm首次miss）而竞争，键不可变且内容是校验的下载物；首轮保存由实际成功 lane 决定，不能当作结果。

## 预计关键路径与成本（非承诺）

[run #25](https://github.com/ybochuan/HealthDesk/actions/runs/52097502286) 72m59s job，[#24](https://github.com/ybochuan/HealthDesk/actions/runs/52086646178) 82m32s，[#23](https://github.com/ybochuan/HealthDesk/actions/runs/52078139947) 87m31s。实际旧步骤耗时范围：Web 11.9–14.8m，GAP-02 13.9–17.8m，默认21.6–23.0m，P4 25.1–31.3m；旧后两步共享暖编译依赖。新的非Release并行冷估Web 12–16m、GAP-02 16–24m、默认30–45m、P4 35–50m：关键路径约35–50m前后（须有足够并发runner，否则排队增加）。只缓存下载、不能假设冷编译复用。非Release Windows runner总分钟约93–135 vs旧73–88，即成本可能增加约20–60分钟。独立Release以前因解析失败未实跑，初估45–80m可能成为最终总门禁关键路径，不承诺完整门禁一定低于1h。总Windows runner消耗是各lane相加；实际费用、runner并发数、首次冷下载和缓存效果待实测。聚合Linux仅几秒。建议用户确认后单次真实主线/PR验收核对5个lane与verify、首轮cache keys和时长；再用第二轮温缓存对照优化，避免反复触发。

## 本地实证

- actionlint1.7.7：基线 exit1（runner context）；新稿 exit0。约束新增整条workflow取消时不能绿，曾实际验证 `cancelled()` 不允许放在step env，最终用合法的 `if: cancelled()` 失败步骤。
- Node原14项（IPC236/64/172、Release provenance等）基线14/14；新稿原14+新增5=19/19。新聚合JS以实际Node子进程执行：all-success通过，5 lane × 6 非success/空/大写状态及5种missing全部拒绝。另验证全部独立lane、固定缓存键/白名单、原7个run bodies的SHA和合法Release target步骤。测试仅本地合成，不是GitHub真实执行。
- PyYAML BaseLoader 实际解析，name/on/permissions/concurrency与原始文档完全相同，原7个run body逐字节相同，聚合needs精确等于其余5个jobs。

607e7f9ac2000a8e27b47b15cb9da2d9a08d64267150e5dc99849a5cdc27a9a1  baseline.yml
81256b0bf9a98c11a4171934ac3f7243bd56eef3d513fdae59e16c8fc6b9d467  .github/workflows/main-regression.yml
b5e28e0bbadb15d534d7ee3081158a068d3570cd990ee4c7237ca725abf089d7  baseline-actionlint.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  candidate-actionlint.log
a8131cc5c07c53bc1fb12e4e914ee1d9109665a91c4630efdfca5588e3243e32  baseline-node.log
b8c93eb4d5c9d2cb7681d02f6d31356dbc2c75641f54c2725bedba917eb34373  candidate-node.log
