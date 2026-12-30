# 06c2 C2b-A · 普通成员口腔临床记录（无外链）

分支 candidate/06c2b-a-local，冻结父 063291c0cab88c4a3dd41f130a1e2e70e184389f，源码与测试 83bf138e38d0c3bd4f3d603709831784e29930ea。第二提交仅增加本文，最终 SHA 由交付回执提供。M6 实验默认关闭。

## 桌面依据和选择

依据两份 P5-M6 ordinary-domain 方案及 p1/core/src/oral.rs 的 Row::valid、Ledger::push、access，p1/web/src/oral.ts 的 clinical、project、stats 和 OralPage.vue 的 switchKind、save。桌面 review 是临床种类。visit、plan 均为可空引用，只有提交 ID 时才查权威。页面也可留空，因此支持独立照录口腔复查。它不创建、关联或完成复查计划。D1b-B 及所有外链继续关闭。

- 新增 profile、symptom、cleaning、checkup、treatment、review 六类。详情必填，最多 200 码点，档案至少一颗牙。牙位按 FDI 升序且唯一，恒牙和乳牙合计最多 52。日期时间严格使用本地墙钟分钟，拒绝未来时间，不转换 UTC。沿用手动来源与历史。
- 临床产品必须为空，时长必须缺记，明确 0 也不合法。切换到临床类清除草稿产品和秒数，保留原历史。护理仍区分秒数缺记和明确 0，用品仍要产品名。临床详情照录，不推断诊断、治疗或推荐。
- 只复用既有 OralBook、OralRepository、m6_oral_event、OralState 和 OralPanel。OralEvent 仅修订注释，沿用按 kind.key 序列化的 v1 格式。旧二进制不认识新增键，不可据此宣称旧版向后读取已验证。无迁移、第二数据库、库存、lot、visit、plan 字段、报告关联、日历传播、通知、同步、设备或权限变动。

## 命令与证据

仓库根目录执行，依赖为 /tmp/deps 下 B1 锁定并与 Android 元数据核对的 Kotlin/JUnit 文件。旧围栏需要保留对应 Git 对象。

```bash
export M6_KOTLIN_DEPS=/tmp/deps
bash docs/quality/06c2b-a-local/red.sh
bash docs/quality/06c2b-a-local/check.sh
bash docs/quality/06c2b-a-local/host.sh
for f in docs/quality/{06b1,06c1,06c2,06c4,06c3,06d1,06d}-f1-local docs/quality/{06d1b-a,06c2b-a}-local; do python "$f/fence.py"; done
node --experimental-strip-types --test p1/web/tests/{medication,cycle,oral,lifestyle,meals,episode,q6-episode-timeline,reports,report-import-safety,encounter,follow,calendar}.test.mjs
python p0/verify_mobile_contract.py
python p0/verify_p5_plan.py
python -m unittest discover -s p0 -p test_android_ci_gate.py
git diff --cached --check
```

- 初版 check.sh 退出 1，red.txt 保留 65 项中旧 61 项通过、4 项缺临床类型的失败。red.sh 在临时目录取冻结父 OralRules.kt 复现，退出 1，失败 4/65。
- 最终 check.sh 退出 0，见 green.txt。JVM 65/65。旧 C2a 适配器仍按原逻辑跳过 review 一行，对比 15 组统计。补充临时适配器纳入该行，完整重放 15/15。77 项字段中 68 项无外链且类型可表示，全部符合共同预期，排除 8 项外链和 1 项未知类型。独立 trace.txt 比较实际 oral.ts 的 12 种分组与 18 个混合步骤，按次核对排序、FDI、时间、字段、历史和统计，cmp 退出 0，19 行 SHA-256 为 9e4fc90d7fd84a9cfb3f895e20e5d727bcec4a6bcb787c4e2cbef28519a23cd2。
- host.sh 退出 0，host-green.txt 共九组宿主检查。临时复制原口腔脚本，在原断言全部完成后用同一组内存行检查草稿切换、必填、取消、复查记录历史及重读。未模拟真实数据库事务。
- 五道旧围栏检测到口腔源码变更，分别退出 1。paths.py 对八个口腔路径及其 blob 精确校验，再按原边界检查其余路径。新增围栏初次错误命中 slot:，改为匹配完整字段名，见 fence-red.txt。最终九道围栏各退出 0，原文案 30 对未改，新增 9 对。桌面 Node 58/58、移动合同、P5 计划 50 项、Android CI 静态门单测 34/34 和暂存空白检查均退出 0。

## 待验

Rust 仅核读源码和既有向量，未运行 Cargo。未运行 Android 编译、Compose、真实 MemberGate、Room、SQLCipher、设备、跨端或远端 CI。下一步仅在批准的隔离合成安装运行扩展的 M6OralNativeTest，验证同表混合历史、跨成员拒绝、撤权回滚、非空恢复拒绝、重开和计划未被改动。合成 attach 不能证明真实授权。另需实际前台切换、锁页和牙位录入验收。

## 变更路径

```text
docs/quality/06c2b-a-local/ClinicalProjection.kt
docs/quality/06c2b-a-local/ClinicalSmoke.kt
docs/quality/06c2b-a-local/check.sh
docs/quality/06c2b-a-local/clinical-lock.tsv
docs/quality/06c2b-a-local/fence-red.txt
docs/quality/06c2b-a-local/fence.py
docs/quality/06c2b-a-local/green.txt
docs/quality/06c2b-a-local/host-green.txt
docs/quality/06c2b-a-local/host.sh
docs/quality/06c2b-a-local/oracle.mjs
docs/quality/06c2b-a-local/paths.py
docs/quality/06c2b-a-local/red.sh
docs/quality/06c2b-a-local/red.txt
docs/quality/06c2b-a-local/trace.txt
docs/quality/06c3-f1-local/fence.py
docs/quality/06c4-f1-local/fence.py
docs/quality/06d-f1-local/fence.py
docs/quality/06d1-f1-local/fence.py
docs/quality/06d1b-a-local/fence.py
mobile/android/app/src/m6Lab/kotlin/org/healthdesk/preview/OralPanel.kt
mobile/android/app/src/m6Lab/kotlin/org/healthdesk/preview/OralState.kt
mobile/android/app/src/m6Lab/res/values-zh/oral.xml
mobile/android/app/src/m6Lab/res/values/oral.xml
mobile/android/app/src/m6Test/kotlin/org/healthdesk/preview/M6OralNativeTest.kt
mobile/android/m6CareLab/src/main/kotlin/org/healthdesk/care/OralEvent.kt
mobile/android/m6CareLab/src/main/kotlin/org/healthdesk/care/OralRules.kt
mobile/android/m6CareLab/src/test/kotlin/org/healthdesk/care/OralClinicalTest.kt
docs/quality/06c2b-a-local/README.md
```
