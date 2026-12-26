# weather-final 本机接续记录

2026-12-26 独立工作树从 origin/main 0530743 起步。ba1b78b 引入 2f66aaf（含 761f015、64ec379），c4eb1cb 引入 6af12df，171a7c8 引入 2b9793a（含 71b5896）。进度并集，--sync 重新盘点 537/1602，保留旧断言意图。OV3 仅 apply --check。原 main 附件未动。

- Windows Node 24 npm ci、npm run build 成功，weather/settings/error-codes 定向 node --test 94/94。完整原生待记。
- Windows cargo test --locked --offline --manifest-path services/weather-broker/Cargo.toml 独立目标。初轮 26 过 17 败，10035 WouldBlock，已接受的回环 socket 显式阻塞，仍受原 deadline 限制。新增未消费别名取消和已消费别名错票分别 RED，响应前仍核对原授权、过期、状态、撤销与摘要。进程重开经同一授权绑定路径。固定字节夹具按 LF 检出，保留 SHA 断言。复跑 45+26+11+7+3=92 过，0 败 0 忽略。
- 合成、回环和编译结果不证明真实许可、费用、物理 OS 或发行。

## S4c 合成运营策略

九项草案接入后首次 exit 101（缺类型），实现后 8 过 1 败（无策略仍签发），补 managed authorize 后 Broker 全量 54+26+11+7+3=101 过、0 败 0 忽略。node --test docs/p4/weather-service/check-fixtures.test.mjs 21/21，validate-fixtures.mjs 5 源 25 格、许可 0、WA36 执行 0。

同库版本 2 仅测试构建，CAS、审计、撤权、旧 nonce 作废、缓存和四 UTC 窗原子联动。仅 QWeather current 与 VC current 有合成正控，其他产品按目录拒绝，真实计量、端点、区域、授权证据、硬停付、KMS 实现、备份权利和部署均未批准。故障闭锁限实例及其 clone，整库回滚和跨机账本另验。

## S3c Windows 合成

S2 组合特性 service_ 7/7，含原生 Accounts 生命周期、配置重启及家庭恢复不继承。S3c 从缺接口 RED，修正第二成员重复初始化设备 CAS 后，scope_copy_tests 定向 12/12（0 忽略），含混合 Full/HealthOnly 两成员加密家庭包与新登录、重登后 Full 原档显式 HealthOnlyRestore、错误口令、拒绝静默降级、三进程中断和页限。保留 v1 入口，v2 仅 crate 内独立候选。独立成员发布前写账户回执，家庭清单绑定逐员来源和范围，重建按当前原生菜单授权，Full 另查转移资格，健康范围不拷贝天气域。目标回读并以文件哈希和原生 guard 再验。生产设置界面、外部收件人授权、物理断电及真实许可待验。
