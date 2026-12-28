# SD01-B · v1 合成契约与未开放门禁

## 输入与黄金事实

fixtures/sport-contract/v1 下 encode.py、fixtures.sha256 原样来自 bdfe371217a4860f9985d5e898f0196354f92251:mobile/health-source。运行时生成合成字节，不提交 4 MiB 填充文件。vectors.tsv 映射到拒绝或精确 UTF-8 LF 字节（末行含 LF）。仅合成测例使用此无自由文本的语法，不能把它当作可接受外部数据的解码器。

- 首行 v1、运动枚举、UTC 起止 Unix ms、原始两端 offset、timer ms。第二行距离读数或缺失。lap 为起止相对 ms、timer ms、原始米数字串。segment 为独立区间。point 为相对 ms 和读数。读数依次为指标、原数、原单位、精确十进制数、规范单位、统计方式、来源。单个空格分隔，缺测为独立的减号，零有效。暂停覆盖与 active 未知，不能从差值推算。终点采样可保留，统计仍半开。不保留轨迹或设备序号。
- U07 Exercise.kt 的 HEART_RATE bpm 0–300（瞬时整数），SPEED m/s 0–150，CADENCE rpm 0–500，POWER W 0–10000，ALTITUDE m ±12000，DISTANCE m 0–10000000（累计），STEP_RATE steps/min 0–500，STROKE_RATE strokes/min 0–300。原数最多八位整数、九位小数，不接受指数和非有限。cm、0.01-km/h、half-rpm、half-strokes/min、1/256-m/s 分别精确除 100、360、2、2、256，按 U07 修复 0a6138637f15bf6f76a06b6ef692248093dc1b1d 保留原始数和单位以及精确分子/分母；可有限表示时精确，不可有限表示时仅展示使用小数点后 9 位 HALF_EVEN，标记 rounded，范围和身份不以展示值处理。旧 v1 有限 fixture 的规范字节保持不变。新增 ratio.tsv 对照带原字段、原数和源单位的精确分子/整数除数、展示值、rounded。原时区证据不够则待核，FIT UTC 不代表当地日界。旧版投影见 source-inventory.md。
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
python3 docs/sport/check_native.py
# Linux 隔离 library 需先按 p1/fetch-ocr-models.ps1 就位四个已验 SHA 的构建资源
python3 docs/sport/check_native.py --library
# 完整环境另跑
cargo test --locked --manifest-path p1/core/Cargo.toml --test sport_contract --features sport-workbench-candidate
```

## 验证记录与边界

2026-12-28，Python 3.12、Node 24.22.3、Rust stable 1.101.0。SD01-A 69549eb4544e13dcd085d4337714d7a3ee86127f、SD01-B 初始冻结 6f7db4d6ec8dd1222c41d378705396581fbc2332。清单 90/57/237/173，抽取源码谓词 6404 个值，SQLite 4/4，SHA 18/18，U07a–i 通过，Golden.kt 8 正 10 负。npm run build 通过。完整 cargo test --locked --manifest-path p1/core/Cargo.toml --lib activity::tests 在 Linux 缺 glib-2.0.pc。未验完整 Windows、实机、全部 feature 组合、旧程序与恢复。+3200 继续保留提案状态。

- check_native.py 用临时 manifest 和核心锁文件副本编译实际 Rust 测试（sha2 0.11.3）。2/2 通过。exact_facts 独立构造并比较 8 份黄金事实，synthetic_files 核对 18 个源 SHA，逐字节解析 FIT 6 正 10 负，与 Kotlin 逐项比较时间、距离、圈、timer、观测单位、缺测与真零。base.fit 223 个截断前缀和 223 处各翻一位均拒绝。未设置 SPORT_FIXTURES 时另验 Python 临时生成路径。XML 只核对摘要与目标事实，Rust 解码仍待 SD02-B。
- p1/core/src/sport/parsers/fit.rs 仅由候选测试引用。支持的合成子集限单场骑行、协议 1/2、profile 2100/2160、文件与可选 creator、心率/踏频/功率、圈和 session/activity。丢弃序号，拒绝位置字段、开发字段、压缩时间与未知类型。没有实际品牌文件兼容结论。未接入成员、票据、回执或 UI。
- --library 只在临时清单中排除 Tauri 和 tauri-build，并把 rapidocr-core 改为 load-dynamic（原 ort-sys 下载报 UnknownIssuer），保留实际 lib.rs、既有测试和 SQLCipher。构建用模型按 p1/fetch-ocr-models.ps1 校验 4/4，未运行 OCR。无日用配置、锁文件或构建脚本变更。此项不覆盖桌面壳、真实旧二进制或签名安装。
- 隔离原库实跑 activity:: 3/3（跨午夜/重叠/锁定/备份、TCX 精度边界、导入切换恢复撤销冲突），sport_tests:: 2/2。v1–11 逐版只读结构不变，读写升级对照新库，75 个带旧标记但缺表的值和 80 个候选标记值被当前打开逻辑拒绝。合成 SQLCipher 缺回执时 DDL 与 user_version 同回滚，独立构造的 3211 空结构经现有 open 只读及读写均报 restore.schemaUnsupported，磁盘字节未变，再以 encrypted_db 只读核对 raw 和结构。此项没有保存运动业务事实。

- 同一隔离 lib 测试程序追加两组定向回归，合计原库 33/33。普通导出与 v1/中断恢复 23/23，家庭配额、范围、资料恢复和未知结构 5/5。仅证实旧功能。以下 TEST_BIN 取自 --library 输出的 Running unittests 路径，使用持久的临时 CARGO_TARGET_DIR 以保留测试程序。

```bash
"$TEST_BIN" --test-threads=2 ordinary_export:: tests::version_one_profile_and_backup_keep_measurements tests::recovery_after_process_exit_at_three_boundaries
"$TEST_BIN" --test-threads=2 accounts::family_backup::family_budget_tests accounts::family_backup_tests::ia4_backup_preserves accounts::family_backup_tests::ia4_member_restore accounts::family_backup_tests::family_menu_only accounts::accounts_ingest_tests::recovered_family
```

### 继续工作前

1. 从本候选 HEAD 开分段提交。完整 Windows 上先复验默认/候选的主窗探针、旧 TCX 入口、R2/R3、私密域与 W12 feature 组合，运行实际旧程序拒写。用有效域回放补齐全部组合，不能用缺表测试代替。不得预设 +3200 已批准。
2. 审核通过后再统一 codec、写入器与恢复 preflight。先增加源身份、精确事实、原子事件与投影、冲突回执和票据的负控，再连单条 FIT 的原生闭环。UTC 日界不确定时待核。单独核验 SQLCipher 重开、备份、撤销和超配额失败。旧入口遇到增强记录需先有版本隔离。
3. 后续按 SD02-B、SD03、SD04 顺序推进。没有业务 IPC 与真实来源 DTO 前不展示增强 UI。视觉以原包两张 1440×900 PNG 与 HTML 为准，验中英、明暗、缩放、键盘、窄窗、四曲线、圈次和来源选择。SD05/06 保持范围外。

## SD01-B · Dot 接手对齐（2026-12-28）

独立基线 bda4c6b41137e094a2147e85ed98ae73cb60469c，参考已冻结 U07 0a6138637f15bf6f76a06b6ef692248093dc1b1d；不修改 Android、R0、默认功能及真实 profile。ratio.rs 与 Golden.kt 共用 ratio.tsv（19 正、9 负：0、0.01/10/20/25/36 km/h、上界及越界、缺测、错单位、词法、相同展示值但原始身份不同）。`fit::canonical` 由原定向测试提取为共用函数，原始 18 份 FIT/TCX/GPX fixture 和 facts 不改，SHA 18/18。云端意外重置后实际重新编译核验：Rust 1.101.0 `cargo test --features sport-workbench-candidate --test sport_contract` 3/3（独立事实、FIT 6正10负和223截断+223翻位、比例向量）；Kotlin 2.0.21 从精确 Git blob 重建 U07 与固定 contract 后独立 Golden.kt 19正9负、旧18 fixture 8正10负全部通过。JDK21/Jackson 固定摘要；Golden.kt SHA256 89b0abec973c9d3b42963c0d8893d6104536e4ca23d3ab1e8fb5e14620238508，ratio.tsv SHA256 8217354525be0610f0710b404999af1a894597b82605d5242edc9a87ce954cfe。

## 未开放边界

本提交只调整候选测试原生契约/合成 golden；未运行完整 Windows/Tauri/真实设备、供应商接口、真实成员 profile 或旧二进制；未批准 +3200 迁移。后续 SD02-A 使用单独隔离 SQLCipher 验证。

SD02-A 合成隔离原生纵切已完成，[实跑证据与真实 profile 待验边界](sd02a-dot.md)。不批准 marker。

2026-12-28 Windows 独立 SD02-A：在 92e6d94 实跑 Rust/MSVC + SQLCipher，候选4/4、契约3/3、fixture18/18、schema4/4。真实 access_context 组件 guard 接入 test-only Gate，红测证实 preview/replay 退出验权漏检两项，修后候选11/11（含事务前后撤权与 reconcile）、contract3/3、OFF各0。完整证据及当前生产接线门禁见 docs/sport/sd02a-win.md。仍未打通真实 Vault / ActivityEvent、未批准 +3200、未验旧 EXE/全应用、无业务 IPC。
