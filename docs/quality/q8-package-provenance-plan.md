# Q8 桌面默认构建来源与离线包准入（专项待办）

2026-12-26 · 审查基线 `2fc7026656e221c64862b21159761dfc57c772e8` · P2 工程交付门禁。**拟定实施方案，未改变既有默认/候选编译工作流，未执行 Windows 打包或安装、未获得正式发布或再分发许可。**

## 已核实的差距与兼容边界

- [历史打包](../../p1/package.ps1) 的 `-OutputDirectory` 只区分输出目录以及 NSIS 的 P1/P2 候选名称；输入始终为当前 `CARGO_TARGET_DIR/debug/healthdesk.exe`、同目录 DirectML.dll 和 VS x64 CRT。空目标目录、WebView2 微软签名、安装后文件摘要相等都不证明 EXE 来自当前提交及预期 features。若最后在同一 target 构建过显式 R3/安全卡/P4 等调试候选，随后误用默认打包命令，可以把该候选 EXE 放进默认文件名；例如 [原生 R3 门槛](../../p1/core/src/main.rs) 的 candidate 由编译 feature 决定。未发现线上包已发生该误配、未声称候选功能自动联网。
- [历史进度](../../PROGRESS.md) 已使用“事先编译，然后 package.ps1 -Verify”以及 “-OutputDirectory <空隔离目录>”制作隔离调试候选的流程；不要硬改而使 DSH/日用机的已知调用失效。历史候选名称不等于签名/正式发布。
- [独立程序更新候选](../../p1/package-updater-candidate.ps1) 自有独立 src/web/target 和 staged Cargo.lock、app-updater 配置、签名及产物，不能用共享默认 target 或本方案的默认 feature 集替换；D6 暂缓。
- 已有 OCR 模型输入及实际 EXE 内嵌字节验证；本轮新增调用是完整性门禁，**不是构建来源、features 或 DLL 再分发权利的认证**。P5 前收尾账本第 08、15、20、21 项继续保留各自未通过的物理与权利边界。

## 计划：单独封存默认构建，不信任既有共享产物

1. 在明确授权的一次 Windows 工作流内，先校验源 HEAD、tree、差异及锁定输入，拒绝用修改过的 tracked 源文件或忽略的任意源码伪造提交号。采用新的临时 detached checkout 或只含既定 Git tree 的快照；不得清理、stash/reset DSH 正在修改的原目录。仅复制已识别并通过校验的忽略资产（四个 pinned OCR 文件；已签名 WebView2 安装器等）；未提供必要资产时安全停下。
2. 使用独立 web 和全新 Cargo target，锁定 Node、npm、Rust/MSVC、平台与 profile；在本地缓存允许范围执行 `npm ci --offline`、实际前端构建及 `cargo build --locked --offline --no-default-features`（以当期确认的 x64 target/profile 为准）。Cargo 根节点从实际 `cargo metadata`（同 manifest/target/flags）核对 features 为空；从真实 compiler-artifact 确认 EXE 路径，不扫描共享旧 target。RapidOCR 第三方 build script 所需预编译运行时缓存另查，Cargo --offline 不保证任意 build script 不联网；缺缓存须另获许可或显式停止，不隐式下载。
3. **构建与封包同一受控流程。** 它直接核对实际 EXE 的 OCR 字节、原生默认能力负控及发行目录 runtime；在其私有 staging 中形成机器可读清单：Git HEAD/tree、两个 lock 摘要、实际目标、profile、根 features、工具链版本、前端 dist 内容清单摘要、四个模型摘要、EXE/DirectML/CRT/WebView2 安装器摘要、构建调用/退出状态及产物绝对路径（可交付目录记录相对路径）。随即只封存此次构建产物，封包前后重新核对 SHA；不接受 renderer、环境变量自报 features 或孤立手填 manifest 代替真实构建和 native 闭集验证。摘要证明同一构建的可追溯性，不声称能防拥有本机编译/文件控制权限的恶意操作者伪造，也不等于代码签名。
4. 普通调试候选可沿用原 `-OutputDirectory` 明确隔离，不得使用默认稳定包的名称、清单标记和发布路径。初期将新流程做成独立默认稳定候选门禁；保留原 P1 development 打包与 `-Verify` 用法（不自动升级/覆盖日用安装），待专项 RED/GREEN、CI、实机和 DSH 调用兼容复核后再逐步切换正式交付入口。
5. 合成独立账号上运行真实原生 IPC 闭集负控，确认 R3、安全卡、独立私密调试、全部 P4 实时联网/环境历史与程序更新按默认合同关闭；合法普通模块与登录原生正控仍可用。无 Windows GUI/实测能力时只执行合成文件/源路径合同，记录其局限，不能用 Chromium mock 代替实际 EXE。

## 验收用例（本方案登记，以下尚未执行）

| 负控或正控 | 期望 |
|---|---|
| 旧 target 的正常默认 EXE、候选特性 EXE 或不同 commit 的 EXE 复制到输入目录 | 不进入默认稳定候选封包；不得靠外部文件名或自报字段通过 |
| 缺清单、手填“无候选 feature”、真实 metadata 根 feature 非空、编译退出非零、compiler-artifact 指向旧/异目标 | 拒绝 |
| 工作树有未授权 tracked 修改、源 tree/锁摘要不符、dist 摘要漂移或不明代码输入 | 拒绝默认清单；保持本地修改原样 |
| 清单生成后 EXE 或模型/运行时字节变化、缺必要 DLL/模型、离线依赖未缓存 | 拒绝发布，不覆盖已有包；不得静默下载或绕过摘要 |
| 实际新 target + 正确源、锁、零根 features + 合法模型/运行时 + 默认闭集负控 | 才生成可追溯、独立的默认稳定候选包及清单；不安装、不自动开放功能 |
| 仍使用 `package.ps1 -OutputDirectory <empty>`、`-Verify` 及独立 updater 签名候选旧合同 | 适当保持历史调试流程与隔离；候选不得伪装默认稳定包。签名、真实更新、物理验收另行授权 |

下一步：先审确认的 Windows 构建工具及缓存、DSH 日用构建命令与可执行文件出路，再以独立脚本 RED/GREEN 完成封存准入。记录所用确切提交、指令/退出码和实际样本；未获得好版本发行材料及外部许可前不发布。
