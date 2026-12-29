# 06c3-F1 · C3a 普通成员餐次与模板

独立候选 candidate/06c3-f1-local，冻结父 31d191ad25a73d9bce4638df7c85a211ecdeb365，源码和测试 ae82762861ccc094434cdca633b5029e85fce86f。第二提交仅增加本文，分支最终 SHA 由交付回执给出。默认关闭，停在源码审查。

## 行为和边界

依据 docs/P5-M6-ordinary-domain-{delivery-plan,sync-alignment}-20261229.md、桌面 meals.rs、meals.ts 与 MealPage.vue。手机沿用 M6 普通成员实验入口。六种餐次、每餐 1–40 项，份量保留十进制文本（整数至多 12 位、小数至多 6 位），缺记无单位，明确 0 也要单位。界面清理分隔标签，领域校验去空格后唯一且至多 20 个。保留食物、饮品标记、来源、备注和手工录入身份。起止使用本地墙钟分钟，保存时间为 UTC 瞬间。默认归开始日，允许明确指定 ownerDay，跨午夜仅归一天。相似餐次在界面二次确认。

模板和餐次均可录入、更正、作废、恢复、查看版本。复制可调整内容，锁定模板 ID 和版本。新餐提交时重查有效版本，模板后续更正或作废不改原餐，餐次更正不能更换 origin。按记录校验预期修订及父操作，操作 ID 同载荷重放幂等。实验库按成员追加 m6_meals_event，读时不建表，写时在 MemberGate 租约与 Room 事务内重放和复核，沿用非空恢复保护。候选本机上限为 1024 个事件、单条 48 KiB、合计 16 MiB。

C3b 仅保留设计约束。待 C4 原生验证后，单独确认饮水才可使用已有 LifeRepository 的 quantity/mL 饮水预设。饮品项仅用于餐次统计，无饮水写入、首页或日历传播。C3c 等待同成员权威关联验证，外链关闭。无真实同步、网络、通知、权限或生产门改动。

## 证据

历史分支 test/p5-m6-c3-meal-water-contract-20261229 确认为 425d61e001b9b7c838791ff9a72d041f4d0f16e5。逐字复核本目录 6 个历史输入及脚本。13 项锁中 11 个桌面文件一致，C2 Types.kt 单独取自 f90315f0f67c82a8ac425bc1dc3097300a9be8a0，旧 Android 元数据不同，使用冻结父元数据与 B1 的 10 项依赖摘要。以下历史合成测试退出 0，150/150，含水只读向量，仅用于参考。

```bash
git archive 425d61e docs/quality/m6-c3-contract | tar -x -C /tmp
git archive f90315f0 docs/quality/m6-c2-contract | tar -x -C /tmp
C=/tmp/docs/quality/m6-c3-contract; H=/tmp/docs/quality/m6-c2-contract
node --experimental-strip-types $C/oracle.mjs "$PWD/p1/web/src" $C /tmp/c3oldts
cmp /tmp/c3oldts $C/evidence/ts-projection.out
cp=$(echo /tmp/deps/*.jar|tr ' ' :)
java -cp "$cp" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler -jvm-target 17 -no-stdlib -no-reflect -classpath "$cp" -d /tmp/oldmeal.jar $H/Types.kt $C/{Types,Candidate,Test}.kt
java -cp "/tmp/oldmeal.jar:$cp" c3.TestKt $C /tmp/c3oldkt
cmp /tmp/c3oldkt /tmp/c3oldts
```

本次仓库根目录执行，依赖在 /tmp/deps，静态检查需保留上述历史 Git 对象。

```bash
M6_KOTLIN_DEPS=/tmp/deps bash docs/quality/06c3-f1-local/check.sh
M6_KOTLIN_DEPS=/tmp/deps bash docs/quality/06c3-f1-local/host.sh
for f in docs/quality/{06b1,06c1,06c2,06c4,06c3}-f1-local; do python "$f/fence.py"; done
node --experimental-strip-types --test p1/web/tests/{medication,cycle,oral,lifestyle,meals}.test.mjs
python p0/verify_mobile_contract.py
python p0/verify_p5_plan.py
python -m unittest discover -s p0 -p test_android_ci_gate.py
git diff --cached --check
```

- check.sh 初次退出 1，44 项中 3 项失败，涉及字段与时间、模板当前版本、归属日与饮品数。旧 40 项及成员修订用例直接通过。见 red.txt 和初版规则差异 red.patch。补编码与容量测试后，投影适配器碰到非法枚举 brunch 退出 1，见 projection-red.txt，改为拒绝非法输入。
- 最终退出 0，green.txt 记录 JVM 45/45，周期 14/14、口腔统计 15 组、生活指标 34 行。新餐次覆盖无外链字段 75/83，排除 C3c 的 8 项。16 步编码重放检查记录头，投影与实际 TS 前 16 行逐字一致，SHA256 f728cdfe37241d3c7963738b1289fd592bc5f9eb5d1cc729c94ba4b4a71527e0。
- host.sh 退出 0，host-green.txt 记录 5 组宿主状态与内存替身检查。接线后 C1、C2、C4 旧围栏分别退出 1，见 fence-red.txt。hooks.py 精确剥离三个共享文件的七处新增接线后保留旧比较。五道围栏最终分别退出 0，含两种语言各 43 项和默认源检查。
- 桌面 Node 18/18，移动合同、P5 计划 50 项、Android CI 静态门单测 34/34、差异空白检查均退出 0。

## 待验

无 Android SDK 和 Cargo，未运行 Android 编译、Compose、SQLCipher、真实 MemberGate、设备、Rust 或远端 CI。下一步仅在批准的隔离测试安装运行 M6MealNativeTest 合成 fixture，核验成员隔离、模板失效、撤权回滚、重开、非空恢复拒绝与生活指标不变。另需实际成员授权、界面和容量性能验收。合成 attach 和宿主替身不能证明真实授权或数据库行为。

## 路径

```text
docs/quality/06c1-f1-local/fence.py
docs/quality/06c2-f1-local/fence.py
docs/quality/06c3-f1-local/MealProjection.kt
docs/quality/06c3-f1-local/MealSmoke.kt
docs/quality/06c3-f1-local/check.sh
docs/quality/06c3-f1-local/fence-red.txt
docs/quality/06c3-f1-local/fence.py
docs/quality/06c3-f1-local/fields.tsv
docs/quality/06c3-f1-local/green.txt
docs/quality/06c3-f1-local/hooks.py
docs/quality/06c3-f1-local/host-green.txt
docs/quality/06c3-f1-local/host.sh
docs/quality/06c3-f1-local/oracle.mjs
docs/quality/06c3-f1-local/projection-red.txt
docs/quality/06c3-f1-local/red.patch
docs/quality/06c3-f1-local/red.txt
docs/quality/06c3-f1-local/source-lock.tsv
docs/quality/06c3-f1-local/timeline.tsv
docs/quality/06c3-f1-local/water-states.tsv
docs/quality/06c3-f1-local/water.tsv
docs/quality/06c4-f1-local/fence.py
mobile/android/app/src/m6Lab/kotlin/org/healthdesk/preview/ManualMeasurements.kt
mobile/android/app/src/m6Lab/kotlin/org/healthdesk/preview/ManualState.kt
mobile/android/app/src/m6Lab/kotlin/org/healthdesk/preview/MealPanel.kt
mobile/android/app/src/m6Lab/kotlin/org/healthdesk/preview/MealRepository.kt
mobile/android/app/src/m6Lab/kotlin/org/healthdesk/preview/MealState.kt
mobile/android/app/src/m6Lab/kotlin/org/healthdesk/preview/MeasurementUi.kt
mobile/android/app/src/m6Lab/res/values-zh/meal.xml
mobile/android/app/src/m6Lab/res/values/meal.xml
mobile/android/app/src/m6Test/kotlin/org/healthdesk/preview/M6MealNativeTest.kt
mobile/android/m6CareLab/src/main/kotlin/org/healthdesk/care/MealCodec.kt
mobile/android/m6CareLab/src/main/kotlin/org/healthdesk/care/MealRules.kt
mobile/android/m6CareLab/src/test/kotlin/org/healthdesk/care/MealContractTest.kt
docs/quality/06c3-f1-local/README.md
```
