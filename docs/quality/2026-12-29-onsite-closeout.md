# HealthDesk · 2026-12-29 晚间验收证据与阶段收尾

本次为**主线文档归档**，并非新的产品代码合并、发行批准或全量验收通过。来源为冻结产品 `f50aacf25121cc007ac95fa923b6a50aa2444809`、历史合并/CI、独立合成测试原始日志的核验摘录及实际 VM 回执。原始候选和失败记录保持不变；本次范围不包含桌面运动工作台、健康知识库、日用版构建或发行操作。

## 一、已进入主线的源码与门禁

- M1–M4 [PR #19](https://github.com/ybochuan/HealthDesk/pull/19) 已合入 `3a028883af3fdcb542fd90e47a155d7b21e8b132`；M5–M7 [PR #20](https://github.com/ybochuan/HealthDesk/pull/20) 已合入 `cae76e58754a0efd96514ecf2ce5a293b0126c17`。上列冻结 main 相较后一提交仅 PROGRESS.md 7 行，不等同实际厂商、手机或端到端已开放。
- Android 独立 CI [PR #21](https://github.com/ybochuan/HealthDesk/pull/21) 合并 `f5d10138`，[run 52360423068](https://github.com/ybochuan/HealthDesk/actions/runs/52360423068) 5/5 jobs；[PR #22](https://github.com/ybochuan/HealthDesk/pull/22) 合并 `2d732ca3`，[run 52368486007](https://github.com/ybochuan/HealthDesk/actions/runs/52368486007) 5/5。PR20 [run 52369714173](https://github.com/ybochuan/HealthDesk/actions/runs/52369714173) 11/11 jobs，八 app/test APK 构建矩阵及计划、JVM共享契约、汇总。实际测试 merge tree `dc84803c742e7cc7e3190a4a9eeb5de410a1087a` 与已合产品 cae76e5 相同。静态门禁结项不等于真机、厂商 SDK 或签发；此前红灯记录不删。
- D6 三个已核实祖先 `a3517d94bd3e9c74d83afcc851a3fc77e12c6147`、`4f93ae7571f1ae2f76b684a51c7b81011d5f9366`、`f0fdf662cdf2a6f7d884f5fd4af4bf9efdcb3b88` 已在 main，无需重复合并。参见[真实隔离Windows升级记录](d6-guest-r2-actual-20261228.md)：0.1.2→0.1.3 真实签名/拒绝篡改/安装自动重启及无更新复查通过；合成档案升级前后对账、余控制项及正式发行待验。不得据此改变日用版更新渠道。

## 二、H8/H9/T08 Android 实际原生合成验收

Android API36 两种页型、专用合成 AVD、同 suite 固定 app/test APK 和 signer。以下只计正式方法，额外 guard 不重复计入。没有真实健康数据、授权、厂商、设备或跨端 wire。
| 专项 | 4KB | 16KB | 总计 |
|---|---:|---:|---:|
| H8 source evidence | 8/8 | 8/8 | 16/16 |
| H9 native read proof | 9/9 | 9/9 | 18/18 |
| T08 old archive rejection | 3/3 | 3/3 | 6/6 |
| **合计** | **20/20** | **20/20** | **40/40** |

| 专项 | 4KB capture SHA256 | 16KB capture SHA256 |
|---|---|---|
|H8|`5c7c5ac50574e5e4f0f63f5ff7532898861e141d9ae7d613970f4fc4f8325ced`|`3eb133739ccb9687ca64a1142f18d00d0170ed9ed887af922e91da8c5f04590a`|
|H9|`8aed117430f5813843010b4d4b5d0cbb7f8f46aa47d0fbce72662ceb76ab0a89`|`3844602dd2c623be04e088908ddd741d20af044c0f86ed5b2977e12fefac3d27`|
|T08|`cf48e321cbdc4d30a69556d079ba0f25193520d51c868052a82ccd25e1ea1608`|`b0f8c3c870b1be163aa9b5b50fb5d6e7df89d758bd31ee260a0b06af4e07f3e8`|

H8 原 checker 与 R2 parser 35/35；R2实际修订尚未提交，旧 capture plan 不替代实际复验。H9 前后独立 guard 4/4；H9 fixture 防误写安全 R2 9/9，旧12项11/12、Windows symlink 权限不足1项，见[安全记录](od1-h9a-native-overlay-20261229/HOST-SAFETY-R2.md)，其可执行测试留在独立候选。T08 前后 guard 4/4，系统合成凭据窗口实证均小于30秒；T08只证明负向拒写及历史保全，不代表非空档案正向升级或 M8 发布。

保留候选（不全支合并、不把 Kotlin overlay/测试资产注册产品）：[H8 checker 4ab5b29](https://github.com/ybochuan/HealthDesk/commit/4ab5b29ab39cdc9997a560d34972eec05e6870fe)、[H8 host plan d05c2c9](https://github.com/ybochuan/HealthDesk/commit/d05c2c90ef45f194a985c5914f808ba59d6981b0)、[H9 安全 R2 940eecb](https://github.com/ybochuan/HealthDesk/commit/940eecbb5663ef45905ab43e886961b536bb14ed)、[T08 9915883](https://github.com/ybochuan/HealthDesk/commit/9915883c0de78417088b232faf4fd779875af02b)、[被动证据 c074187](https://github.com/ybochuan/HealthDesk/commit/c07418715893b7b5570563314224c1c819710e7a)。原始日志留在隔离本地工作目录，正式 Windows H9 0/1、实际 wire 未验。

## 三、H9 Linux Rust + SQLCipher 原生辅助证据
[独立真实接收测试记录](od1-h9-desktop-receiver-prep-20261229/linux-native-auxiliary-evidence.md)：固定源码272/272、真实 SQLCipher链接，单项1/1，R3 9/9（原8项加相同H9复跑，不是10条独立用例）。仅证明受控合成输入下原生 Core 接收、原子回执、无重复和重开回放。Windows正式0/1、真实授权/传输/ACK未证。原候选工具 [29c7bf6](https://github.com/ybochuan/HealthDesk/commit/29c7bf6666397bd6f2b430a33d1c438602671ae0) 与 Windows计划 [96d47d9](https://github.com/ybochuan/HealthDesk/commit/96d47d973d1945a748c939166bd66dabeb28811b) 留独立候选。源行24/24及显示投影22/22属于合成契约，不等同原生互通；保持 source/save/send/receive/confirm 分别授权，旧CANCELLED不得授权同任务重发。

## 四、桌面 CI PR #23（BLOCKED）
[PR #23](https://github.com/ybochuan/HealthDesk/pull/23) head `45dccf89a99db6b24664862816da1299ca13f3a3`，冻结 merge tree `49cad3d0ca4bd7ea5a2920927926d80444330e99`。[Hosted Windows run 52472956444](https://github.com/ybochuan/HealthDesk/actions/runs/52472956444)：impact、Web contract、Rust default、isolated、P4成功，Release/aggregate失败。原体量与57m36s耗时不是全绿后性能。 [Android run 52472956440](https://github.com/ybochuan/HealthDesk/actions/runs/52472956440) 11/11。

实际同树本机零feature Release：lib676 pass/6 ignored、bins57/57、真实链接、DirectML与OCR/pre-provenance通过。首轮断网VM 541/541，Node19/19、diag6/6、OCR通过，启动0xC0000135。guest 实际缺4个标准CRT；原NSIS/D6安装契约在EXE旁带 app-local 四文件，不需要System32安装。

复验同一 EXE/DirectML，四已验官方微软签名CRT，新的只读介质547/547，正式19/19、诊断6/6、OCR通过；实际登录窗口出现，隔离token已消费，accounts/profile创建，前后所有构件SHA一致。原 DLL loader故障越过，但 CDP readiness 158次transport-error/80.014s，正式smoke BLOCKED、post未执行，不能宣称通过。ISO SHA256 `cf6d526b5cedb6d56004974b93b6ea89fe383c59bf0e1997a70c6c6fbb417f1f`；manifest `5ef5fa54109e5a03e8a41a1f5969ceae67347c19c11b3bd273d2bb69cfb3e8c1`；EXE `94a6b2c9b6d6ffb723563d15e6ad50cd45acb68c2a8d2bb3d30b880203153930`、DirectML `9c9e6d822561c6c41b90e6994b3e8857cf1d66dbfb1e0c4c799c7c89b4e92da1`。根因未确证，远端同阶段断言失败不是ready成功。只在独立断网合成环境增强测试侧脱敏阶段诊断与运行时版本/进程状态布尔证据，保持生产devtools关闭、时限和全部原门禁不变；不暴露端点、路径、token或用户资料，不以窗口可见替代正式验收。PR23/旧PR18不得强合。

## 五、手机剩余七域及独立私密专题设计归档
以下四份保持来源 Git blob 原样，内容基线/“未合并”措辞为设计当时历史，最新M1–M7主线见第一节；不得将设计、合成合同或测试草案标记产品完成。
- [普通七域计划](../P5-M6-ordinary-domain-delivery-plan-20261229.md) 与[桌面/手机对齐](../P5-M6-ordinary-domain-sync-alignment-20261229.md)；来源 `234b591b08c1f432fedb05e515007f8604f6b848`。原生B1候选3项未跑；逐域真实实现、UI、持久化、同步仍待。
- [06f独立专题](../P5-M6-06f-private-health-plan-20261229.md) 与[独立交换/验收](../P5-M6-06f-private-health-alignment-v2-20261229.md)；来源 `7456061ab2e31614e299505aa6e5d7d45688c9d0`。合成契约不等同私密原生、授权、备份或同步完成。普通和私密保持独立授权、密钥及恢复，历史文档不授生产权限。

本归档不修改任何产品源、测试工具、依赖、CI、设备/权限或安装配置。完整候选源码、失败证据保持可追踪，后续精确候选及对应验收获得实际通过证据才可进一步整合。