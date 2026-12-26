# Q8 默认构建来源 · 独立源码候选实施与证据

2026-12-26 · 实施起点 `49f7784109a565b37606f7d262af40fcb2d19467`（[七组验收交接合同](q8-default-build-provenance-acceptance.md)）。本轮为云端 Node **源码和合成文件/命令合同**，未连接 Windows、未制作/安装实际 Windows 包、未访问真实健康档案、签名凭据、共享 build target、未开启任何功能、未执行远端完整 CI。独立候选不等于发行许可。

## 新入口及约束

```powershell
# Windows x64、Node24、PowerShell7.2+、Rust/MSVC/SDK/Perl/NSIS 和完整离线缓存。
# 在已确认 Git checkout 中运行，指定同一仓库的完整、已审阅 commit SHA。
# 输出必须为同盘、checkout 外、已有父目录中的全新目录（绝不覆盖）。
pwsh -NoProfile -File p1/package-stable-candidate.ps1 -Commit <40位完整提交SHA> -OutputDirectory <新绝对目录>
```

- 新 [入口](../../p1/package-stable-candidate.ps1)、[单进程构建协调](../../p1/package-stable-candidate.cjs) 和 [纯验证器](../../p1/stable-build-provenance.cjs) 不接受 EXE/manifest/receipt/feature/target 或 Verify 参数。从自己 HealthDesk checkout 的已知 origin 解析完整 commit/tree，当前执行的三个入口文件必须和选定 commit 相符（只允许正常 CRLF 检出差异）。对 Git tree 先拒绝链接、子模块、Windows 路径/目录别名、大小写重复、保留名/ADS及遍历，再 Git archive 到独立私有目录、逐文件校验 Git blob 与 SHA256；构建前后反复核对所有 tracked 内容。活工作树未提交变更不用于构建，不 reset、stash、clean 或删除。
- 全新随机私有 build target、npm 独立源码/dist，严格离线锁定依赖；显式 `npm ci --offline --ignore-scripts --no-audit --no-fund --include=dev`、`npm run build`，实际 `cargo metadata --format-version 1 --locked --offline --no-default-features --filter-platform x86_64-pc-windows-msvc` 根 resolve 特性为空；`cargo build --locked --offline --no-default-features --target x86_64-pc-windows-msvc --target-dir <fresh> --bin healthdesk --message-format=json-render-diagnostics` 实际唯一当前 root compiler-artifact、fresh=false、dev profile、空特性与唯一预期 EXE、build-finished 成功及退出码。未知 Cargo JSON 事件、外部 receipt、候选/陈旧 artifact、假构建均无准入路径。拒绝编译/链接/Rust/ORT/registry/Node/Git 等可改变来源的环境覆盖与 Cargo 配置；清空独立 npm user/global 配置；旧 CARGO_TARGET_DIR 值只被替换，不读取它。
- 使用 checkout 既有三个 pinned OCR 模型文件和一个字典、原 `.p0/webview.exe`、实际 MSVC CRT、已存在锁定分发 ORT Static/DLL 缓存。缺件、链接/reparse、摘要、签名或缓存不符停下，不运行 OCR 下载脚本；Cargo offline 不保证不可信任第三方 build script/系统证书验证完全无网络，仅预先核对当前锁定 ort-sys 2.0.0-rc.15 的 x64 DirectML 分发已缓存。不发布工具链、OCR/第三方发行授权已获的声明。NSIS/WebView2 安装器容器可为 x86 stub，不能将其 PE machine 当内部 runtime x64 架构证明；真实应用和 DirectML/CRT 均要求 AMD64。
- 仅 actual 新 target 中的 EXE 和 DirectML 通过未改的 OCR 内嵌字节门禁并封存。实际签名 Valid + Microsoft Corporation runtime、真实选定 CRT 复制到私有查找布局；历史 `package.ps1 -OutputDirectory <private>` 在只指向封存输入的独立环境运行，再次执行相同 OCR/微软签名/NSIS 13 WebView2 版本探针，**不传 Verify，不运行安装包**。历史脚本、NSIS 检测及 D6 updater/signing 源均原样。旧普通候选包名称与历史 `-Verify` 仍可用，不具本专项来源证明，不是正式发布。
- 前后核对 Git及锁、完整 dist 清单、模型、签名 runtime、构建/封存/NSIS输出 EXE、DirectML、CRT 和 ORT cache；历史输出实际文件集合与预期一致才复制至新 publish staging。生成 `build-provenance.json`（schema 1，`default-feature verification candidate`，releaseReady=false，nativeDefaultClosure=notRun），含完整 commit/tree、tracked SHA 清单摘要、两套 lock、工具版本/实际 root id SHA、目标/显式 profile 与实际 features、build/门禁退出状态、完整 dist/模型/原生/运行时/CRT/NSIS输出摘要与私有原日志 SHA；不输出密钥或原始用户路径日志。候选安装器独立命名 `HealthDesk-default-feature-verification-candidate-x64.exe`，内部沿用既有 P2 Candidate 隔离安装身份（不开启 feature、不切日用）。仅在所有前置核对成功后以同卷 .NET Directory.Move 发布一整目录并重验封存，目标已存在或中途失败不覆盖旧包，保留工作目录及诊断；不自动清理共享 target。该来源清单不是抗恶意本机操作者的签名，不能替代 P6 原生默认闭集、实际安装或正式发布。

## 七组按证据层记录

| 组 | 本轮真实证据 | 未关闭的真实验收 |
|---|---|---|
| P1 | Node 入口参数/固定 origin 拒绝外部 EXE/receipt/candidate feature/target、旧 shared path 和 fresh=true；实际 Linux 主程序入口拒绝（exit1、无输出目录） | Windows 当前真实默认 EXE 同源构建与历史候选误用实际负控 |
| P2 | 实际解析合成 Cargo JSON 24 项测试中的根 ID、manifest、resolve features、profile、target、filenames、duplicate、失败 finish/exit、未知 JSON event 负控 | 真 Windows `cargo metadata` 与实际 compiler-artifact 读取 |
| P3 | 真实临时文件夹、预存在目标、Linux symlink、Windows 路径纯函数（..、UNC、跨盘、同前缀、ADS、保留名、CRLF等），Git tree case/path/link/submodule/重复校验 | 真实 Windows NTFS junction/reparse、同盘原子目录发布；CI 会在 Windows 跑 junction 合成负控 |
| P4 | Git blob SHA 与真实合成文件，缺/增/替换源、dist/模型输入、封存替换、PE machine 和 CRLF 负控，旧 OCR payload 测试未弱化 | 真 EXE/OCR/CRT/DirectML/原签名 WebView2 与真正工具链产物 |
| P5 | 真实合成 staging inventory、原目标保留、模拟 move 失败保留、合法本地 Linux目录 rename 对照；没有启动安装程序 | 真实 Windows NSIS 阶段失败/封存重新核对/同卷无覆盖发布 |
| P6 | **未运行**（no Windows host；manifest 明确 nativeDefaultClosure=notRun） | 实际默认含普通登录正控及 R3、安全卡/独立私密、P4/W12、updater 默认禁用的合成 IPC；真实 OS/VM/厂商/签名独立 |
| P7 | 历史包、-OutputDirectory/Verify、updater 独立合同原样；新脚本固定参数/来源、Node源码合同、常设 Windows CI 增加 Node 与 PS AST parse（此处只静态接线） | Windows PowerShell 实跑、DSH 调用与候选名称/清单、独立签名/真实升级，不触发安装 |

合成测试不等于上述七组 Windows 全部通过。此轮只推进 Q8-05.b 来源准入工程，原 Q1–Q8 证据分母与最终评分不改；P6、实际 Windows 默认构建/NSIS、D6/clean VM/正式权利不得提前宣布完成。

## 实际执行

- 新 `node --test p1/package-stable-provenance.test.cjs` 首轮 17 RED（未实现模块/入口）；纯验证器 16/17、接线后 17/17；自审四个新增用例现有实现 17/21，修复后 21/21；第二次自审 origin、未知 Cargo event 两项实际 RED（22/24），另一个路径别名负控原已通过；最终新 24/24，合计新旧四套：
  `node --test p1/package-stable-provenance.test.cjs p1/check-ocr-release.test.cjs p1/offline-webview-gate.test.cjs p1/package-updater-candidate.test.cjs`
  **44 tests / 44 pass / 0 fail / 0 skipped**，exit0。测试 fixture 中的合成 PE/Cargo JSON/模型都从未作为实际包来源。
- `node --check` 三个 CJS、`git diff --check`、错误码 104/26域/65旧码无残留检查、P4契约 85 +5 negative controls，实际通过。真实 Linux 入口执行失败明确显示 Windows x64 only、exit1、无输出目录。
- 独立复制之前允许的 npm 缓存后 `npm ci --offline --ignore-scripts --no-audit --no-fund` exit0，`npm test` 399/399/0，`npm run build` exit0 （Vite 20.91 s，既有 chunk size warning 保留）。云端无 pwsh、Windows Tauri/NSIS/Authenticode/GUI，既有需要真实 PowerShell 的 validate-e2-commercial.test 未复跑；只登记 Windows CI 源码接线，未触发实际远端工作流。
- 原始 RED/GREEN、Linux host拒绝、web build/test 日志保存在独立云端任务证据，未提交生成日志、编译/模型/运行时缓存或用户凭据。


### 真实 Git archive 与失败证据补充

独立云端从本地源码提交 `e66346f2af6866d5e8e16127e01aa5a3c9f5d2e4`（tree `dfbea4ac5d68f9f04104235941fb9e8d36f3d88e`）实际执行 `git ls-tree -r -z --full-tree <commit>`、`git archive --format=zip --output=<fresh zip> <commit>`、Linux unzip 与本轮 `verifyTree(...,{exact:true})`：**907 个真实 Git blobs** 逐件吻合，源清单 SHA256 `fa0d07413f27b771944c31f051615542a54867c6c76dcc97faeb4b1c6d0152e3`；zip 16,929,010 B、SHA256 `398f5c9a6898ffa4e4e8dc558921bc6d17942a3169d1760a09ea8f4608f109d3`。三个运行入口与 commit 原 blob 一致；仅在合成归档内改 Cargo.lock，真验证器拒绝，然后恢复原字节再次全树一致。该实际归档测试与 Windows .NET 解压/真实原生产物分开（下一提交仅证据文档）。

原始测试失败均有记录：首次 16 个 `MODULE_NOT_FOUND`（尚无新增验证器）及 1 个 `ENOENT`（尚无入口），部分实现后 16/17；第一轮新增路径结尾负控实际 `Unsafe path component`，CRLF/PE 两项缺新函数，环境覆盖 `Missing expected exception`；第二轮 origin 函数缺失与未知事件 `Missing expected exception`。不把缺失能力的 RED 冒称为 Windows 实机复现。提交后重新执行四套节点合同 44/44，退出0。

| 原始日志阶段 | SHA256 |
|---|---|
| 初始 RED | `27aaa7eda1548ebcb0f547d827a0a7720c48312109ce8f391ee05d522813f96a` |
| 部分实施 | `804acfc8020ee4debb4843579a0e8945802f06fb2450c658ea90a4db66612a17` |
| 首轮 GREEN | `868487a0ad287f5bfe8c62a0ecbc68301407d74f7126de8900fc83f0a25a096a` |
| 第一轮复审 RED | `10b87522a2b43659cd0066de58a7aa1accef6265ff3ffe0115dd2d46de18e5ad` |
| 第一轮复审 GREEN | `fb23514350929ffaaa2dd2637f7f120aec309c25ac2811cb0ba15ec8c3088146` |
| 第二轮复审 RED | `1d61fd358b7896bc73b60de047c15091dee6844a1695bc0d3f3e094c1605112b` |
| 最终四套合同 | `14045945e340896b7a325b0ebb761e60dafb9bf50f48e43568ac7aa2cb69c108` |
| Git archive 真验证 | `d44b6dcb6239794abd152958343f5e7e2e3c3befa30476ad44daf3a656e1f290` |
| 完整前端399 | `7df8220aededbb006923ee8e6741d89f5b423ef9a4b3cc01b555eaeb02044cdc` |
| Vite 构建 | `30be23b46d27817d98a5ab604f65855f700c68e04db62b281ad8e8f7487efbdf` |
| 源提交后四套合同 | `7bfe0e7e93bcc05755522a1a96ba9044e2fcca178655de226ddb38f0c6fbf456` |
| Linux 非 Windows 准入拒绝 | `766ca84ea1e4d98086b3a69055da0cfd8d63dac7cffa5e84c2ae8bbbc97fdd7a` |

没有实编 Windows/签名或安装证据；当实际 Windows 验收允许时，按新入口从指定全 SHA 重新独立构建并执行 P6 真实原生闭集，云端这份归档 SHA 不可充当外部 receipt。


## 独立复审第二轮：编译输入、介质身份、源树及发布收紧

本轮仍是 P1–P5/P7 的候选验收工具实现，不是 P6 的真实 Windows 打包或发布授权。以远端 `76c22a9915c72d4d0eb69ac4abbd5eb7859d1908` 为基础；云电脑重置前曾观测 24 原有测试通过、12 新失败，但旧临时日志和补丁丢失，不计入本次可复现统计。重建后记录 33 条中 24 通过、9 复审控制失败；修补后追加到 37 条全部通过。原重建 RED 日志 SHA256 `5acefcea3a7809dc4b9f353ce46c5b14c554ba58a5281a1320b1a8401734ee34`。

- 阻断 CL / _CL_ / LINK / _LINK_、RUSTC_BOOTSTRAP、CARGO_INCREMENTAL、CARGO_UNSTABLE_*、CARGO_CFG_* 等已知构建覆盖（大小写无关）。Cargo JSON 全部 compiler-artifact 的 executable 与 filenames 都校验路径；非根 bin 不得声称占用指定唯一 EXE，含 Windows 混合大小写及斜杠路径。
- 新增**提交内置** `p1/stable-offline-media-lock.json`；当前 WebView2 与 ORT 明确 `not-verified`，因此新的默认候选入口在创建构建目录之前拒绝，不能靠提供带 Microsoft 签名的任意 PE 或已存在的 ORT cache 目录通行。不会为未知来源编造 hash 或版本，不能由调用者提交 receipt、参数、自报环境变量来放行。
- 微软官方 [WebView2 分发说明](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/distribution) 与 [官方下载页面](https://developer.microsoft.com/en-us/microsoft-edge/webview2/) 将 Evergreen Bootstrapper 与 Evergreen Standalone Installer 区分，并列出 x86/x64/ARM64。实际归属仍须另行审阅：提交内 evidencePath、确切 x64 离线版本、官方渠道/选择/实际下载 URL、文件摘要/大小、Authenticode 签名证书、文件资源版本及产品名称。签名和 x86 容器 PE 本身不能证明 x64 payload。不要把测试合成版本/签名/hash录入真实 lock。
- 已实际核查 crates.io 的 `ort-sys-2.0.0-rc.15.crate` 源归档（59,054 B；Cargo.lock SHA256 `8d22b0417f1838db5a3ac0b3f98dfe39f6fb73624aa0a27c6bbb5040b9c7db2b`），其 `build/download/dist.tsv` SHA256 `c97e3c8c098d9c704eb7e98bc568254bedd487fad9a61a7acb088d63e5de9675`，明确 MSVC x64 directml 分发 `https://cdn.pyke.io/0/pyke:ort-rs/ms@1.31.0/x86_64-pc-windows-msvc+directml.tar.lzma2` 与供应方列示归档摘要 `f99aaef23f12986abb05924c944d8433521263ad756b462df762a5a982c98405`。原 crate build 脚本仅在缓存目录缺失时执行下载校验，目录名不是成员内容认证。本轮没有下载/执行供应商二进制归档；未来需要对已授权、可取得的归档本体重新计算 SHA/大小、独立安全提取并记录 onnxruntime.lib 与 DirectML.dll 的独立 SHA/大小；实际构建前再逐件比对缓存。两个真实介质身份仍未验证。
- 归档创建后即计算 SHA/大小，在解压后和关键阶段复验。源树逐阶段只接受 Git blob 与约定生成路径：四模型及离线宿主、node_modules、dist、四种明确命名的 Tauri schema 文件；预期之外的 .cargo/config、.env、capabilities、额外模型/生成 PE 等拒绝。依赖树内文件不在该命名空间验证器逐件冻结，npm lock/offline 和后续封闭 dist 鉴别并不等于整个第三方工具链的可复现认证。
- 实际 launcher 不依赖 CWD 查找裸命令：Node、Git、Cargo、Rust、PowerShell、NSIS 等解析为存在的常规绝对文件；npm 使用固定已选 Node 和相邻 npm-cli.js。MSVC cl/link/rc 必须位于已选 VS/VC/SDK 根；INCLUDE/LIB/LIBPATH 绝对目录也仅这些根内，路径/文件 SHA 在 manifest 记录并关键阶段复核。真实 Windows VS SDK 目录兼容性、NTFS reparse、rustup代理最终编译器/SDK 全部依赖、进程隔离和工具来源审核仍是未完成的实机门槛；不声称抵抗拥有主机控制权的对手。若实际 dev shell 包含额外目录/变量，停止并审查，不自动放宽。
- 发布前 manifest 永久为 awaiting-post-move-verification，成功 receipt 只在本次目录身份与完整 inventory 在搬移后核验完成且原 staging 已消失之后独占创建。搬移/末验失配或进程不确定按 `uncertain-unusable`，仅在可核本次目录 inode/dev 与精确 manifest 摘要时尝试以无覆盖搬移隔离；不删/覆盖未知目标、失败时不可安装。Receipt 与 manifest/inventory hash 匹配且命令成功结束才算候选发布，receipt 不是签名、用户授权或外部验证凭证。
- 实际 Windows 真 cargo/ORT/WebView2/NSIS、内嵌 NSIS payload 独立提取并逐字节比对、NTFS 搬移竞态与故障、实际离线安装、默认 native P6 闭集、真实健康档案隔离及签名均未执行。旧 package.ps1 与 updater 脚本未改，没有对日用版、生产权限或主线写入。
