# 06d-F1 / D0 普通成员报告确认 · 受限合成候选

分支 candidate/06d-f1-local，冻结父 08b6894e55a63d160da22242d891ed9b7ec8fd08，源码与证据 58d74db8043e247421249fd6e28bb995a622777a。第二提交仅新增本文，最终 SHA 见分支交付回执。M6 实验默认关闭，停在源码审查点。

## 交付边界

对照 docs/P5-M6-ordinary-domain-delivery-plan-20261229.md、docs/P5-M6-ordinary-domain-sync-alignment-20261229.md、p1/core/src/{reports,ocr}.rs 和 p1/web/src/{reports.ts,reportReview.ts,Reports.vue}。桌面真正报告依赖原始 PDF、摘要、原件验证和事务。此处仅在内存演练一份固定的 UTF-8 合成文本。D0-synthetic.txt 是样例标签，无路径、外部原件、文件输入或真实 OCR。摘要取自五行实际样例字节，原文和审核字段分开展示。摘要不证明媒体授权、PDF 或真实报告来源。

- 每次打开成员库，首次读取样例时生成独立文档 ID，同一会话反复读取复用该文档。原文四个候选加一个限定的手动标注位，第三页识别失败为合成状态。无媒体导入接口，未实现多文件去重。候选、缺日期、失败状态均不产生确认结果。待核缺日期仅在有置信度时允许。跳过完整保留原行，不能再审核或修订。桌面 currentResults 给跳过项 UI 版本 1，按 Rust result 语义保留无确认版本。
- 初审无虚构操作 ID。首次确认产生第 1 版，后续逐行校验操作 UUID、expected、父操作和原因。旧版本及同操作异载荷拒绝，完全相同修订重试幂等。作废隐藏有效结果，恢复保留当前值和历史。首次审核和后续更正均固定文档、摘要、索引、page、rect 和 confidence。比 Rust 初审校验更严格。每项保留 metric/date/value/unit/context/range/flag 原文，数值按十进制字符串处理，空值、原报告未提供、明确零值分开，不解析参考区间、不生成医学解释。
- 仅当前打开成员的 ManualStore 持有 ReportSession。复用实验 MemberGate 和 lease.commit 接线，来源由 Slot 决定，检查成员及租约，校验完整不可变新快照后在同步方法内一次替换。最多 1024 次审核或修订。关闭成员后新会话无历史。无新增表、持久化、备份或恢复行为，已有非空恢复拒绝规则未改。本阶段不具备崩溃恢复或真实库原子写入证据。
- 仅测试适配器按 metric、unit、context 比较分组。应用无趋势、首页、日历、跨域、D1b、同步、网络、通知、权限、媒体或 OCR 接入。

## 可复查证据

已用 git fetch 和 git ls-remote 核对 test/p5-m6-d0-report-contract-20261229 为 5f62825f308294e601897238c7b5599d8932f79e。围栏逐字核对四个历史输入与脚本、10 个桌面文件、Android 依赖元数据、独立 C2 合成类型共 12 项来源锁。需保留历史对象和 B1 清单的 10 个依赖。以下命令从仓库根执行。

```bash
git archive 5f62825 docs/quality/m6-d0-contract | tar -x -C /tmp
git archive f90315f0 docs/quality/m6-c2-contract | tar -x -C /tmp
Z=/tmp/docs/quality/m6-d0-contract
H=/tmp/docs/quality/m6-c2-contract
node --experimental-strip-types $Z/oracle.mjs "$PWD/p1/web/src" $Z /tmp/d0ts
cmp /tmp/d0ts $Z/evidence/ts-projection.out
cp=$(echo /tmp/deps/*.jar|tr ' ' :)
java -cp "$cp" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler -jvm-target 17 -no-stdlib -no-reflect -classpath "$cp" -d /tmp/oldreport.jar $H/Types.kt $Z/{Types,Candidate,Test}.kt
java -cp "/tmp/oldreport.jar:$cp" d0.TestKt $Z /tmp/d0kt
cmp /tmp/d0kt /tmp/d0ts
```

历史 Kotlin 198/198（122 行状态、15 阶段、29 元数据等），TS 和两次 cmp 退出 0。中断恢复后重跑历史 JAR、实际 TS 和对照均退出 0。未执行历史 Rust。

```bash
export M6_KOTLIN_DEPS=/tmp/deps
bash docs/quality/06d-f1-local/red.sh
bash docs/quality/06d-f1-local/check.sh
bash docs/quality/06d-f1-local/host.sh
for f in docs/quality/{06b1,06c1,06c2,06c4,06c3,06d1,06d}-f1-local; do python "$f/fence.py"; done
node --experimental-strip-types --test p1/web/tests/{medication,cycle,oral,lifestyle,meals,episode,q6-episode-timeline,reports,report-import-safety}.test.mjs
python p0/verify_mobile_contract.py
python p0/verify_p5_plan.py
python -m unittest discover -s p0 -p test_android_ci_gate.py
git diff --cached --check
```

- 初版 check.sh 退出 1，red.txt 保留旧 51 项通过、新增 4 项失败的现场。red.sh 在临时目录应用 red.patch，恢复后复现退出 1，55 项中同样 4 项失败。该退出为预期。
- 最终 check.sh 退出 0，green.txt 记录 JVM 56/56，含新增 5 项。共同规则 61 行分别按候选和确认校验 122/122。真实 reports.ts 的 15 步全头、待核和分组轨迹逐字一致，SHA-256 f4bfd7629bc393595c3fab8b5d39975dc605ae1864ff775d672a1d941805c3c9。周期 14、口腔 15、生活 34 行、餐次 16 步、病程 20 步旧对照通过。
- host.sh 退出 0，host-green.txt 记录七组宿主替身，含显式审核、跳过、修订、冲突、成员隔离、撤权与无写入。初次接线后五个旧围栏退出 1，见 fence-red.txt。仅在 D1a 的 hooks.py 前置检查并剥离三文件共七处新增接线，逐字还原父版本。最终七道围栏各退出 0，双语各 35 项，默认源不变。
- 桌面 Node 46/46、移动合同、P5 计划 50 项、Android CI 静态单测 34/34、暂存区空白检查均退出 0。

## 后续门

M6ReportNativeTest 仅供批准的隔离合成安装，未运行。Android 编译、Compose、真实 MemberGate 撤权及锁页、Room、SQLCipher、设备和远端 CI 未验。后续需要独立审核原件选择授权、内容真实性、PDF 与照片分型、摘要去重、二进制加密持久化、原件与元数据原子提交及中断恢复、非空库保护、OCR 及人工逐项回看，方可讨论真实报告。此阶段仅供审查。

## 变更路径

```text
docs/quality/06d-f1-local/ReportProjection.kt
docs/quality/06d-f1-local/ReportSmoke.kt
docs/quality/06d-f1-local/check.sh
docs/quality/06d-f1-local/fence-red.txt
docs/quality/06d-f1-local/fence.py
docs/quality/06d-f1-local/green.txt
docs/quality/06d-f1-local/hooks.py
docs/quality/06d-f1-local/host-green.txt
docs/quality/06d-f1-local/host.sh
docs/quality/06d-f1-local/oracle.mjs
docs/quality/06d-f1-local/red.patch
docs/quality/06d-f1-local/red.sh
docs/quality/06d-f1-local/red.txt
docs/quality/06d-f1-local/rows.tsv
docs/quality/06d-f1-local/source-lock.tsv
docs/quality/06d-f1-local/timeline.tsv
docs/quality/06d1-f1-local/hooks.py
mobile/android/app/src/m6Lab/kotlin/org/healthdesk/preview/ManualMeasurements.kt
mobile/android/app/src/m6Lab/kotlin/org/healthdesk/preview/ManualState.kt
mobile/android/app/src/m6Lab/kotlin/org/healthdesk/preview/MeasurementUi.kt
mobile/android/app/src/m6Lab/kotlin/org/healthdesk/preview/ReportPanel.kt
mobile/android/app/src/m6Lab/kotlin/org/healthdesk/preview/ReportSession.kt
mobile/android/app/src/m6Lab/kotlin/org/healthdesk/preview/ReportState.kt
mobile/android/app/src/m6Lab/res/values-zh/report.xml
mobile/android/app/src/m6Lab/res/values/report.xml
mobile/android/app/src/m6Test/kotlin/org/healthdesk/preview/M6ReportNativeTest.kt
mobile/android/m6CareLab/src/main/kotlin/org/healthdesk/care/ReportRules.kt
mobile/android/m6CareLab/src/test/kotlin/org/healthdesk/care/ReportContractTest.kt
docs/quality/06d-f1-local/README.md
```
