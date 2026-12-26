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

## 2026-12-26 17:36 接续：Broker、OV3 与范围恢复

- Broker：独立提交 2664423。原两项失败为共享供应商账户消费结果未定时其他城市仍能发起、已用策略版本索引缺失/不一致仍可授权。补充跨城市新预留、丢失旧版本标记、最后发送前账本变化验证。RED 54 passed/5 failed，定向13/13，完整59+26+11+7+3=106 passed/0 failed/0 ignored。Release --lib、fmt、git diff --check 正常；本机原始日志 dot-broker-red.log（SHA256 DC0B9A5154549C47CC56D700237398322EBC9CA242002CAAF7CAD0D106FF91D3）、dot-broker-green.log（AD9BA597D5636BE3DEE85AF43E388A4F5FCFD646603BEC82525F9B30711A7A4C）、dot-broker-targeted.log、dot-broker-release.log。仅受管合成策略，无生产授权、真实消费或人工复开。
- Web：当前源码完整测试417/417，vue-tsc --noEmit / Vite build exit 0，dot-final-web.log / dot-final-web-build.log。OV3 定向 4 原生 + 5 前端通过；仍保持原生枚举14类、打印与文件导出分别记录。
- p2-week：修复旧 export_snapshot 退役后的自比较断言，按合成写入独立核对真实 ordinary_export_catalog 32行/10类、精确 id/修订、关键值、跨成员旧令牌拒绝和恢复同批目录，真实 WebView2 全脚本（含16次日历回跳）exit 0。
- qa-native-scope-recovery：新脚本前两段独占 root 与 A/B/A 隔离通过，损坏加密头预期 input.invalid 而返回 storage.failed（exit 1）。来源 scope-v2 检查提前实际读取加密库。错误分类修正和重新构建/完整复跑进行中，不能据此宣告整线验收。历史默认670+54、组合682+54（均4 ignored）为 Codex 先前实际运行的原生证据，不代替新源码复验。
- 不接触真实档案、真实供应商、日用程序；main 0530743 保持不动，后续仍需候选最后核验及正式准入。

## 2026-12-26 17:48 本机工程候选最终复验

- 恢复分类真实负控 RED exit101（dot-restore-red-exact-20261226.log）：新增范围读取先于原认证分类。调整现有加密库首次认证读顺序，未改新建路径，范围版本检查仍在任何迁移/写入前；定向 GREEN 1/1（3.70s），缺件、损坏头、错口令、合法 scope-v2 四种精确错误，失败不增加成员且四份原始字节不变，普通包新成员恢复成功。
- 最新源码默认 cargo test --locked --offline 671+54 passed、4 ignored、0 failed（核心115.39s），组合六个 P4 debug features 683+54 passed、4 ignored、0 failed（核心129.73s）；默认/组合 cargo build --locked --offline 均 exit0。日志 dot-default-test-20261226.log、dot-combo-test-20261226.log、dot-default-build-20261226.log、dot-combo-build-20261226.log。默认 EXE SHA256 54ab7bdc32c744c95015c560ffd4558fced83118e6bd2f6b4e03ba46ab02ea48，组合 EXE SHA256 9c0ae01c13dca1541f4ded3732691093766ed43f8c9be634f80bc4e9bfdee511。
- 最新默认 EXE 原样 qa-native-scope-recovery.cjs exit0，dot-scope-qa-20261226.log 的 HD_SCOPE_RECOVERY_PASS JSON 实际 assertedRefusals 19 项（按数组计数），root lease 第二实例 exit101、四份源摘要不变、三拒一成、成员 A/B/A 与旧导出许可拒绝。此前修补 p2-week 全脚本实际通过32行/10类目录对账及16次返回；未用两次读取同源值比较替代。
- 最新组合 EXE 实际 w12、visit-privacy-native 均 exit0，dot-final-smoke-w12.log / dot-final-smoke-visit-privacy-native.log 输出 HD_SMOKE_PASS；W12 候选成员 A/B/A、锁/重开、合成保存撤销、普通 CSV/JSON、打印与访问投影不含天气来源。H41 仍是已测路径的部分证据，不宣称全系统 DLP。
- error-codes --check 104 codes/26 domains，65旧字面量全迁移，536非错误字面量；P4 设计合同85用例/5反例拒绝通过，不宣称85全部实现。前端417/417与构建、Broker106/106与Release库检查继续有效。早先18 browser 脚本与 S3c 12/12 为实际本机历史证据，未伪造新的全量浏览器回跑。
- 正式运营总开关仍关闭。真实供应商计量/费用、KMS、五源产品及备份/转移权、跨机账本与完整回滚、物理 OS，以及实际外部收件人授权和家庭范围用户入口另验；不合主线、不替换日用。候选通过不代表上述生产门槛。
