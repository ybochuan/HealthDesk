# 06c4-F1 普通成员生活指标本机候选

独立分支 `candidate/06c4-f1-local`。冻结父 `4013510d5e5f945086f7665661f8bc5551af9a7f`，实现和证据 `05519c6c74c462258254b98295ccd0db806dc7db`。随后仅追加本页，文末列出全部路径。仅沿用默认关闭的 m6Lab Debug 源集，.m6 包不得覆盖已有安装。未进入 C3。

## 范围与决定

按 P5-M6 ordinary-domain delivery/sync 两份计划核对以下桌面源码。

|源|冻结 blob|
|---|---|
|p1/core/src/lifestyle.rs|b67b4699cd46fd9ffd39e15d83309cc874709aeb|
|p1/web/src/lifestyle.ts|a96341a197f40c828536a0ff9efffc26213edf7f|
|p1/web/src/LifePage.vue|b48f60449c1d44ebfcc1f66732e54e9003a51a8e|

- 安卓原有 HomeCards 与资源只声明 water 卡片，没有发现生活指标或饮水事实库。选择唯一的生活指标实验表 m6_life_event。水预设是显式创建的 quantity/mL 模板。手机增加本机 water 标志，限制每成员一个该预设，改名或停用仍保留，普通自定义模板不会因为名称或 mL 单位被推断成饮水。桌面只有预设名称和单位，该标志无跨端映射。本次没有饮水快捷入口、餐食、自动推导、首页或公共日历传播。
- LifeRules 支持 define/configure/add/edit/void/restore。模板 ID 取定义 operation，普通条目 ID 为 operation-0。expected 是整个生活域的下一条零基事件索引，包含模板配置。每条目的 revisions 只列参与过的事件索引，例如 [1,3]，不能取其长度代替 expected。原 operation 同载荷优先返回当前账本，不同载荷冲突。模板名忽略大小写查重，kind、unit、水标志不可配置改变。停用后隐藏普通分日投影，仍能看历史与专题趋势、作废或恢复，拒绝新增与更正。
- 数量为原文 ASCII 非负十进制，整数 1–12 位、小数可选 1–6 位。按单模板 BigDecimal 精确汇总。时长用 0–1440 分钟整数，日期时间为本地墙钟分钟，校验日历、开始和结束不晚于本机受理时刻。跨午夜只拆分日投影，同一 entry ID 不变，恰到午夜不产生下一日 0。状态和事件只统计已知条数。表单显式选择未知，区分空白输入、未知、0、当天无记录。保留读数、备注、修订理由、来源与审计时间。
- LifeRepository 在现有普通成员连接上惰建表，MemberGate.experiment、lease.commit、Room 事务和前后 live/space 校验。LifeCodec 重放核验序号、空间、来源、operation、版本和编码，使用原受理时间。上限 1024 事件，每事件 8192 字节，满额拒绝新写，不逐出、不截断。MemberStore.verifyEmptyScope 的表白名单未变，实验表应触发 restore.schemaUnsupported。运行时回滚和非空恢复仍需原生证明。
- import/undo 未开放。候选枚举、界面和编解码均无批量动作。后续须另验 1–500 行原子提交、坏行整组回滚、稳定组 ID、任一行修订后整组撤销拒绝。桌面既有 CSV 测试不能作为手机已实现的证据。
- 共享 ManualMeasurements、ManualState、MeasurementUi 共 7 处接线。旧 C1/C2 静态围栏首次分别退出 1，见 fence-red.txt。仅在此分支适配 C1 的明确接线归一化和 C2 的预期文件重建，保留旧专题业务测试。C4 围栏另锁三文件完整 blob，并与父比较既有专题、默认源、构建及桌面。未启用权限、网络、通知或生产功能。

## 合成证据

仓库根执行 `export M6_KOTLIN_DEPS=/tmp/deps` 和 `L=docs/quality/06c4-f1-local`。沿用 06b1 的 10 个已核验 jar 和当前 Gradle metadata。桌面使用工作区已安装的 papaparse。复跑 C2 静态锁需本地存在 f90315f0 历史对象。

|实际命令|退出及结果|
|---|---|
|bash $L/check.sh 规则骨架|1，39 项中原 34 项通过，新增 5 项失败。red.txt 和 red.patch 保存输出和骨架差异，之后增加第六个重放容量测试|
|bash $L/check.sh 完整版|0，JVM 40/40。实际 cycle.ts 14/14，oral.ts 15 统计快照一致。生活指标 17 条输入、18 个分日片段和 16 个趋势行与实际 lifestyle.ts 的输出 cmp 一致，SHA256 f9d04285fd42975c394515fb48dd9603591aa6847ac7f6079fbe37b92b3b7e5c，见 green.txt|
|bash $L/host.sh|0，四专题状态冒烟。LifeSmoke 包含空白拒绝、原值、未知、更正、作废恢复、停用重放、过期冲突清理。仅内存行和签名替身，见 host-green.txt|
|node --experimental-strip-types --test p1/web/tests/lifestyle.test.mjs|0，5/5|
|node --experimental-strip-types --test p1/web/tests/{medication,cycle,oral,lifestyle}.test.mjs|0，14/14，含上述 5 项|
|python p0/verify_mobile_contract.py|0，10 投影、26 非法批、18 JSON、5 wire、7 序列 30 尝试|
|python p0/verify_p5_plan.py|0，50 任务|
|python -m unittest discover -s p0 -p test_android_ci_gate.py|0，34/34 策略单测|
|分别执行 python docs/quality/06b1-f1-local/fence.py、python docs/quality/06c1-f1-local/fence.py、python docs/quality/06c2-f1-local/fence.py、python $L/fence.py|最终各 0。C4 31 个双语资源键、三共享文件与单表接线|
|git diff --cached --check|0|

## 待审与回退

无 Android SDK、Cargo，未执行真实 Rust、Android Gradle、Compose、Room/SQLCipher、MemberGate 撤权、备份、4K/16K 或设备测试。M6LifeNativeTest 1 项仅为专用合成 attach 待测源码，live 回调不证明真实授权。建议先复核本机水标识、表与恢复边界，获批后在独立空白测试安装实测成员 A/B/A、锁屏撤权、断写回滚、容量和重开。源码可退回冻结父，保留实验数据，旧版不能读取新表。无远端 CI、PR 或主线合并。

## 变更清单

- `docs/quality/06c1-f1-local/fence.py`
- `docs/quality/06c2-f1-local/fence.py`
- `docs/quality/06c4-f1-local/LifeProjection.kt`
- `docs/quality/06c4-f1-local/LifeSmoke.kt`
- `docs/quality/06c4-f1-local/check.sh`
- `docs/quality/06c4-f1-local/fence-red.txt`
- `docs/quality/06c4-f1-local/fence.py`
- `docs/quality/06c4-f1-local/green.txt`
- `docs/quality/06c4-f1-local/host-green.txt`
- `docs/quality/06c4-f1-local/host.sh`
- `docs/quality/06c4-f1-local/oracle.mjs`
- `docs/quality/06c4-f1-local/red.patch`
- `docs/quality/06c4-f1-local/red.txt`
- `docs/quality/06c4-f1-local/vectors.tsv`
- `mobile/android/app/src/m6Lab/kotlin/org/healthdesk/preview/LifePanel.kt`
- `mobile/android/app/src/m6Lab/kotlin/org/healthdesk/preview/LifeRepository.kt`
- `mobile/android/app/src/m6Lab/kotlin/org/healthdesk/preview/LifeState.kt`
- `mobile/android/app/src/m6Lab/kotlin/org/healthdesk/preview/ManualMeasurements.kt`
- `mobile/android/app/src/m6Lab/kotlin/org/healthdesk/preview/ManualState.kt`
- `mobile/android/app/src/m6Lab/kotlin/org/healthdesk/preview/MeasurementUi.kt`
- `mobile/android/app/src/m6Lab/res/values-zh/life.xml`
- `mobile/android/app/src/m6Lab/res/values/life.xml`
- `mobile/android/app/src/m6Test/kotlin/org/healthdesk/preview/M6LifeNativeTest.kt`
- `mobile/android/m6CareLab/src/main/kotlin/org/healthdesk/care/LifeCodec.kt`
- `mobile/android/m6CareLab/src/main/kotlin/org/healthdesk/care/LifeRules.kt`
- `mobile/android/m6CareLab/src/test/kotlin/org/healthdesk/care/LifeContractTest.kt`
- `docs/quality/06c4-f1-local/README.md`
