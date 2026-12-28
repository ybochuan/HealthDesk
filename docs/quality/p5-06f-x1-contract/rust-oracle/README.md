# P5-06f X1 追加：真实桌面 Rust 纯解码函数差分审计（2026-12-29）

**F0 / test-only**。承接 [44dc7c8 X1](https://github.com/ybochuan/HealthDesk/blob/44dc7c8713926ce83b8b5d4ee2b8e5739348a170/docs/quality/p5-06f-x1-contract/README.md)。原候选的合成 469 项／TS统计7项已实际通过；此前云端无Rust工具链，本次找到已核官方工具，真实编译原Rust**纯函数抽取**进行更强复核。无Vault、密钥、真实身份、数据库、Android/native授权、生产schema或交换。严禁据本报告开启X2/真实私密数据。原桌面所有业务源码、旧数据、原授权与归档不改。

## 1. 源、依赖及工具锁

- 原实际桌面 base `3a028883af3fdcb542fd90e47a155d7b21e8b132`，待合移动源 `b34ecaff306678acbdfecf8f33edacfe5873b059`。上一包已验证两树9个B2 blob相同。本次再次读取实际 `p1/core/src/private_space/sexual_health.rs`（blob4177df961056f2f779de0c175a90d960bf16145d，SHA256 9cc35e646d90afe59043b5ced346cfa20f88881aa51f2e2ca75b685bc88839cd）及原 `p1/web/src/b2-schema.json`（blob8b2d113767e6c98299a446d2665e3dfb71c7cd54）。原 `p1/core/Cargo.lock` blob 91277cf601e0b3e3492157a310604b8ac5ce92fc、SHA256 98b75387a74939b202807043c811761dc473ff2483d21d58a17449ab7b61ac79。
- `extract_actual.py` 按真实源SHA校验后，**原字节跨度第1–144、171–206行**，只连接一个 `impl Event {` 包裹符：保留实际 imports、Event/Answer/TestState/Schema、legacy_section、valid_details、summary_fields、date、decode。无改写函数体或 schema；生成纯模块 SHA256 `5333e65f56bb6ba99ce8d43ffccf0f3441e1c4c4a273095dcf996bd26a55a26a`；排除原seal/read_record/context及测试中的真实Vault依赖。在独立临时目录保持原include_str相对路径；只有共享InputInvalid错误类型的最小桩，不构造实际Vault授权。Rust harness还执行原summary_fields，对每个被实际接纳Event核对原date与summary序列化，领域golden检查除展示派生unit外已指定原字段投影（unit展示仍归上一包实际TS oracle）。
- 本次复用另一独立云段已准备的官方 Rust1.101.0 (4fe83d837 2026-12-22)、Cargo1.101.0。官方stable manifest 日期2026-12-24，SHA256 b750ac42a1da37e4f7cb272b27926dccfd7832a5c502ec5706a4bb9c6e1f441f。验证3个tar.xz逐字SHA等于已锁manifest；`verify_toolchain.py` 额外逐一比对安装prefix内相应regular bin/lib/libexec文件87个（rustc22、cargo1、std64）与官方包同字节，rustc/cargo二进制另核SHA及实际sysroot。工具来源仅上述可信归档，未修改共享工具目录。
- Test-only [Cargo.lock](Cargo.lock) 含43个锁定crate（跨平台闭包，Linux实际编译子集），SHA256 `04daf374de9c405a4e8de448edc4aacaae06da2499943e1e19089149fdcabf2b`，使用真实项目chrono0.4.46 std/clock、serde1.0.230 derive、serde_json1.0.157 raw_value/float_roundtrip。初次从独立缓存/官方crate验证50项后，最终锁定实际closure 43项并严格按原生产Cargo.lock checksum重新核验每项、受控解包到临时vendor，`cargo build --offline --locked`，无生产Cargo.lock修改，不编原核心crate。Kotlin继续上一包2.0.21/Jackson2.18.6的11项固定SHA，仅运行新增边缘；原469+7仅因候选词法修复做回归，不能计新增成绩。

## 2. 真实差分结果、RED与最小候选修正

**准确范围**：

| 检查 | 实际结果与解释 |
|---|---|
| 原 X1 469条输入用真实Rust纯decoder重验 | 467条有对应payload判断（121接受、346拒绝），2条只涉及新Kotlin wrapper mode/version，原Rust Event没有该参数，记SKIP；原469的Kotlin已证结果作为对照 |
| 新增边缘fixture | Kotlin 65条均与冻结预期一致；实际Rust可比较64条（27接受、37拒绝），另1条新wrapper版本SKIP |
| 合计真实条件 | 531 条可比较；523条接受/拒绝判断一致，8条旧Rust更宽松差异明确记录；0无法解释差异，0指定投影不等价。三条wrapper-only不算Rust通过项 |
| 更新候选回归 | 原469/469＋统计对比7/7全部通过（旧黄金字节未变），只是修复后的回归，不累计为新功能测试 |

**RED 1（真实严等价假设）**：旧冻结Kotlin候选与真实Rust在初始边缘63条下，实际比较529项发现9条不一致，`compare.py` 默认无白名单时 exit1、清楚列差异。不是编译错误。其中特别发现 `durationMinutes:-0`：实际Rust serde unsigned parser拒，Jackson树会将数值负零归一为0，原Kotlin候选误接受。

**RED 2（新增必要拒绝与零保真正控）**：冻结 `duration-negative-zero=false`，加数值 `0` 与文本 `"-0"` 保真正控；旧Kotlin构件实际运行65组，唯一新期望错误为负零误接收，明确断言exit1。随后只在test-only `../Candidate.kt` 的 `validate` 添加JSON整数token词法检查，树归一化前拒numeric `-0`；字符串 `"-0"` 不触发。实际编译GREEN：数值负零拒、明确0/文本“-0”接受，原测试回归一致。**不修改旧桌面Rust源，不让旧宽松输入自动成为新有效值。**

剩余8项严格白名单见 [divergences.tsv](divergences.tsv)，每项必须精确方向 `Rust=1, Kotlin=0`、ID和理由匹配。分类如下：

- 2条：原Rust Event历史缺section默认为1，新写明确section；仅`legacy-fixture-read` 的合成默认项已验证接受，绝非开放旧档或承诺容纳所有旧输入。
- 4条：原serde BTreeMap details重复key的最后字符串值覆盖之前值，包括前一个词法不合法而后一个合法；新Kotlin拒任何重复键，不丢弃前值而声称保真。实际Rust top-level重复字段拒；这些也没有宽化。
- 2条：实际chrono `%H:%M` +长度门接受原文本 `" 9:00"`、`"09: 5"`；新候选要求规范ASCII HH:mm，拒而不重写时间，不以接收时刻/默认时区补。原合法已存历史应保原文，若未来转换须另行明确审核。

新增65向量另验证实际两端Unicode White_Space（含NBSP/NEL）、真实Unicode标量与异常surrogate、UTF8 BOM/非法UTF8/UTF16、时间和闰年/零年/日期、u16/u32边界、未知状态/原十进制与生殖档案结构；0/未知/源值原文、指定投影及日期语义一致的具体范围见fixture。**“字段全部语义穷尽”仍不可声称**：这是真纯解码器/已选择向量对照，非实际native授权/账本/签名、也非完整协议。

本次实际原始证据摘要（合成case ID与计数，无健康值日志）：
- 初始差分RED日志 SHA256 `c6f5a0b6d4e2ec5b032099f66d9067247923f9cd74014cfebafb25d2fbe74e32`；9条不一致，exit1。
- 负零红灯日志 SHA256 `e1c37cb58d1d0c01f445c842569dde4bb54cc231c65f441b95b37e71c5cbe4d3`；唯一Kotlin新期望错误，exit1。
- GREEN差分 `881deea0b6a46d635813af0e29b827fe3728d5d5a412aeecd7522ac8ea7e3248`；531可比、8已解释、0投影错误、0未预期、exit0。
- 全新独立target复跑上面的runner：实际87个安装文件比对、43项crate closure、源码与原黄金hash、真实Rust编译和新Kotlin边缘固定输出全部通过，exit0；日志 SHA256 `f5b74efb157c982c927011bda7a7fcd6c2795ec94b2464e5e52bd5c8b4752e24`。
- 旧Kotlin回归日志 `f3f4899ffc4c9c3ca1afc40d9735eb113671b9378d0aab4f6b60a1f59590a82e`；469/469、7/7，exit0。实际边缘fixture与两端固定输出SHA256保存在 [output.sha256](output.sha256)，不会因日志用时不同变化。

## 3. 独立复跑

```bash
bash docs/quality/p5-06f-x1-contract/rust-oracle/check-rust.sh \
  /path/to/prior-verified-official-rust-tools \
  /path/to/43-locked-official-crate-archives \
  /path/to/11-locked-kotlin-dependencies
```

Runner校验官方工具目录含stable.toml、3个官方tar及安装prefix，所有crate archive按锁SHA，旧字段输入黄金及新边缘/两端输出固定hash；仅临时目录生成纯抽取crate、编译，真实Rust运行旧469可比子集+新65、Kotlin仅新65，不重复跑旧统计/旧Kotlin用例充作新结果。无联网依赖获取；缺依赖或工具不一致必须停，不放宽锁。独立仓库真实源码/lock哈希缺失时拒；原B2源、普通schema、签名和所有数据均无修改。

复跑差分默认的显式legacy-wider allowlist不能增加反向宽松例，任何差异增减、原始投影变动、wrapper未知或源版本变化需重新审核，不默许改expected。若要重现初始RED，可在独立scratch编译上一冻结44dc7c8的Candidate，运行新边缘fixture并在compare.py不传`--divergences`；保留原case/zero拒绝要求和实际旧parser，不恢复宽松候选，避免错误归因。

## 4. 仍未完成、继续关闭

实际使用原Rust Event纯decoder只证明本次冻结值判定；不证明Rust完整 crate/native API、真实private gate/凭据/KeyStore/加密/SQLCipher、成员主体核对、原始历史/operation/cursor/digest/receipt、授权、附件/linked对象、普通无存在性、恢复/删除、真实Android/Windows/网络/用户健康数据、私密归档/端间交换。旧数据不可因出现宽松边缘自动转换或删掉。局部Kotlin词法收紧不影响任何生产模块。继续等待主线实际宿主、独立X2安全门及T08权限范围；不改变既有M/T/H分母、不触CI/Codex。
