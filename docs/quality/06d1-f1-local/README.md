# 06d1-F1 · D1a 普通病程与症状本机候选

分支 candidate/06d1-f1-local，冻结父 83333d71a1826aa2aafb276633886b7d0fee51c0，源码及证据 dfc2f2cc60c8daafd2764f16f23c7547faa5fb83。第二提交仅增加本文，最终 SHA 随交付回执提供。保持 M6 实验默认关闭，等待独立审查。

## 范围

对照 docs/P5-M6-ordinary-domain-{delivery-plan,sync-alignment}-20261229.md 及桌面 episode.rs、episode.ts、EpisodePage.vue。现有 CareStore 只承担既有 CareJournal 类型与测量证据，未给它增添虚构外链或修改旧编码。本切片复用成员库、手工来源、CareMoment、MemberGate.experiment 与 lease.commit，独立实验表 m6_episodes_event 仅首次写入创建。按成员、操作 ID、记录预期修订和上个操作核对，精确重试幂等，同操作异载荷冲突。事务内重放和追加，提交前再查租约与成员。沿用 verifyEmptyScope 表白名单拒绝非空实验库恢复。候选限制 1024 事件、单条 8 KiB、合计 4 MiB。

- 病程明确选择自行观察或来自就诊，后者只记录来源。开放结束日为空。日期严格限制 0001–9999，按桌面页面拒绝新录或更正的未来日期，按保存时当地日重放。结束日计入天数，未结束不填时长。
- 症状保留父记录、名称、当地日期和分钟、IANA 区、偏移分钟、原始 UTC 字符串、程度和备注。五档 unknown/mild/moderate/severe/gone 不推断。按共同子集拒绝缺区、无效区、跳时、非法偏移及非整分钟 UTC。重复分钟需选偏移，修改时间后重选。保留原时区与零小数位原文，重放使用原区及偏移。系统时区规则库版本差异仍需验证。排序按记录当地日、瞬间、ID，采用桌面页面规则，Rust 导出对 UTC 原文的字典序存在差异。
- 更正不能换类型或父病程。父作废隐藏有效子投影，保留子历史，父失效时禁止子变更。收窄、恢复及子恢复均复核范围。界面保留作废标识和修订历史。无就诊或复查写入、报告、外链、诊断、用药动作、公共日历、同步、网络、通知或权限扩展。

## 来源与验证

远端 test/p5-m6-d1a-episode-contract-20261229 为 aaa089d9536dba0569074384da2a2eca330abb49。fence.py 核验本目录四个历史输入文件和 16 个来源锁（9 个桌面文件、6 个 Android 文件、C2 合成类型）。桌面 32 位十六进制合成 ID 仅由测试适配为本机 UUID，未开放跨端映射。需本地保有历史 Git 对象，/tmp/deps 为 B1 锁定的 Kotlin/JUnit 依赖。以下从仓库根运行。

```bash
git archive aaa089d docs/quality/m6-d1a-contract | tar -x -C /tmp
git archive f90315f0 docs/quality/m6-c2-contract | tar -x -C /tmp
X=/tmp/docs/quality/m6-d1a-contract
H=/tmp/docs/quality/m6-c2-contract
K=mobile/android/m6CareLab/src/main/kotlin/org/healthdesk/care
node --experimental-strip-types $X/oracle.mjs "$PWD/p1/web/src/episode.ts" $X /tmp/dts
cmp /tmp/dts $X/evidence/ts-projection.out
cp=$(echo /tmp/deps/*.jar|tr ' ' :)
java -cp "$cp" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler -jvm-target 17 -no-stdlib -no-reflect -classpath "$cp" -d /tmp/oldep.jar $H/Types.kt $X/{Types,Candidate,Test,NativeMoment}.kt $K/CareTasks.kt
java -cp "/tmp/oldep.jar:$cp" d1a.TestKt $X /tmp/dkt
cmp /tmp/dkt /tmp/dts
```

历史 Kotlin 合同 132/132（含 14 项已有 Moment 观察），实际 TS 20 阶段和 11 项附加检查，两个 cmp 均退出 0。历史原生 Rust 未复跑。

```bash
M6_KOTLIN_DEPS=/tmp/deps bash docs/quality/06d1-f1-local/red.sh
M6_KOTLIN_DEPS=/tmp/deps bash docs/quality/06d1-f1-local/check.sh
M6_KOTLIN_DEPS=/tmp/deps bash docs/quality/06d1-f1-local/host.sh
for f in docs/quality/{06b1,06c1,06c2,06c4,06c3,06d1}-f1-local; do python "$f/fence.py"; done
node --experimental-strip-types --test p1/web/tests/{medication,cycle,oral,lifestyle,meals,episode,q6-episode-timeline}.test.mjs
python p0/verify_mobile_contract.py
python p0/verify_p5_plan.py
python -m unittest discover -s p0 -p test_android_ci_gate.py
git diff --cached --check
```

- 初版 check.sh 退出 1，49 项中 4 项失败，见 red.txt。red.sh 在临时目录用 red.patch 复现，退出 1，四项相同。中间一次编译失败见 compile-red.txt，已修复测试函数重名及 Kotlin 表达式语法。
- 最终 check.sh 退出 0，见 green.txt。JVM 51/51（既有 45 加 D1a 6），包括跨时区重放、同瞬间排序、损坏载荷、事件和总字节边界。56 项共同字段、20 步编解码后记录头及有效投影检查，TS 轨迹逐字相同，SHA256 792fada92347dc9834b851661ed822c11a651c436e16f724ea1e7d61fedf4a69。周期 14、口腔 15、生活 34 行、餐次 16 步旧投影通过。
- host.sh 退出 0，host-green.txt 记录 6 组宿主替身。初接线 C1、C2、C4、C3 四道围栏退出 1，见 fence-red.txt。只在 C3 hooks.py 增加 D1a 前置还原，核对 3 文件各处锚点和全部 7 处新增内容，逐字还原冻结父后沿用原检查。六道围栏分别退出 0，双语各 36 项，默认源未变。
- Node 27/27、移动合同、P5 计划 50 项、Android CI 门静态单测 34/34、暂存差异空白检查均退出 0。

## 后续门

未执行 Android 构建、真实 Compose、SQLCipher、MemberGate 授权、设备或远端 CI。M6EpisodeNativeTest 仅供批准的专用测试安装使用合成 attach，待验建表及追加回滚、成员隔离、关闭重开、非空恢复拒绝和旧账本隔离。后续独立验证真实 A/B/A、锁页草稿清理、前台折叠布局、时间规则版本及满库性能。D1b 与权威关系仍关闭。

## 变更路径

```text
docs/quality/06c3-f1-local/hooks.py
docs/quality/06d1-f1-local/EpisodeProjection.kt
docs/quality/06d1-f1-local/EpisodeSmoke.kt
docs/quality/06d1-f1-local/check.sh
docs/quality/06d1-f1-local/compile-red.txt
docs/quality/06d1-f1-local/fence-red.txt
docs/quality/06d1-f1-local/fence.py
docs/quality/06d1-f1-local/fields.tsv
docs/quality/06d1-f1-local/green.txt
docs/quality/06d1-f1-local/hooks.py
docs/quality/06d1-f1-local/host-green.txt
docs/quality/06d1-f1-local/host.sh
docs/quality/06d1-f1-local/oracle.mjs
docs/quality/06d1-f1-local/red.patch
docs/quality/06d1-f1-local/red.sh
docs/quality/06d1-f1-local/red.txt
docs/quality/06d1-f1-local/source-lock.tsv
docs/quality/06d1-f1-local/timeline.tsv
mobile/android/app/src/m6Lab/kotlin/org/healthdesk/preview/EpisodePanel.kt
mobile/android/app/src/m6Lab/kotlin/org/healthdesk/preview/EpisodeRepository.kt
mobile/android/app/src/m6Lab/kotlin/org/healthdesk/preview/EpisodeState.kt
mobile/android/app/src/m6Lab/kotlin/org/healthdesk/preview/ManualMeasurements.kt
mobile/android/app/src/m6Lab/kotlin/org/healthdesk/preview/ManualState.kt
mobile/android/app/src/m6Lab/kotlin/org/healthdesk/preview/MeasurementUi.kt
mobile/android/app/src/m6Lab/res/values-zh/episode.xml
mobile/android/app/src/m6Lab/res/values/episode.xml
mobile/android/app/src/m6Test/kotlin/org/healthdesk/preview/M6EpisodeNativeTest.kt
mobile/android/m6CareLab/src/main/kotlin/org/healthdesk/care/EpisodeCodec.kt
mobile/android/m6CareLab/src/main/kotlin/org/healthdesk/care/EpisodeRules.kt
mobile/android/m6CareLab/src/test/kotlin/org/healthdesk/care/EpisodeContractTest.kt
docs/quality/06d1-f1-local/README.md
```
