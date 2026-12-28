# SD02-A · Dot 接手的原生单条 FIT 隔离纵切（2026-12-28）

基线 `a3b1f8ca7599d6ac4d5520cb176801c648bbf885`（SD01-B 速度契约对齐）。该批在云端目录意外重置后依据原始生成记录重新恢复，**对恢复后的字节已重新编译实跑**，不是复用重置前的日志。未修改主线与原候选、原 activity.rs/TCX、生产 Cargo.toml/Cargo.lock、默认 feature、main/IPC、Android 或真实成员库。+3200 仍是未批准提案。

## 已做及未做

- `p1/core/src/sport/candidate.rs` 只通过 cfg(feature = "sport-workbench-candidate") 的测试入口 sport_candidate.rs 引用，独立 scratch SQLCipher 新建文件及重开；排斥已有路径、不同 owner、不同精确 schema；user_version 始终为 0，**不是用户 profile marker**。声明性 candidate.sql 不变。Gate 是合成测试权限，不是 Vault/native owner 实现。
- 单条已选择 FIT bytes，4MiB、18个固定 fixture、真实 hash 与 canonical fact hash、严格解析、有界 ticket 20张/16MiB/单调300秒、成员与会话代次绑定。确认时重新 hash/parse；改变暂存 bytes、错 member/epoch、到期、取消、锁定、未确认 UTC 日界、超限均不写。测试内仅支持显式确认 UTC 的合成样本，不把 FIT 的 UTC 当原始当地日、不猜 Windows 当前时区。
- 同一 IMMEDIATE 事务写 batch/source/session/stream/interval/activity_events/link/head/operation。source id 由合成成员分区+真实文件 hash+固定 locator 决定，new 决策 expected revision 0；同 op 与相同请求原回执，异票/版本冲突；同源不重复入账、异源同场重叠拒绝；原始数据留精确 source/fact 摘要，4096 点分17块。兼容样式的分钟/距离舍入参考已有 TCX，保持源事实；该合成 CandidateEvent 是独立新版测试行，未接现有 ActivityEvent 回放。所有字段/原始明细没有经 renderer 提交。原始文件仅短时在 ticket 内存，不写数据库。
- 原始受限 FIT 子集、源与回执真实 SQLCipher 写/重开/精确回读；错误触发器在最终操作行写入时全9表回滚、再提交成功；错密码、错误成员、相同操作重放、损坏 stream chunk/receipt 负控。回执及详情检查 source partition/file locator/source hash、chunk bounds 与哈希、整份事实 digest；只读核账并返回精确旧回执。测试 DB 文件头非 SQLite 明文。
- **仍未验/未接：** 真实 Vault、已有手录/TCX 事件共用 member profile、实际版本 codec 与备份/恢复、实际旧二进制拒写、完整 Windows 主窗和 WebView2/feature 矩阵、真实设备/厂商、真实文件兼容、原生授权跨线程撤权和未知提交故障注入、attach/select/undo、多票据批次、持久唯一来源键跨进程、当地时区/归属确认、原生 UI/业务 IPC。测试内部 event 与真实 ActivityEvent 必须在门禁批准后精确统一；不得把这个 scratch DB 挂给 profile_schema 或日用版。实验 candidate 只覆盖单次 new 与独立合成权限，不把测试 helper 视为真实产品函数。

## 复验与实际结果

- Rust stable 1.101.0 (4fe83d837)、Cargo 1.101.0。工具链按官方 manifest 2026-12-24 的工具归档 SHA256 校验；使用现有锁文件中的 rusqlite 0.37.0、libsqlite3-sys 0.35.0、vendored OpenSSL 3.6.3、sha2 0.11.3、serde 1.0.230、serde_json 1.0.157、getrandom 0.3.4，临时 manifest，不更改产品依赖。实际 `PRAGMA cipher_version` 4.6.1 community。
- 恢复后的云端源实跑 candidate 4/4，旧 sport_contract 3/3（包括19正9负 ratio、旧18 SHA与 6/10 FIT、223 截断和223翻位拒绝）。错密码测试的 SQLCipher HMAC 错误日志为预期负控，测试成功。关闭 feature 后两测试入口各0测试，未声明生产构建通过。第一提交的 Kotlin19正9负与18黄金事实已在相同恢复字节上独立通过。
- 最后一轮被测试的源 SHA256：

```
e178b397e4c7937777995f07475680db731ed793fda6c9a8db8864a76674a2b3  p1/core/src/sport/candidate.rs
412b1527f40d014d4be55c968ab1db16842e639e1ff0832d88442187a541eb6a  p1/core/tests/sport_candidate.rs
50995e6a09e1706bdb756e513182beb34f2c6e501980085d5b1e3b8c7965e31e  p1/core/src/sport/candidate_tests.rs
```

以下命令用仓库根路径创建独立测试环境；既有 check_native.py --library 的生产库定向回归仍另行跑，不因本批独立构建替代。需要 Python3、Rust 与现有 lock 对应依赖。所有构建输出写入临时目录，由使用者清理。
```sh
set -eo pipefail
R="$PWD"
D=$(mktemp -d)
mkdir -p "$D/src" "$D/fixtures"
cp "$R/p1/core/Cargo.lock" "$D/Cargo.lock"
python3 -B "$R/fixtures/sport-contract/v1/encode.py" "$D/fixtures" | diff -u "$R/fixtures/sport-contract/v1/fixtures.sha256" -
cat > "$D/Cargo.toml" <<EOF2
[package]
name="sport-contract-test"
version="0.1.0"
edition="2021"
[features]
sport-workbench-candidate=[]
[dependencies]
sha2="=0.11.3"
rusqlite={version="=0.37.0",features=["bundled-sqlcipher-vendored-openssl","serialize"]}
serde={version="=1.0.230",features=["derive"]}
serde_json="=1.0.157"
getrandom="=0.3.4"
[[test]]
name="sport_contract"
path="$R/p1/core/tests/sport_contract.rs"
[[test]]
name="sport_candidate"
path="$R/p1/core/tests/sport_candidate.rs"
EOF2
touch "$D/src/lib.rs"
SPORT_FIXTURES="$D/fixtures" cargo test --manifest-path "$D/Cargo.toml" --features sport-workbench-candidate --test sport_candidate --test sport_contract -- --nocapture
cargo test --manifest-path "$D/Cargo.toml" --test sport_candidate --test sport_contract
```

## 下一步最小门禁

1. 先运行真实 Windows 前序 SD01 的默认/候选完整组合、旧版真实 EXE 拒写、备份和恢复，确认 marker/DDL 白名单与正式 Authority 的有效会话语义。
2. 通过后将 test-only Gate/CandidateEvent 用实际 Vault 的 operation_guard/member lease 与 ActivityEvent 规范替换，验证真实 legacy/manual/TCX 所有重叠/修订、切换、锁定及备份路径；与现有 schema codec 和事务复核一次完成。不要把合成独立库原样带入日用数据。
3. SD02-B 接受合法有限 TCX/GPX，扩充多文件票据、附加/来源选择/撤销、真正跨进程持久核账；SD03 才接前端明确选择/确认的候选 IPC，SD04 详情读取。任何尚需真机验证的接口继续默认关闭。
