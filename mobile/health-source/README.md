# P5 U01–U07 · 只读来源候选（2026-12-28）

> [统一接口全链路质量复审与续修](UnifiedQualityReview.md)：四项 P1 已修，实际平台能力仍默认未开放；另见 [U07 精确速度与行者详情复修](U07-review-fix.md)。

[U05 同步状态、数据域、事务和预留设备](U05.md) · [U05d 独立复审及修补](U05d.md) · [荣耀接入能力预留](Honor.md) · [三品牌专项复审](VendorReview.md) · [U06 来源强绑定与体脂独立契约](U06.md) · [U07 运动场次、只读设备与文件、行者及 iGPSPORT 合成边界](U07.md) · [U07 第二批离线文件与测量字节](U07-files.md) · [U07 第三批互操作与行者 JSON](U07-third.md)

## 选择与顺序

以远端 main 60c81e0c5292b1539a0c7206244ca6dab2437584 为父提交，只加独立 JVM 源码和证据。main 有 p1/core/src/r3_delivery.rs、docs/11 R0 和 M3，尚无 mobile/android。三条线与 main 的 merge-base 均为 b3d07cb。先冻结下列接口，按顺序独立验证，不整枝合并。

1. fix/p5-m5-05e-cloud-ledger-20261228 b7f422619aef3fff37c2aed776514a12c32821ea。直接编译该版 contract 下的 Scope.kt、SleepRules.kt 和 DailyStepRules.kt，后续接 :contract 时换成项目依赖。HcAuthority 的本人、前台、时间窗与 fence 留在原生端。HcPrepared/HcSdkIdentity 映射 SDK 点记录，按类型先取 C0 再读基线和变化。SDK 只有 ID 的删除仍由 HcLedger 按既有身份解析，缺来源或版本不补造。保留 SleepRules、DailyStepRules、闭日裁剪和不连续重建。先完成 05e API 36 Android 16 原生权限、撤权、进程恢复、SQLCipher 及外部夹具验收。
2. feat/p5-m7-cloud-adapter 3e3631eae7d8f48b10c2d2b49ee8f32cb8a9aabd 与 05e 在 29f98dd 分叉。M7 缺少 05e 的 StepDayWindow.identity 和 PLATFORM_RULE，不能回盖 contract。仅桥接 ProcessBleOwner、SyntheticBleAdapter 已核原 handle/peer 的解码结果。没有可靠 ID 或时区则待核对。配对、断连清理、真机独验。
3. 用户主动选择的合法导出文件单独授权，使用文件字节 SHA256 和稳定 locator，不记路径。再迁移 feat/p5-vendor-sync-contract-20261228 3e09dc8f993c1dae0963a740899824766f3e3aca（05e 后继）测试源集 Access/Pages 的逐地区、版本、操作证据。华为与 OPPO 逐路取得正式许可、SDK 或官方 API 范围和真机证据后再评审。无私有登录、自动回退或上传。
4. 保持 M1/M2 冻结。未来只把无损可表达且另获明确确认的记录交给既有 M4 前台通道和 M3 待审链路。R0 v1 只支持 upsert，删除不转发。ReceiptKey 继续按 binding/generation/batch/digest 和会话核对，202 pending、未知均未入账，只有匹配的 committed 才是提交回执。当前无 outbox、IPC、数据库或网络接线。

## 真实调用边界

- 入口仅为 check.sh → BoundariesKt → Reader.bound。旧 Reader.sdk/ble/file/api 只允许明确的内部 legacyFixture 注册表（既有 fixture/hc/scale/export 合成回归，不含厂商或体脂）；默认 Registry 不允许未绑定 port 发起读取。测试注册表每个来源（提供方、地区、App 或设备实例、传输）和指标唯一，能力与许可须完全匹配。适配器只映射来源事实或明确的删除通知，不持有成员选择权。测试矩阵中的 fixture 仅表示契约，未连接 SDK、蓝牙、文件系统或厂商。没有生产注册表、权限变更、后台任务或服务端。
- Reader 由 owner 为一个本人 SYSTEM ReadScope、一份不透明账号分区、授权代次、指标和半开读窗创建。current 独立检查实时权限、交互态、有效期、授权操作和设备归属，失效返回 null。当前仅合成回调，构造 Permit 不证明授权。读取前后、发布及 view 重验，失权终止本 trace。所有锁定/切人/撤权必须由 owner 推进代次，不能把旧回调转给新 Reader。应用接线须在原生 fence 内串行化最终交付，当前只验合成 JVM 锁，未验证原生或跨进程行为。
- 不存原包、文件路径、令牌日志、MAC 或真实账号。仅在内存保留最小事实、原单位、绝对时间、IANA 区域和匹配偏移、签发方/原 ID、client 和版本。十进制 g 精确转 kg，整数 bpm 单独处理；BODY_FAT_PERCENT 为独立本地合成契约，保留原百分比文本、验证范围及可选稳定测量组，不能作为 R0 v1 记录传输。无记录不产生事件，闭日明确缺测保留，缺少可信身份或时间的点待核对，禁止由 null 测值推断删除。后续只有获准的成员 SQLCipher 来源账本可同事务保存变更、墓碑、检查点及审计。重启或再次授权前必须按原分区恢复并复核墓碑，当前 Reader 不提供持久去重。
- SDK/官方 API 单次读一页，每页最多 100 行、每个 token 最多 2048 字符，API 或增量通道每个 Reader 最多接受 64 个进度页；失效或超限停下重建。BLE 单点和选定文件无 token，文件一次至多 100 条，适配方解码前另限字节。每 trace 至多 6400 个键。失败整页丢弃，确定未写的 RETRY 保留旧游标，不自动重试。写入结果不明时 COMMIT_UNKNOWN 冻结读取与提交，须按原操作只读核账；非整毫秒、非整分钟时差或 R0 UTC/本地年份不可表达的授权窗内点值进入 REVIEW_REQUIRED，不推进游标或写入。固定签发方和 ID 下只比较同 client 正整数版本，等版异值或无可靠版本的变更拒绝。合成删除仅允许已知键较新版本，旧版重放忽略，墓碑后更高版冲突。不得套用到真实 HC ID-only 删除。跨来源按同账号分区、同成员会话、同窗及同指标明确选一个来源，未选不出合并结果，不按时间与读数猜重。

## 投影和分页复核

- select 要求所有候选 Permit.account、完整 SpaceLease（space/slot/epoch/mode）、指标和读窗一致。每个 Reader 分别对照 current 复查自身授权，未选来源明确失权也中止；未初始化、不可用和陈旧的未选来源不阻断明确选择，不读取其数据，最后复核选中来源。不同来源的 generation 可以不同。多个 Reader 必须共享同一 JVM owner，后续原生 owner 须在同一授权锁内完成选择及交付，防止检查期间切人或撤权。
- 来源分区由冻结的 Permit 和 Reader 实例隔离，内部键为 origin + id。U06 的 owner 绑定 adapter、单次请求 ticket、响应和行级已核实 context 增加来源/版本/授权/操作/游标/签发方一致性检查；但只有合成 verifier，核心不能独立证明真实 SDK/设备/文件身份。原生适配器须将实例、账号、签发方、类型、稳定原 ID 绑定到原始请求或 BLE handle，并核实文件字节摘要与定位符。不能把旧回调改标为当前来源，无法验证时拒绝自动路径。
- OfficialApi.read 分开接收 checkpoint 和 continuation。历史快照中间页只给 continuation，末页两者皆空，之后再次调用返回 COMPLETE 且不再请求。增量中间页只给 continuation，沿用上次完整增量 checkpoint；末页只给新 checkpoint。两个命名空间可同值。混发、续页循环、历史检查点回跳或缺失增量末页检查点均拒绝。中间页仅暂存，view 与 select 等待末页。失败保留上次成功页的位置，超限或过期需重建。仅 idleCheckpoint 能力允许无续页、无事件的独立请求复用当前检查点。不支持同页推进两种位置或跨进程断点。
- SDK 仍只模拟逐次使用 checkpoint 的变化流，不接受 API continuation。真实 SDK 基线、C0、hasMore 与回补由 05e 单独处理。BLE 和文件不提供分页。
- f96c9b8 原实现实际复现 mixed account、revoked peer、paged snapshot 三项失败。续修后增加不同会话隔离、独立代次允许、快照末页、同值双位置、循环和混发拒绝及失败恢复用例。矩阵仅表示合成注册与禁用状态。

## 参考与许可

只研究公开设计。HealthDesk 原创源码沿用 Apache-2.0，未复制外部实现、引入依赖或主张厂商使用权。项目许可不推定覆盖 Wiki、品牌或第三方材料。

|公开来源|许可核对与取舍|
|---|---|
|[Open Wearables](https://github.com/the-momentum/open-wearables/blob/main/docs/dev-guides/how-to-add-new-provider.mdx)|[MIT](https://github.com/the-momentum/open-wearables/blob/main/LICENSE)，注册表产生能力矩阵|
|[Open Health Sync](https://github.com/soma-intelligence/open-health-sync/blob/main/docs/architecture.md)|[AGPL-3.0](https://github.com/soma-intelligence/open-health-sync)，连接器与处理分离，不采用服务器或原包存储|
|[Gadgetbridge](https://gadgetbridge.org/internals/development/project-overview/)|项目 AGPL-3.0-or-later，设备能力与连接生命周期分离|
|[openScale](https://github.com/oliexdev/openScale/wiki/How-to-support-a-new-scale)|[GPLv3](https://github.com/oliexdev/openScale)，独立型号处理器和目录，Wiki 未作为可复用代码|
|[Nordic BLE](https://github.com/nordicsemi/Android-BLE-Library/blob/main/BLE-COMMON.md)|[BSD-3-Clause](https://github.com/nordicsemi/Android-BLE-Library/blob/main/LICENSE)，薄传输和独立解析测试|
|[Health Connect](https://developer.android.com/health-and-fitness/health-connect/sync-data)|[站点默认](https://developers.google.com/terms/site-policies)文档 CC BY 4.0、示例 Apache-2.0，例外以页面为准。按类型增量、删除和过期重读|
|[Hitrava](https://github.com/CTHRU/Hitrava)|3.1.1 起 Non-Profit Open Software License 3.0，仅参考用户合法导出场景|

## 复现与证据

在仓库根准备 JDK 21、Python 3.12、bash、diff、sha256sum、unzip，GRADLE_HOME 指向已解压的 Gradle 8.11.1（bin.zip SHA256 f397b287023acdba1e9f6fc5ea72d22dd63669d59ed4a289a29b1a76eee151c6）。默认用内置 Kotlin 2.0.20，设置 KOTLIN_HOME 时 check.sh 改用指定编译器和 JVM 17 目标。两者均独立于 Android 工程。第三批 check.sh 先核对独立编码器样本和 Gradle 包中的 Jackson Core 2.16.1 摘要。单用 KOTLIN_HOME 时另用 JACKSON_CORE 指定同摘要 JAR。脚本离线读取三个固定 Git 对象，不修改检出。若缺少对象先取分支，仍以固定 SHA 为准。

```sh
git fetch origin fix/p5-m5-05e-cloud-ledger-20261228 feat/p5-m7-cloud-adapter feat/p5-vendor-sync-contract-20261228
mobile/health-source/check.sh
mobile/health-source/check-history.sh
python3 -B p0/verify_mobile_contract.py
```

历史测试在临时目录组合 05e contract 主源码、ScopeTest/WeightTest（含回执）、HcSdkEvidence、M7 和 vendor 测试源集，JUnit 4.13.2 共 76 项。首次本地探索用 jar 枚举失败且运行 0 项，不计通过，现脚本改用 unzip 并在枚举失败时退出。R0 独立校验 10 投影、26 非法批次、18 原始向量、5 wire、7 序列 30 次尝试。

红灯包括契约未定义、超限页仍调用来源、I/O 异常泄漏。另一次删除测试误用了旧游标，修正夹具并保留循环拒绝。check.sh 成功时输出合成矩阵。API fixture 用体重验证增量、脉搏验证历史快照。华为、OPPO 及荣耀预留路线始终不可用。未对硬件或真实许可计分。

05e 的 mobile/android 与 p0/hc05e 从 b7f4226 导出。bash gradlew --offline test 下载发行包连接失败，改用 curl 取得并核验上述 SHA，再于 mobile/android 运行 "$GRADLE_HOME/bin/gradle" --offline test，构建配置阶段缺 com.android.application 8.9.2，未执行 Android 测试。未运行 Windows、完整桌面 CI、模拟器、真机或正式供应商测试。
