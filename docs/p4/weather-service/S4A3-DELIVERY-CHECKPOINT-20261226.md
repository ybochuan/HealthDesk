# W-S4a-3 最终发送与交付权威栅栏 · 首轮合成检查点

基线 S4a `9201403fb23a1c30d086e5f7cccfb10b50675b8e` / tree `a99fd01d6fb4a02f1aca72058492968f9cb35ff0`，隔离 repo-layout 按Git blob校验21文件。日期2026-12-26。**仅 cfg(test) 假发送、权威 SQLite及进程故障测试；没有监听、实际HTTP/TLS、真实供应商/费用、健康数据、真实身份/Key或生产入口。** 原C冻结wire-v1不变。权威事务不能与真实外部网络写原子化，最终发送gate先提交后授权在途效应不可召回。

- RED：`cargo test --locked --offline --lib broker::transport_fixture::delivery_tests --no-run` exit101，缺 send_fake/delivery_status/publish/prepare_cached 等33处 E0599；SHA256 `d7cf0a3e0699e0871dff157bf755b06d922b3050e2c883a7fd98b74f31638251`。
- 第一轮 GREEN：`cargo test --locked --offline --lib broker::transport_fixture::delivery_tests` exit0，**12/12**（11业务/故障测试+子进程入口helper，8旧定向被filter），0 fail/ignore，0.07s。编译1个无关括号warning待格式清理；日志SHA256 `63613f397c1d83fb8ede6f6d2a02c7c9cbceef1f6e81d8b2f555894131d2b842`。
- 真正4独立OS进程同flight竞争，仅1个fake效果（独立合成文件1行）+1次实际fixture响应发布。exit86（发送gate提交后、effect之前）和exit87（交付CAS提交后、响应之前）故障独立复现；重启/协调只读状态、不重复send/publish。
- 消费后最后gate前撤权，0 fake效果、原预算消费不退款；gate先于撤权，1 fake效果但无交付，不能以撤权宣称撤回过去已许可实质动作。取消/过期/回拨在最终delivery前丢弃；A取消仍允许独立合法等待者B读真实规范缓存、独立一次交付，保留single-flight。
- 在同authority事务抽取原complete路径，可附fixture-only完成/unknown控制记录；SQL trigger注入完成控制故障，控制/缓存/dispatch写一起rollback，durable consumed→unknown、无缓存、无第二发送。发送最终检查当前transport nonce/宿主fixture/epoch/政策代次/业务digest/dispatch原scope/四窗已消费；不重新扣或退款。状态查询仅fixture内的控制元数据，不构造缓存。
- 最终响应准备不等于交付。首轮deliveryCAS唯一按原identity/requestId落地，原producer结果不从缓存重构。**复审待补**：cached waiter准备阶段尚可被重新构造，如果实际提交失败且无published-row则新准备可重复；需持久唯一attempt，final CAS只能消费一次已准备绑定，失败/异常不盲重开。另补4独立进程同一cached交付和最终发布SQL故障的明确负控。原始测试与结果保留，尚未满回归/Release/fmt/C复验，不是merge-ready。
- 真正供应商账号与硬停费用、真实TLS/网络实际writer、跨主机/控制面停机、整权威账本旧快照独立防回滚、Windows本体与旧Key清理仍独立阻断，25产品生产许可0、WA实际0；无自动付费、无重试或回退。S2闭锁、主线和日用安装未改变。
