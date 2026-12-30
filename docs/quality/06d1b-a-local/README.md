# 06d1 D1b-A · 普通成员无外链就诊与既有复查计划

分支 candidate/06d1b-a-local，冻结父 ac6b944e65df830f19f5caae585762dec074983c，源码与测试 27a281bbc886f6b4f132f78055aa4fd002377b8f。第二提交仅增加本文，最终 SHA 由交付回执提供。默认关闭，停在源码审查。

## 对照和范围

对照 docs/P5-M6-ordinary-domain-{delivery-plan,sync-alignment}-20261229.md、p1/core/src/{encounter,follow}.rs、p1/web/src/{EncounterPage.vue,encounter.ts,follow.ts,calendar.ts}。新围栏逐字核验上述六个桌面文件与冻结父一致。仅使用固定合成记录测试。

- 就诊按当地日记录，使用 0001–9999 共同日期范围，按桌面页面拒绝新增或更正未来日期。医院、就诊原因必填，医院、科室、医生各 120 码点以内且无控制符。就诊原因、诊断、建议、复诊、备注各 2000 码点以内，保留换行、空白和空值，拒绝 NUL。只照录，不分析。复诊文字不创建计划。
- 复用 D1a 按成员、记录修订、父操作、操作 UUID 的写入与重放模式。相同操作同载荷幂等，异载荷拒绝。更正须有内容变化，作废与恢复只换状态，保留历次原文、手动来源与时刻。独立实验表 m6_encounters_event 仅在写入时创建。MemberGate 实验租约、提交保护、Room 事务内重放及二次授权检查均为源码候选。限 1024 条事件，单条 64 KiB，合计 4 MiB。现有非空恢复白名单不放宽。
- 就诊页可打开已有 FollowPanel，无参数传递。原 CareStore、FollowWorkspace、FollowPanel 和 facts() 均未改。继续由用户手动新建、延期、忽略、恢复复查。桌面 expected 按计划计算，手机仍用整个 CareBook 的 CAS 和父操作，交错计划不能复用过期快照。桌面忽略和恢复的 reason 为空，手机额外保留本机操作原因。延期保留原始计划原因。原手机页面按日志顺序展示，测试按桌面状态与到期日排序后核对，未声称列表布局、顺序或跨端协议等价。
- EncounterRow 无链接字段。D1b-B 关闭，不接 D1a、报告、用药或其他域的权威证明。不完成复查，不启用通知、同步、共享日历、网络或新权限。日期键仅在测试中与桌面比较。

## 证据

仓库根目录执行。/tmp/deps 使用 B1 清单锁定且与 Android verification-metadata 对照的 10 个 Kotlin/JUnit 依赖，历史围栏依赖旧 Git 对象。

```bash
export M6_KOTLIN_DEPS=/tmp/deps
bash docs/quality/06d1b-a-local/red.sh
bash docs/quality/06d1b-a-local/check.sh
bash docs/quality/06d1b-a-local/host.sh
for f in docs/quality/{06b1,06c1,06c2,06c4,06c3,06d1,06d}-f1-local docs/quality/06d1b-a-local; do python "$f/fence.py"; done
node --experimental-strip-types --test p1/web/tests/{medication,cycle,oral,lifestyle,meals,episode,q6-episode-timeline,reports,report-import-safety,encounter,follow,calendar}.test.mjs
python p0/verify_mobile_contract.py
python p0/verify_p5_plan.py
python -m unittest discover -s p0 -p test_android_ci_gate.py
git diff --cached --check
```

- 初版 check.sh 退出 1，60 项中 3 项失败，见 red.txt。日期与必填、原文边界、无变化更正失败。旧 56 项和复用复查用例直接通过。red.sh 在临时目录应用 red.patch，复现 60 项中 3 项失败，预期退出 1。
- 最终 check.sh 退出 0，green.txt 记录 JVM 61/61，新增 5 项，包括编码后重放、来源隔离、载荷损坏、事件和字节限额。trace.txt 两次就诊与两份计划交错 12 步。实际 encounters、plans、calendarIndex 和手机投影对照逐步核验九字段、操作历史、版本、作废状态、原计划原因及日期键，cmp 退出 0，SHA-256 为 08ad53892d1afc8894293671b7667784bb7974f771ba1c3a4d1baa12fb8e9386。既有周期 14、口腔 15、生活 34 行、餐次 16、病程 20、报告 15 步回归通过。
- host.sh 退出 0，host-green.txt 记录八组宿主替身。覆盖草稿取消、过期编辑、原文保留、状态清理、拒绝读取和内存行重放。MaterialStub 与 RuntimeStub 仅提供编译签名，不执行 Compose 生命周期。
- 共享接线初次使 C1、C2、C4、C3、D1a、D0 旧围栏退出 1，见 fence-red.txt。仅调整 D0 测试适配器，逐处核验并移除三文件七处新增接线，另精确列出九个新增 Android 路径。最终八道围栏分别退出 0，双语各 24 项。Node 58/58、移动合同、P5 计划 50 项、Android CI 静态门单测 34/34、暂存差异检查均退出 0。

## 后续门

未运行 Android 编译、真实 Compose、Room、SQLCipher、MemberGate、设备、Rust 或远端 CI。下一步仅在批准的专用隔离安装执行 M6EncounterNativeTest 合成测试，检查建表及追加撤权回滚、成员隔离、非空恢复拒绝、重开与独立计划。合成 attach 不证明真实权限。另需真实 A/B/A 切换、后台锁定和草稿清理、满库性能及多行输入验收。D1b-B 须待同成员真实权威和精确版本验证后另行审查。

## 变更路径

```text
docs/quality/06d-f1-local/fence.py
docs/quality/06d-f1-local/hooks.py
docs/quality/06d1b-a-local/EncounterProjection.kt
docs/quality/06d1b-a-local/EncounterSmoke.kt
docs/quality/06d1b-a-local/MaterialStub.kt
docs/quality/06d1b-a-local/RuntimeStub.kt
docs/quality/06d1b-a-local/check.sh
docs/quality/06d1b-a-local/fence-red.txt
docs/quality/06d1b-a-local/fence.py
docs/quality/06d1b-a-local/green.txt
docs/quality/06d1b-a-local/hooks.py
docs/quality/06d1b-a-local/host-green.txt
docs/quality/06d1b-a-local/host.sh
docs/quality/06d1b-a-local/oracle.mjs
docs/quality/06d1b-a-local/red.patch
docs/quality/06d1b-a-local/red.sh
docs/quality/06d1b-a-local/red.txt
docs/quality/06d1b-a-local/trace.txt
mobile/android/app/src/m6Lab/kotlin/org/healthdesk/preview/EncounterPanel.kt
mobile/android/app/src/m6Lab/kotlin/org/healthdesk/preview/EncounterRepository.kt
mobile/android/app/src/m6Lab/kotlin/org/healthdesk/preview/EncounterState.kt
mobile/android/app/src/m6Lab/kotlin/org/healthdesk/preview/ManualMeasurements.kt
mobile/android/app/src/m6Lab/kotlin/org/healthdesk/preview/ManualState.kt
mobile/android/app/src/m6Lab/kotlin/org/healthdesk/preview/MeasurementUi.kt
mobile/android/app/src/m6Lab/res/values-zh/encounter.xml
mobile/android/app/src/m6Lab/res/values/encounter.xml
mobile/android/app/src/m6Test/kotlin/org/healthdesk/preview/M6EncounterNativeTest.kt
mobile/android/m6CareLab/src/main/kotlin/org/healthdesk/care/EncounterCodec.kt
mobile/android/m6CareLab/src/main/kotlin/org/healthdesk/care/EncounterRules.kt
mobile/android/m6CareLab/src/test/kotlin/org/healthdesk/care/EncounterContractTest.kt
docs/quality/06d1b-a-local/README.md
```
