# Q8 默认构建来源核验：本机 Codex 执行交接（专项候选）
2026-12-26 · 审查基线 `33000ba0f994c4f180c8d6a5648a7422ed27d926`。此为只读审查和可执行合同，尚未修改包装流程或执行七组验收，不是发布签名或日用安装授权。

## 源码核查
- [package.ps1](../../p1/package.ps1)：`-OutputDirectory` 只决定输出路径及 NSIS 候选标识；实际输入固定为当前 `CARGO_TARGET_DIR/debug/healthdesk.exe`。OCR 内嵌字节门禁通过不证明源 commit 或实际 features，校验与复制之间也可能被后续同 target 构建替换。旧包误配是明确风险而非已经发生的数据事故。
- [package-updater-candidate.ps1](../../p1/package-updater-candidate.ps1)：已有独立 src/web/target 与签名 staging；其活工作树拷贝不应作为固定 HEAD 的默认包来源证明。保持其既有独立签名/候选流程不变，D6 仍延期。
- [check-ocr-release.cjs](../../p1/check-ocr-release.cjs) 与 [原计划](q8-package-provenance-plan.md)：保留实际 EXE 四个 pinned OCR 字节与 DirectML 摘要验证。本专项另解决构建来源、feature 闭集与封存；不声称可对抗控制编译环境的恶意操作者，不等同于发布签名/许可。

## 独立候选执行路径
1. 新入口建议 `p1/package-stable-candidate.ps1 -Commit <full SHA> -OutputDirectory <new dir>`，只读解析 full commit/tree，使用 Git 确认的源清单和私有临时归档/checkout。拒绝未知源、reparse/junction、共享路径、既有目标，禁止 reset/stash/clean 活工作树。明确核对可复制的四个固定模型和微软签名 WebView2 独立 runtime，不复制未经许可的忽略源码或凭据。
2. 在现有 Windows 缓存能力内独立锁定 web、Rust/MSVC/x64 target，独立全新 target，不使用历史共享产物；`npm ci --offline` 与实际构建（若缓存不满足停止）；锁定 `cargo metadata --locked --offline --no-default-features` 对应的 root package resolve 节点 features 必须为空，不能用 `--no-deps` 丢失 resolve。显式 `cargo build --locked --offline --no-default-features --target x86_64-pc-windows-msvc --target-dir <fresh> --bin healthdesk --message-format=json-render-diagnostics`，检查退出状态和实际 compiler-artifact package ID、bin、profile、features=[]、fresh=false、唯一 exe 真路径位于新 target。限定编译配置覆盖（RUSTFLAGS/ENCODED/RUSTC_WRAPPER 等），仅使用审核工具/缓存，Cargo offline 不等同阻止任意 build script 网络访问。
3. 机器可读 manifest 绑定 commit/tree、两套 lock 摘要、实际 target/profile/features、工具链版本、dist 完整清单（PDF CMap/字体等）、四模型、真实 EXE、DirectML、CRT、已签名 runtime 摘要及构建过程退出码。封包前后在私有 staging 核摘要，绝不接收外部自报清单或既有 EXE 作为凭据。先拷贝已验证本次产物至私有 staging、验证字节，再调用归档内历史 package.ps1 `-OutputDirectory <private>`；为历史脚本的 debug 追加逻辑，设置仅本流程的 CARGO_TARGET_DIR 为本次 target 的三元组路径，不传 `-Verify`。原脚本照常编译/执行合成 WebView2 版本探针，不运行安装包。按新目录同卷 rename 方式原子发布候选结果，已有目标失败保留原包，记录诊断。
4. 新包明确 `default-feature verification candidate`、隔离输出与真实来源证据；不向日用路径安装、不签名、不自动启用任何功能。即使编译正确，仍须下列真实 native 闭集合成用例检验 R3、安全卡、独立私密候选、P4/W12、updater 的默认禁用和普通模块正控；真实 VM/签名/供应商许可单列。现有历史 package.ps1 的普通候选输出与 Verify 用法、独立 updater staging+签名不改、不降低门槛。

## 七组验收矩阵（全部待执行）

| ID | 输入 / 条件 | 必须结果 |
|---|---|---|
| P1 | 旧默认 EXE、同名候选 EXE、外部手填 receipt、旧 artifact fresh=true | 拒绝，不接受外部来源证明 |
| P2 | metadata 无 resolve、根 ID/实际 artifact 不符、feature 非空、目标/profile 不符、重复 executable 或构建退出非零 | 拒绝，不选择不明产物 |
| P3 | 路径 ..、跨盘、同前缀兄弟目录、reparse/junction、已有 target/output、重复文件名 | 拒绝，不读写目录边界外 |
| P4 | Git/tree、两个 lock、dist、OCR 四模型、EXE/DirectML/CRT/签名 runtime 缺件或摘要变更 | 拒绝；不为测试修改真实包 |
| P5 | 暂存、验证、封包或终态发布失败；已存在结果 | 不覆盖旧包/共享 target，不发起安装；合法产物才原子发布新目录 |
| P6 | 实际新 Windows 默认 EXE，独立随机 HEALTHDESK_TEST_ID，普通登录和 R3/safety/private/P4/W12/updater 拒绝 | 真实 native 合成正负控；Chromium mock 不替代；若无法启动明确待验 |
| P7 | 旧 -OutputDirectory/Verify/独立 updater 签名候选合同，新的默认候选名称和清单 | 保持历史兼容，不伪装发布、不运行 installer |

先写纯 Node/PowerShell 保守解析与合成测试（例如独立 validator 严格处理 Cargo JSON 及 manifest，不能作为可独立接受外部 manifest 的准入口），实际 Windows 工具链、缓存、构建和封包跟在定向 RED/GREEN 后。输出精确 SHA、feature 集、真实 artifact、原始失败/成功码和证据；不宣称来源清单不可伪造、不以此完成正式恢复或签名门槛。若资源/许可无法满足，以阻塞和明确缺项结束，绝不弱化条件。

## 实施进展（独立候选）

新增[源码实施与逐项证据](q8-default-build-provenance-implementation.md)，新默认候选入口只构建已知 Git commit/tree 的无特性独立 target，保留历史包及 updater。P1–P5/P7 合成/源码合同通过不代表真实 Windows 封包、P6 或发行权通过；原表作为实施前冻结合同保留。

## 2026-12-26 · 最终整合候选 293a855（本机收口）

[后验同包证据](../34-桌面最终工程收尾验收.md) 记录精确构建源码、真实Windows默认封包、13探针、独立7件成员SHA、同包P6及两组业务补验。原清单 installation=notRun、releaseReady=false、nativeDefaultClosure=notRun、签名/外部授权未评估保持，后验通过不回写清单。干净VM/签名/正式发行仍独立待验。
