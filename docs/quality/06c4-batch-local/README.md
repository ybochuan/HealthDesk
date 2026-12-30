# 06c4 批量导入与撤销 · 合成内存合同

冻结父 `ea72aa33c07a81dbc1c488b6919adacf7e743496`，分支 `candidate/06c4-batch-local`。实现提交 `51a69334961a1bb1b9db6bc2e369a039748a5fef`。文档提交紧随其后，最终 SHA 见交付回执或该分支 git log。

仅测试目录。按 P5-M6 ordinary-domain delivery 75–76 和 sync alignment 06c4，核对 p1/core/src/lifestyle.rs 的 LifeBook::push、Vault::save_lifestyle 及 p1/web/src/lifestyle.ts。check.sh 对冻结 LifeRules.kt 用 patch -o 生成临时副本，与原 CareTasks.kt 一起编译。切勿将补丁应用到 Android。LifeCodec v1 单 reading、8192 字节与 LifeRepository 单事件事务保持原状。没有导入入口、存储、跨端或新来源授权。

- 测试模型沿用 LifeChange 的单条 reading，只有 IMPORT 携带 rows。IMPORT 和 UNDO 强制核对 kind/unit 快照，这是本地防错条件，桌面通过模板确定这两项。保留 space、操作身份、source、accepted/saved 和 1024 事件上限。source 表示原有操作者，展示的 CSV 标签来自 batch，测试只构造合成行。
- 同操作同内容返回当前账本，异内容冲突。expected 为全域索引。导入复制输入，全部校验后一次生成新映射及单事件，原值、墙钟和备注不改。每行 operation-index、batch 与同一初始 revision 对应。撤销按原事件逐行核对，任一行编辑、作废、恢复过均整批拒绝。成功只追加修订与作废状态，之后可逐条恢复。模板停用禁止新导入，可撤销。旧 ADD 等拒批量字段。
- Kotlin 使用原 LifeReading 校验、visibleRows 和 trend。真实 TS parseCsv 只读内存字符串，四类各 18 组含 0/500/501 行、日期、时间、精度与空值。calendarRows 与 trend 对照导入、撤销、恢复，20 行展示及 24 行趋势。TS 侧按明确阶段构造 entries，未运行 Rust 或其事务。只证明这些共同向量，未覆盖任意 CSV 方言、Unicode 空白差异或跨端 ID 映射。

## 命令与证据

仓库根目录，JDK 17、B1 锁定依赖。red.txt 和 green.txt 为执行输出，临时路径每次不同。

```bash
D=docs/quality/06c4-batch-local
B=docs/quality/06c2b-a-local
M6_KOTLIN_DEPS=/tmp/deps bash $D/check.sh red
M6_KOTLIN_DEPS=/tmp/deps bash $D/check.sh
M6_KOTLIN_DEPS=/tmp/deps bash $B/check.sh
M6_KOTLIN_DEPS=/tmp/deps bash $B/host.sh
for f in docs/quality/{06b1,06c1,06c2,06c4,06c3,06d1,06d}-f1-local docs/quality/{06d1b-a,06c2b-a}-local; do python $f/fence.py; done
node --experimental-strip-types --test p1/web/tests/{medication,cycle,oral,lifestyle,meals,episode,q6-episode-timeline,reports,report-import-safety,encounter,follow,calendar}.test.mjs
python p0/verify_mobile_contract.py
python p0/verify_p5_plan.py
python -m unittest discover -s p0 -p test_android_ci_gate.py
python $D/fence.py
git diff --cached --check
```

RED exit 1，7/7 失败。red.patch 仅扩展形状并拒绝新动作，旧 ADD 在这种形状下会忽略附带 rows。GREEN exit 0，7/7 通过，cmp 116/116 行一致。旧套件单独编译原版，65/65、既有桌面对照、9 组宿主替身、9 个旧围栏、Node 58/58、移动合同、P5 50 项、CI 静态 34/34、新围栏及 diff 检查均 exit 0。

## 后续门

先审批事件版式、旧版拒写与非空升级/回滚、容量和批次回执。再在批准的隔离安装验证 500 行重启重放、坏尾行与异常回滚、并发 CAS、撤权与错成员、非空恢复拒绝和旧版行为。未新增可写原生测试入口。Android 编译、Compose、Room、SQLCipher、MemberGate、真机、真实文件及同步均未验。C3b 仍待 C4 原生验收。既有 C2b 新 kind 对旧二进制的限制不变。

## 文件范围

```text
docs/quality/06c4-batch-local/BatchProjection.kt
docs/quality/06c4-batch-local/BatchTest.kt
docs/quality/06c4-batch-local/batch.patch
docs/quality/06c4-batch-local/check.sh
docs/quality/06c4-batch-local/fence.py
docs/quality/06c4-batch-local/green.txt
docs/quality/06c4-batch-local/oracle.mjs
docs/quality/06c4-batch-local/red.patch
docs/quality/06c4-batch-local/red.txt
docs/quality/06c4-batch-local/README.md
```
