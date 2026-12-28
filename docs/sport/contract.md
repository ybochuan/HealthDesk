# SD01-B · v1 合成契约与未开放门禁

## 输入与黄金事实

fixtures/sport-contract/v1 下 encode.py、fixtures.sha256 原样来自 bdfe371217a4860f9985d5e898f0196354f92251:mobile/health-source。运行时生成合成字节，不提交 4 MiB 填充文件。vectors.tsv 映射到拒绝或精确 UTF-8 LF 字节（末行含 LF）。仅合成测例使用此无自由文本的语法，不能把它当作可接受外部数据的解码器。

- 首行 v1、运动枚举、UTC 起止 Unix ms、原始两端 offset、timer ms。第二行距离读数或缺失。lap 为起止相对 ms、timer ms、原始米数字串。segment 为独立区间。point 为相对 ms 和读数。读数依次为指标、原数、原单位、精确十进制数、规范单位、统计方式、来源。单个空格分隔，缺测为独立的减号，零有效。暂停覆盖与 active 未知，不能从差值推算。终点采样可保留，统计仍半开。不保留轨迹或设备序号。
- U07 Exercise.kt 的 HEART_RATE bpm 0–300（瞬时整数），SPEED m/s 0–150，CADENCE rpm 0–500，POWER W 0–10000，ALTITUDE m ±12000，DISTANCE m 0–10000000（累计），STEP_RATE steps/min 0–500，STROKE_RATE strokes/min 0–300。原数最多八位整数、九位小数，不接受指数和非有限。cm、0.01-km/h、half-rpm、half-strokes/min、1/256-m/s 分别精确除 100、360、2、2、256，不可有限精确表示时拒绝。原时区证据不够则待核，FIT UTC 不代表当地日界。旧版投影见 source-inventory.md。
- 仅合成成员。单文件 4194304 B，4096 观测/场，16384/Reader，256 圈或段，10000 FIT 消息，7 天。候选票据 20 张/会话、原始总计 16 MiB、单调 300 秒，解码峰值未验证前不得开放。每块 ≤256 点且 ≤65536 B，raw 页 ≤512 点，plot 每指标 ≤2048，游标绑定活动、源版本、指标、范围及读取代次。旧 TCX 限制独立。

## 候选结构与事务约束

candidate.sql 仅供测试。分区由原生成员库内本地来源决定，身份键为分区摘要、实际文件 SHA256、稳定记录定位符，版本单调且不可变。同版本不同事实冲突，异文件同场须人工确认。文件摘要不授权。content_sha256 在黄金测试中对规范事实字节计算，不能抹掉原单位或缺失。提交摘要必须覆盖全部票据的稳定来源与事实摘要、决策和目标预期版本，重复操作同摘要返回原回执，异摘要冲突，未知结果只核对。

复制次序为 batch（延迟检查提交操作）、source、session、chunk、interval、activity_events、link、head、operation。必须同库同 IMMEDIATE 事务。SQLite 只保证结构约束，仍须 Rust 验证不可变、账本顺序、块连续性与摘要、主源活动状态、CAS、旧摘要回放及 receipt 对账。sportImport/Attach/Select/Undo 只允许原生创建版本化事件。附加不增加统计，切换重跑 overlap 和投影，后续有影响性修订拒绝撤销。禁止旧接口改写不能证明一致的增强摘要。未实现前不得写 sport marker。沿用 input.invalid、record.stateConflict、restore.schemaUnsupported 等已登记语义，新增错误须先登记双语和扫描。当前无新错误和业务 IPC。

## 复验

仓库根执行以下命令。JVM 使用独立导出的 U07 源目录 U，另按其 check.sh 取 b7f422619aef3fff37c2aed776514a12c32821ea 的 Scope、SleepRules、DailyStepRules 到 K。编译器 2.1.21、JDK 21、Jackson Core 2.16.1 按原脚本 SHA 校验。K 下放编译器及依赖 JAR，stdlib 命名 kotlin-stdlib.jar。仅临时构建。

```bash
set -eo pipefail
D=$(mktemp -d)
export SPORT_FIXTURES="$D"
V="$PWD/fixtures/sport-contract/v1"
python3 docs/sport/inventory.py
python3 -B docs/sport/marker_test.py
python3 docs/sport/schema_test.py
python3 -B "$V/encode.py" "$D" | diff -u "$V/fixtures.sha256" -
(cd "$D" && sha256sum -c -) < "$V/fixtures.sha256"
echo "f5f8ef90609e64fec82eb908e497dc7d81b2eb983fe509b870292a193cde4dfb  $K/jackson-core.jar" | sha256sum -c -
java -cp "$K/*" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler -no-stdlib -no-reflect -cp "$K/kotlin-stdlib.jar:$K/jackson-core.jar" "$K"/*.kt "$U/src/main/kotlin" "$U/src/test/kotlin" -d "$K/source.jar"
java -cp "$K/*" org.healthdesk.source.BoundariesKt
(cd "$V" && java -cp "$K/*" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler -no-stdlib -no-reflect -Xfriend-paths="$K/source.jar" -cp "$K/kotlin-stdlib.jar:$K/source.jar" Golden.kt -d "$D/adapter.jar" && java -cp "$D/adapter.jar:$K/*" org.healthdesk.source.GoldenKt "$D")
rustc --edition=2021 --test --cfg 'feature="sport-workbench-candidate"' p1/core/tests/sport_contract.rs -o "$D/contract"
"$D/contract"
```

2026-12-28 合成验证：清单 90/57/237/173，抽取源码谓词 6404 个值，SQLite 4/4，SHA 18/18，U07a–i 通过，Golden.kt 8 正 10 负。Rust exact_facts 独立构造期望并比较 8 份事实字节，负控标签 10 个。两端读原始输入的结果另列。npm run build 通过。完整 cargo test --locked --manifest-path p1/core/Cargo.toml --lib activity::tests 在 Linux 缺 glib-2.0.pc，不能算通过。未验完整 Windows、实机、全部 feature 组合、旧程序与恢复。+3200 继续保留提案状态。
