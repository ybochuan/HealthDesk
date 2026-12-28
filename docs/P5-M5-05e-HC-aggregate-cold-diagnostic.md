# P5 M5 05e — Health Connect 日聚合冷启动专项诊断（合成验收）

日期：2026-12-28。冻结基线：b7f422619aef3fff37c2aed776514a12c32821ea。本文仅记录合成 Android 16 SDK 实证，不改变正式聚合、账本、权限模型或现有门禁。诊断类只用于明确 opt-in 的独立合成测试 APK，不进入日用主线。

## 结论

1. 账本原生 7/7、既有相关原生 49/49；原 RED 单测及离线严格构建（contract 46/46、lint 0 errors）已通过。
2. 首个历史专用合成 AVD 的 fresh / denied / revoked 通过；原 seeded gate 两次 RED，均在 HcEmulatorTest.kt:121（stepAggregateGaps expected 0, actual 2），发生在 delta 注入前。重启后独立 SDK 诊断确认两日 aggregate 恢复；原冻结 APK 和原 seeded gate 随后的首次完整复验 exit 0，执行唯一首次 delta，验证版本/删除/检查点/0 与 1234 合成数值及来源待审断言。
3. 第二个全新独立 4KB 合成 AVD（API36 x86_64，extension17）重复了相同 RED；不依赖 HealthDesk 账本的 SDK 诊断证明两个合成原始步数分段已存在，但默认 aggregate 与明确合成 writer origin 的 aggregate 均不含 count metric 且 dataOrigins 为空。随后同一 fixture 受控重启（未再注入初始或增量记录）后，两种 aggregate 均恢复，metric present、source count=1 且来源为已知合成 writer。
4. 已证实问题位于真实 SDK aggregate 响应上的暂时缺口，不是应用将现成 aggregate 错算为零，也不是按 writer 过滤即可解决。**尚未证明重启导致恢复**：运行时间、授权生命周期和平台服务状态同时改变；未确证底层平台实现根因。稳定性门禁仍 RED，不得把历史完整成功或诊断测试 OK 等同于冷启动闭环通过。

## 独立空间、时间与结果

两个 AVD 互相独立、专用合成，不连接、读取或操作任何实际手机。第二个完整冷启动由本机已有 Android 16 Google APIs x86_64 系统镜像执行；不下载镜像、不使用快照、不 wipe、不改变历史 AVD。全新空间启动前没有三个合成 APK；分别安装后从 AVD 回读二进制并验证 SHA256。

|事件|UTC|结果|
|---|---|---|
|全新 AVD boot completed|冷启动耗时 42.5287s|SDK36 / 4096-byte page|
|原 fresh 控制脚本开始|11:12:45.294|denied 1/1、fresh 1/1，exit0|
|原 fresh 结束|11:13:01.974|首次且唯一 initial seed，读取105体重、1睡眠、两步数分段；已有两聚合缺口，不补值|
|原 seeded 开始|11:13:02.268|fresh 结束后约0.29s|
|原 seeded 结束|11:13:07.713|RED：line121 expected 0 actual 2；exit1，未触发 delta|
|冷态只读诊断开始|11:13:37.870|距RED约30s，1/1，exit0|
|撤权验证、关机|11:13:49.965|revoked、denied 均1/1 exit0；停机exit0|
|同一 AVD 再启动|耗时21.4188s|保留同一 fixture、无重 seed/delta|
|重启态只读诊断开始|11:15:45.074|仅 READ_STEPS 授权，1/1 exit0|
|最终撤权/还原原测试/停机|11:15:53.693|denied 1/1 exit0，停机exit0|

只读诊断输出仅为布尔值及计数，不输出测量值、具体记录、真实账号或身份。每次诊断先核验七个完整 UTC 日的分段来源/合成 clientRecordId，必须恰为前天与昨天各一条；超出 fixture 即停止。随后分别直接请求 SDK 的默认 StepsRecord.COUNT_TOTAL aggregate 和显式已知合成来源 aggregate，不经过正式账本。

|日范围|raw segments|冷态默认 metric/sourceCount|冷态过滤 metric/sourceCount|重启后默认 metric/sourceCount|重启后过滤 metric/sourceCount|
|---|---:|---|---|---|---|
|前7至前3日（各日）|0|false/0|false/0|false/0|false/0|
|前2日|1|false/0|false/0|true/1|true/1|
|前1日|1|false/0|false/0|true/1|true/1|

后两日恢复后的默认与过滤来源均为原合成 writer。此测试通过只代表诊断观测成功，不代表原 seeded gate 或生产聚合通过。

## 证据绑定（SHA256）

|证据|SHA256|
|---|---|
|冻结 reader APK|d1c12b7b1744a8549b0867c87f37c8ddbeee131d3a0707020d517bbb19d3c7fc|
|冻结 test APK|474ba526b9a7347cbaa6b8ae815558f621a7049061cd3dba816d097c02a1f42e|
|独立 synthetic writer APK|3aba131860c46cc6692f8fdf969e79ed03a6a37c8a3812050fecdb37d2346561|
|诊断 test 源文件|aaab83fb8b1eeab1b3d7253df7635527aaa8c8b12d0fe63c25bbaade3b3d0f6c|
|诊断 test APK|4c7005e6266706539525917469af6c496a143b0a27fe2dc2ae05f321329cc8ad|
|reader/test 签名证书|c405ac6d126d271b558bab42533564a4ddd94204c577d26ff00a927d727389bd|
|原始第一次验机证据摘要|a0c4ee30213480f26faa5d0a6abb133387777c324d6919b2c1c9c1632a966931|
|历史 AVD 恢复后完整 seeded log|55e954697d032f6057e6072d7ea93bdce799086fca07f4b16223b80b3a9c6eb6|
|历史 AVD 独立诊断/续验摘要|9da6215760227fa26866a41429359fcf8d9903cb087a346289c1da47e27bbd18|
|冷态 fresh log|8a53e836827cff4dc729600b03d4fe3873c68ab87ac8d31a95ee933dc23fbe69|
|冷态 seeded RED log|20cb844b784f2c6ddb3320a0b585d3395aa142f7b84130afd1630ce558ebb914|
|冷态直接 SDK diagnostic log|a12231b845613375d5b688c3dc42c7d6cdee8a7a2bf0fc888f5726ebe9499444|
|重启后直接 SDK diagnostic log|6c136c8fcb7a574d5fbbd19078de2cc63ff2c3407b8113e39bf8b2451b6d17c|
|冷启动专项时间线|226f7e3ad48c9255b1793510dbaa94ad00c477bd4a4cb5d729bb4427709fd608|
|冷启动专项证据摘要|aea459ba3bb92501a77830e050b09790aee1eb23f929d5a779733f18d415839a|

原 check.py SHA256：8db1759dfb1d5e75d892242e33fe92652a35ed9a69a1d7cc70f8f6fa99d17d20。第二个合成 AVD 的本地副本只替换 AVD 名称与对应 emulator 端口，逆替换核对原脚本文本完全一致，未改变 gate/断言/seed 流程；副本 SHA256 a953f5e86e95414c9a38920e1fbd93d35a6011b2305f6b21319db1aa41cde1e9。日志、APK 和 AVD 数据均留在本地隔离证据目录，不进入仓库。

## 诊断复现及边界

- 仅在专用合成 AVD 以严格离线依赖验证、单 Gradle worker 构建 m5Hc test APK；正式 app 二进制 SHA 与冻结版本完全相同。
- 先从全新隔离合成空间运行原 fresh 一次，再运行原 seeded 一次；记录实际时间与退出码，任一失败禁止重复 seed。原 seeded 断言不改。
- 原始 fixture 已生成并且诊断前确认 AVD 身份、原 reader/writer 哈希与 SDK/ABI/页大小后，才运行 HcAggregateDiagnosticTest#seededAggregateVisibility；必须明确传入 synthetic05eDiagnostic=existing-seed-only。仅临时授权测试 READ_STEPS；诊断不使用写权限、不调 fixture 注入、不打开账本。
- 诊断后恢复原 test APK，撤权并用原 denied 测试验证。重启对照仅同一 AVD、同一 fixture，**禁止再次注入 initial/delta**。若不存在精确已知合成来源，停止而不读取真实环境。
- 当前仅 API36 4KB 合成验证。16KB 镜像未就绪，真实 OPPO/供应商接入及物理设备业务数据都不在本次覆盖范围。

## 后续设计建议（非本次实现）

保留现在的 fail-closed：有可见原分段但 aggregate metric 和 dataOrigins 空，应明确标记 aggregate gap / 待审或平台暂未给出日汇总，独立于真正无分段的 noRecord；不得将分段相加、补零、用单一 writer 过滤结果替代默认平台聚合。SDK_AVAILABLE、权限 READY、OS boot completed 都不足以证明每日 aggregate readiness。允许用户在明确授权边界下手动重新同步，不触发盲重试或后台无限循环；在新的独立复现实验控制等待时间与授权状态，确认更底层原因后再评估针对性产品修复，并坚持先RED后GREEN、原 gate 不放宽。当前分支仅用作诊断证据，不宣称冷启动稳定性修复。
