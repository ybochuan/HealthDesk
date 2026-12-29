# 06c2-F1 · 普通成员口腔护理与用品候选

分支 `candidate/06c2-f1-local`，冻结父 `e67782dec15fbee2b0a9a2593545c7a98a3e5440`，实现及测试 `e55f855a22563ccc168656b4537a4e21bc8d7f86`。后续提交仅本进度说明。精确路径可用 `git diff --name-only e67782d e55f855` 核对，共 28 项。

## 范围与依据

核对主线两份 P5-M6 ordinary-domain 计划、oral.rs、accounts_cabinet_links.rs、member_records.rs、OralPage.vue、oral.ts。按 C2a 先交手工刷牙、牙线、漱口、其他护理、用品启用和更换。桌面按账户与成员捕获并复核授权。手机沿普通成员空间、当前 epoch 和原生槽位派生来源，不复制桌面账户与库。无药柜、库存、就诊、计划链接或临床入口，无真实同步、通知、权限或全局日历接线。独立专题仍在默认关闭的 m6Lab Debug 内，沿用 .m6 包身份，仅限另行批准的专用空白安装。

- m6CareLab 的 OralRules、OralEvent、OralContractTest 处理本地墙钟分钟，不推算时区、偏移或实际 UTC。受理时校验不晚于本机当前时间，重放保留受理墙钟及独立审计时刻。按手机共同日期范围 0001–9999，旧负年份不导入。FDI 成人和乳牙共 52 个合法位置，只接受严格升序唯一列表。护理秒数空值、已知 0 到 86400 秒独立，用品必填产品且无时长。产品、详情、备注保留原文。每记录历史长度和上一操作双校验，重复请求返回当前账本，不同载荷同操作拒绝。无变化更正按桌面拒绝 record.stateConflict。
- m6Lab 的 OralRepository 通过 ManualMeasurements 在同一成员 Room 连接惰建 m6_oral_event。读不建表，事务内重放、核验和追加，写入前后核 live 与 space，外层 MemberGate.experiment 和 lease.commit。1024 项和每事件 16 KiB 为本机实验限制，拒绝溢出且不逐出历史。事件格式版本、来源、操作、序号、原始时间和规范字节重放检查。MemberStore.verifyEmptyScope 的允许表未变，新表触发非空恢复拒绝，尚无真实库证明。源码回退保留数据，旧版不能读取新表。
- ManualState、MeasurementUi 接入 OralState 与 OralPanel，中英文各 30 个资源键。7/30/90 天内刷牙、牙线为记录次数，缺记日显示横线；没有计时刷牙时长显示横线，明确 0 秒显示 0。手工确认保存，更正、作废与恢复保留历史及理由。FDI 采用编号列表；计时草稿、牙位图和临床 C2b 留待后续。
- C1 的静态围栏原先只识别周期接线，新增口腔入口后逐字节比较失败。仅在新分支的 06c1-f1-local/fence.py 增加对六处明确口腔接线的归一化，保留原 B1 断言。新 fence.py 另从冻结父正向构造三个共享文件的七处准确变化，再逐字节比较。前两专题业务规则、存储、界面和测试用例未改。父分支不动。

## 复核与命令

从仓库根运行。使用 `export M6_KOTLIN_DEPS=/tmp/deps`，依赖为父候选锁定的 10 个 Kotlin/JUnit jar。设 `O=docs/quality/06c2-f1-local`。静态锁核对还需要本地有历史对象 `f90315f0f67c82a8ac425bc1dc3097300a9be8a0`，已从 test/p5-m6-c2-oral-contract-20261229 获取。10 个桌面锁匹配，旧 Android metadata 的 blob 1411e81 已变成父提交 437527e，故按父版本和 jar 校验，不沿用旧整体通过结论。原样复制四个可核对文件 fields.tsv、timeline.tsv、oracle.mjs、source-lock.tsv。

|命令|退出与结果|
|---|---|
|bash docs/quality/06c1-f1-local/check.sh|0，接入前 29/29、实际 cycle.ts 14/14|
|bash $O/check.sh 首轮规则骨架|1，33 项中 4 失败。见 red.txt、red.patch，覆盖缺记、校验、修订、容量|
|bash $O/check.sh 完整版|0，34/34，含 29 旧和 5 新。周期 14/14。实际 oral.ts 15 阶段、2 牙弓、3 类别检查。新 Kotlin 校验适用的 56/77 字段向量，14 次本机事件编码重放，与 TS 的 15 个统计快照均一致。第 11 步临床 review 不写入手机，比较时排除此记录，未声称支持临床或外链|
|bash $O/host.sh|初次 1，旧替身缺少 FilterOption 的默认 enabled，改为显式 true 后 0。三组宿主状态冒烟，使用内存行和合成授权，见 host-red.txt、host-green.txt|
|python docs/quality/06c1-f1-local/fence.py|接入前 0，新接线后 1，见 fence-red.txt。明确适配后 0，父 16 路径复核|
|python docs/quality/06b1-f1-local/fence.py 及 python $O/fence.py|各 0，默认源及实验围栏、七处共享接线和双语资源静态检查|
|node --experimental-strip-types --test p1/web/tests/{medication,cycle,oral}.test.mjs|0，9/9，其中 oral 独立运行 3/3|
|python p0/verify_mobile_contract.py|0，10 投影、26 非法批、18 JSON、5 wire、7 序列 30 尝试|
|python p0/verify_p5_plan.py|0，50 任务|
|python -m unittest discover -s p0 -p test_android_ci_gate.py|0，34/34 策略单测|
|git diff --cached --check|0|

历史独立候选只复跑下列 Kotlin 和 TS 部分，退出 0，旧 Kotlin 143/143、TS 15 阶段，输出 cmp 一致。以下目录仅包含已核对 jar。

```bash
git archive f90315f0 docs/quality/m6-c2-contract | tar -x -C /tmp
H=/tmp/docs/quality/m6-c2-contract
cp=$(echo /tmp/deps/*.jar | tr ' ' :)
java -cp "$cp" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler -jvm-target 17 -no-stdlib -no-reflect -classpath "$cp" -d /tmp/oldoral.jar "$H"/{Types,Candidate,Test}.kt
java -cp "/tmp/oldoral.jar:$cp" c2.TestKt "$H" /tmp/c2kt
node --experimental-strip-types "$H/oracle.mjs" "$PWD/p1/web/src/oral.ts" "$H" /tmp/c2oracle
cmp /tmp/c2kt /tmp/c2oracle
cmp /tmp/c2oracle "$H/evidence/ts-projection.out"
```

## 待验门

无 Android SDK、Rust 工具链。未执行 Android 构建、真实 Compose、Room/SQLCipher、MemberGate、设备、备份恢复、Rust 或远端 CI。M6OralNativeTest 新增 1 项合成 attach 源码待编译运行，不代表真实授权。下一步独立审查后再安排专用隔离安装，验证 A/B/A、撤权锁屏、断写回滚、非空保护、重开、容量和前两专题回归；未获批准前不安装、不合并、不进入其他阶段。
