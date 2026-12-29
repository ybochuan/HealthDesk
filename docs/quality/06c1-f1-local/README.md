# 06c1-F1 普通成员经期本机候选

分支 `candidate/06c1-f1-local`，冻结父 `ce9b52fbdf80c547c2b78d56418fa3ff3486e035`，实现及证据提交 `edbf7922c5310d89f887b5a10cfc4c7bcf610931`。其后仅追加本进度页。用 `git diff --name-only ce9b52fbdf80c547c2b78d56418fa3ff3486e035 edbf7922c5310d89f887b5a10cfc4c7bcf610931` 获取精确 26 路径。本机独立 Debug 源码与合成验证，产品验收仍开放。

## 语义与范围

依据主线 P5-M6-ordinary-domain-delivery-plan-20261229 和 sync-alignment-20261229 的 C1。核对 p1/core/src/member_records.rs（blob 21ee0873e9435cf0df3ceab4ba257accfe207594）、p1/web/src/cycle.ts（b5fe3b7279f734ac5f7b8e2ff97357c27411b279）、calendar.ts、CareStore、ManualState、MemberGate 和 verifyEmptyScope。独立合成 23c81c8cc1f55dd4ac6e2cc6a07d7ff1465f35c6 重跑后仅复制 vectors.tsv 与 oracle.mjs，Projection.kt 驱动候选实际 Kotlin 核心。

- CycleRules.kt 对每条记录用 history.size 加上一个 operation 作双校验，使用手机 UUID。完全相同的操作重试返回当前账本，复用不同内容拒绝。四动作保留原文和历史，修改需理由，新增和编辑使用本机受理日拒绝未来日期，作废恢复保留原值。日期按公历 0001 至 9999，起止均计入，开放记录展示至今天，判重无结束上限。恢复与编辑同样检查其他有效记录。
- 相邻有效开始日按自然日差计算，未确认优先排除两侧，再按后条缺记或不确定排除。保留 null、原因、样本数和一位小数均值。不预测。录入默认空日期、未确认和不确定，结束日空代表持续中。
- CycleEvent.kt 与 CycleRepository.kt 在普通成员现有 Room 连接内惰建独立 m6_cycle_event，原 CareBook 计数不变。按原生槽位派生来源，保存受理日及独立审计时刻，重放校验顺序、来源、成员、操作与编码。实验限额 1024 事件、单个 16 KiB，满额拒绝不截断。MemberGate.experiment/lease.commit 与事务前后 live 校验仅做源码接入。现有非空恢复门保持拒绝。无备份迁移或跨端能力。
- CycleState/CyclePanel 经 ManualMeasurements、ManualState 和 MeasurementUi 接入已有 m6Lab Debug。仅记录页 date==null 可进入，专题列表、版本、区间统计和双语资源。未做专题月历、宽屏双栏、链接、诊断或通知，无公共日历、首页、权限或生产变更。默认关闭，沿用 .m6 包身份，禁止覆盖用户安装。源码回退到冻结父，保留实验数据，旧版本无新表读取能力。
- 06b1 的 16 路径中 14 个逐字节未变。共享 ManualState 和 MeasurementUi 只加入周期状态、忙碌和返回处理及入口，去掉新增接线后与原文件逐字节一致。

## 实际命令及结果

仓库根执行，先 `export M6_KOTLIN_DEPS=/tmp/deps`（沿用父候选 kotlin-lock.tsv 的十个 jar）和 `F=docs/quality/06c1-f1-local`。

|命令|退出码与计数|
|---|---|
|git archive 23c81c8 docs/quality/m6-cycle-contract 解到 /tmp 后执行 bash /tmp/docs/quality/m6-cycle-contract/check.sh p1/web/src/cycle.ts|0，旧合成 26/26，TS 14/14|
|bash docs/quality/06b1-f1-local/check.sh|0，接入前 24/24|
|bash $F/check.sh 首轮|1，28 项中 4 项失败，见 red.txt。最小骨架缺重叠、日期、父操作和修订校验，red.patch 记录规则差异，后续新增 codec 测试|
|bash $F/check.sh 接入后|0，29/29（旧 24 + 新 5），另实际 cycle.ts 与新 Kotlin 14/14，cmp 一致，SHA256 2b65add69aa7ee1ee45613c304c927f8209f5582e3ca03f791a603cf69a67f48，见 green.txt|
|bash $F/host.sh|0，用药、周期两组宿主状态冒烟。host/ 是无渲染 Compose 签名、内存行与合成授权替身，不运行 SQL 或验证事务、设备|
|node --experimental-strip-types --test p1/web/tests/cycle.test.mjs|0，2/2|
|node --experimental-strip-types --test p1/web/tests/medication.test.mjs|0，4/4|
|python p0/verify_mobile_contract.py|0，10 投影、26 非法批、18 JSON、5 wire、7 序列 30 次尝试|
|python p0/verify_p5_plan.py|0，50 任务|
|python -m unittest discover -s p0 -p test_android_ci_gate.py|0，34/34 策略单测|
|python docs/quality/06b1-f1-local/fence.py 和 python $F/fence.py|各 0，父路径 16/16 接线核对，两个专题各 27×2 资源，默认源与门静态复核|
|git diff --cached --check|0|

## 后续门

环境无 Android SDK 和 Cargo。未运行 Rust、Android Gradle、Compose、SQLCipher、真实 MemberGate、设备、备份或远端 CI。M6CycleNativeTest 新增 1 项仅为待编译源码，使用合成 attach 和 live 回调。下一步独立审查实验表、非空保护、性能和默认围栏，另获授权后仅在专用空白测试安装验证 A/B/A、撤权锁屏、回滚重开、跨日与时区、4K/16K、原 06b1 和旧 M6 回归。未获批准前不安装、不合并、不扩域。
