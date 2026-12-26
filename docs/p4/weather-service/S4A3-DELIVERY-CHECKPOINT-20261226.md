# W-S4a-3 最终发送与交付权威栅栏 · 首轮合成检查点

基线 S4a `9201403fb23a1c30d086e5f7cccfb10b50675b8e` / tree `a99fd01d6fb4a02f1aca72058492968f9cb35ff0`，隔离 repo-layout 按Git blob校验21文件。日期2026-12-26。**仅 cfg(test) 假发送、权威 SQLite及进程故障测试；没有监听、实际HTTP/TLS、真实供应商/费用、健康数据、真实身份/Key或生产入口。** 原C冻结wire-v1不变。权威事务不能与真实外部网络写原子化，最终发送gate先提交后授权在途效应不可召回。

- RED：`cargo test --locked --offline --lib broker::transport_fixture::delivery_tests --no-run` exit101，缺 send_fake/delivery_status/publish/prepare_cached 等33处 E0599；SHA256 `d7cf0a3e0699e0871dff157bf755b06d922b3050e2c883a7fd98b74f31638251`。
- 第一轮 GREEN：`cargo test --locked --offline --lib broker::transport_fixture::delivery_tests` exit0，**12/12**（11业务/故障测试+子进程入口helper，8旧定向被filter），0 fail/ignore，0.07s。编译1个无关括号warning待格式清理；日志SHA256 `63613f397c1d83fb8ede6f6d2a02c7c9cbceef1f6e81d8b2f555894131d2b842`。
- 真正4独立OS进程同flight竞争，仅1个fake效果（独立合成文件1行）+1次实际fixture响应发布。exit86（发送gate提交后、effect之前）和exit87（交付CAS提交后、响应之前）故障独立复现；重启/协调只读状态、不重复send/publish。
- 消费后最后gate前撤权，0 fake效果、原预算消费不退款；gate先于撤权，1 fake效果但无交付，不能以撤权宣称撤回过去已许可实质动作。取消/过期/回拨在最终delivery前丢弃；A取消仍允许独立合法等待者B读真实规范缓存、独立一次交付，保留single-flight。
- 在同authority事务抽取原complete路径，可附fixture-only完成/unknown控制记录；SQL trigger注入完成控制故障，控制/缓存/dispatch写一起rollback，durable consumed→unknown、无缓存、无第二发送。发送最终检查当前transport nonce/宿主fixture/epoch/政策代次/业务digest/dispatch原scope/四窗已消费；不重新扣或退款。状态查询仅fixture内的控制元数据，不构造缓存。
- 最终响应准备不等于交付。首轮deliveryCAS唯一按原identity/requestId落地，原producer结果不从缓存重构。**复审待补**：cached waiter准备阶段尚可被重新构造，如果实际提交失败且无published-row则新准备可重复；需持久唯一attempt，final CAS只能消费一次已准备绑定，失败/异常不盲重开。另补4独立进程同一cached交付和最终发布SQL故障的明确负控。原始测试与结果保留，尚未满回归/Release/fmt/C复验，不是merge-ready。
- 真正供应商账号与硬停费用、真实TLS/网络实际writer、跨主机/控制面停机、整权威账本旧快照独立防回滚、Windows本体与旧Key清理仍独立阻断，25产品生产许可0、WA实际0；无自动付费、无重试或回退。S2闭锁、主线和日用安装未改变。


## 复审闭环与最终完整验收

初轮12/12后复审增加3项：实际 **13/15、2失败、exit101**（cached准备弃置/SQL delivery写失败后可重建），另一项4进程同cached交付原CAS已1胜。修复：同一权威写入不可重复的 `prepared` 状态与原nonce/authority epoch/generation/业务/dispatch及响应digest，最终 `prepared→published` CAS再次验证当前权限、源expiry和内容；失败只做同一精确绑定的负向 `prepared→unknown`，已published绝不撤销，负向写未确认不重开。原 producer 响应不从cache重建，合法不同等待者可读真实已确认cache但各自只能预备和交付一次。弃置准备和SQL故障后证明不可重建，四独立进程竞争同一cached交付1胜3拒；**15/15 exit0**。

第二轮增加2项：实际 **16/17、1失败、exit101**（相同业务requestId的另一签名nonce，状态误报原nonce已发布）；改为仅按 identity/requestId/exact transport nonce/epoch/generation/binding 查对应权威交付状态，并证明错transport scope不开始consume。**17/17 exit0**（16独立场景+子进程入口helper），不伪造cache或状态。已披露的三项复审RED均保留。原始代码对共享账本的修改限内部 `complete_with` 同事务回调抽取（原路径无操作回调）及最终done UPDATE精确CAS；`Success.fixture_normalized`、新控制/准备/交付/unknown/状态均只 test 模块，未添加真实provider发送、HTTP、注册或第三方密钥承接。

最终 rustfmt（官方匹配1.12.0-stable）与 cargo fmt --check exit0。Rust1.101.0 `cargo test --locked --offline` 实际 **72/72**（25 lib含8 S4a +17本批；26 broker、11 clock、7 S0 native wire、3 S1 runtime），0失败/忽略；`cargo check --locked --offline --release` exit0。存在S4a基线也有的native `access_context.rs:23 fetch_update` deprecation warning，非新代码，保持源码不变。C frozen check **21/21**、validator exit0，原wire SHA256 `7873334dc3782949e54d82f1f22d9c11345f31f3b91d109bee4e54f9f1bcfe94`、25产品生产允许0、WA36实际执行0均不变。Cargo.lock/依赖与S4a相同。

实际日志 SHA256（原始本地证据，保留所有RED）：
- `s4a3-red.log`: `d7cf0a3e0699e0871dff157bf755b06d922b3050e2c883a7fd98b74f31638251`
- `s4a3-green-first.log`: `63613f397c1d83fb8ede6f6d2a02c7c9cbceef1f6e81d8b2f555894131d2b842`
- `s4a3-attempt-red.log`: `0ab5846c17a45bc63191b8a331977251aac8c66aaa7016522371456d85f5d38a`
- `s4a3-attempt-green.log`: `b97b286d3d3d7e9e4bebcb7228769b945d9912d272abba01d702a995746b2282`
- `s4a3-status-red.log`: `d820558dd9f058b1a7a324597eb7e6e3386eea98e292c333a0d6ce5de9eb9edc`
- `s4a3-status-green.log`: `54e1a4aa7311a0dd0a132bd80c98823603b365e6acc9e76927ae65249a56c6af`
- `s4a3-fmt.log`: `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`
- `s4a3-full.log`: `af0ea1ba0d468acba3476b4eb8edd814ceafa26b5107f58927cb87f89236b7c8`
- `s4a3-release.log`: `68619aad86864bbc5975ac1d1cd964021e03ac30cb62d3b197ed262a5a52a164`
- `s4a3-c-test.log`: `6fdfc76705a91355f8fa3beef4b1c92e3b48a0738c82e40389454a59d0efd75c`
- `s4a3-c-validator.log`: `d62d489560c38d499dc7677a6aa99a2e17c7669a93848e43739d436fc7467e73`

**S4a-3合成候选收尾范围与下一项**：当前只有 offline fake send 和内存返回bytes的共享权威事务测试。真实TLS/first-party native owner、实际HTTP response writer/实际网络物理故障、服务器身份/密钥/控制面停机、真实 supplier许可证/账单/硬停付、独立不可同库回滚的权威恢复根、实际Windows及S3/W12资料仍未验证。四进程本地共享SQLite及真实注入崩溃不能证明跨主机/真实TCP物理 exactly-once；gate先提交的effect不能召回；真实上游未知一律既有consumed/unknown，禁止重试/退款/改源。弃置准备、失效/异常或uncertain CAS不重启同业务交付，状态查询只内部安全元数据。全量通过不等同生产WA；S2固定SharedService、旧直连和全部正式产品仍关闭。S4b须独立审查并另行授权受控本机/云合成TLS、固定第一方origin、native consent与最后响应验证，任何正式供应商或费用另行批准。未运行远端CI、未改main/Windows、其他候选或真实数据。