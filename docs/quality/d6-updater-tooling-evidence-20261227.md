# D6 独立打包工具与候选依赖准备记录（2026-12-27）

**范围**：独立分支冻结源码基线 `8c1a23f`；仅下载/校验官方工具、解析依赖、复用既有已审查介质。用户确认 Windows x64、初始检查点、无真实健康档案且不共享宿主磁盘；隔离网络及来宾实际环境仍需执行前复核。未编译候选程序、未生成/读取任何私钥、未安装或访问来宾。

| 输入 | 实际证据 |
| --- | --- |
| Tauri CLI Windows x64 预编译 [官方 2.12.0 Release](https://github.com/tauri-apps/tauri/releases/tag/tauri-cli-v2.12.0) | 7,769,561 bytes，ZIP SHA-256 `78785c9b574bbe4bbfe6cc3008422df068a0f661931a9fa9d13d08407604b6a9`，与官方 Release asset 一致；解包 EXE 15,868,928 bytes，SHA-256 `b9ee3e58c3398abe6c00f3291442712a45e9ed26908ffc81dc2a4f2e361ec173`；直接版本命令返回 2.12.0。 |
| Windows x64 overlay | 原 manifest 的唯一 Windows 依赖表按原打包入口插入 updater 2.14.1 及 reqwest 0.13；暂存 manifest SHA-256 `5fc4b8d9fdc77861825707f62c63b835c332da6af10debfd7f383e25773195e8`。 |
| 精确候选 lock | [d6-updater-candidate-8c1a23f.Cargo.lock](d6-updater-candidate-8c1a23f.Cargo.lock)，146,738 bytes，LF，SHA-256 `94e90c347168b3ad0593e8de4ef8ecb7b8fba86b4303ab484370fac01855a96b`。580 package sections，其中 579 个包均指向 crates.io 且携带 64 位十六进制 checksum，仅本项目是非 registry 包。原 lock 558 项；新增/变化版本 39、旧版本移除 17。Windows x64 解析 415 项，实际 tauri 2.13.0、updater 2.14.1、reqwest 0.13.5；tauri-utils 2.11.0→2.11.1 属候选依赖重解。不是日用 Cargo.lock，未来不同源码 SHA 需重新核验，不直接复用。 |
| [NSIS 3.11 官方 ZIP](https://github.com/tauri-apps/binary-releases/releases/tag/nsis-3.11) | SHA-256 `c7d27f780ddb6cffb4730138cd1591e841f4b7edb155856901cdf5f214394fa1` 与官方 asset 一致，SHA-1 也与 CLI 2.12.0 源码固定值一致。 |
| [NSIS Tauri Utils 0.5.3 官方 DLL](https://github.com/tauri-apps/nsis-tauri-utils/releases/tag/nsis_tauri_utils-v0.5.3) | SHA-256 `5ba143b5db4a87d32d6e7802e033330aae56cbceabe0d1e3ba41948385ad4709` 与官方 asset 一致，SHA-1 与 CLI 源码亦一致。Tauri 的 NSIS 13/13 要求文件具备，makensis /VERSION 真实返回 v3.11。宿主已有 3.04 不是此 Tauri 封包工具。 |
| 原 Q8 Microsoft WebView2 媒体 | 295,406,344 bytes；SHA-256 `00e9d4b9a1fc262393234092f4aa5ec565479caed2801d2df01634a7429674eb`；本次重新读取确认已有 stable-offline-media-lock.json 的尺寸/摘要/版本一致、Authenticode Valid、签名证书指纹一致。没有运行。 |

## 真实执行记录与遗留

- 独立 Cargo home 只复制既有 `registry/index` 与 `registry/cache`（核对索引 api/dl 确为 crates.io/static.crates.io）；不复制任何账号配置或认证材料。原打包规则复用 218 个已跟踪源码输入，未读日用数据库。
- 第一次 `cargo metadata --offline ... --filter-platform x86_64-pc-windows-msvc --features app-updater` 退出 101（缺 updater 索引）。接入官方 crates.io 补全后相同 metadata 成功退出0；再运行 `cargo metadata --offline --locked --format-version 1 --filter-platform x86_64-pc-windows-msvc --features app-updater --manifest-path <独立 overlay/Cargo.toml>` 退出0。未编译、未执行第三方 build.rs，不宣称原生测试或最终打包成功。
- CLI 与 NSIS 缓存放在忽略的 D6 独立工作区，不上传二进制、密钥或媒体。实际构建时，选择仅该构建过程的工具环境；不要改用户/系统 PATH。Tauri 的独立工具路径需按 [bundle config](https://v2.tauri.app/reference/config/#bundleconfig) 与 [CLI 固定 NSIS 源码](https://github.com/tauri-apps/tauri/blob/tauri-cli-v2.12.0/crates/tauri-bundler/src/bundle/windows/nsis/mod.rs) 确认，不能让 build 污染共享缓存、误用旧 NSIS。
- **初次前置检查时发现的介质漂移**：[Tauri CLI 2.12.0 WebView2 工具代码](https://github.com/tauri-apps/tauri/blob/tauri-cli-v2.12.0/crates/tauri-bundler/src/bundle/windows/util.rs) 在离线安装器模式下先对微软 fwlink 发出 HEAD，再按最终 GUID 选择缓存；因此构建端不保证完全断网，即使来宾的最终安装可离线。2026-12-27 实际对微软官方 x64 链接做 HEAD 得 200，最终域名为官方微软分发域，**GUID/URL 与昨日 Q8 介质锁不同，长度 295,200,992**。没有下载或启用新媒体。须先为 D6 独立审查实际媒体版本、SHA-256、签名身份及许可；或另立可固定已审查介质的方案并复验。不伪造 DNS/HEAD、不关闭 TLS、不直接挪用旧 lock 标注为同一媒体。
- 测试签名输入仍需独立的一次性测试身份：仅用于 app ID dev.healthdesk.updatercandidate，Tauri updater 测试签名与来宾 HTTPS TLS 独立；生产及其他产品密钥不复用。确认隔离密钥保存位置、来宾隔离 hostname 和信任后再由 CLI 生成/签名，密钥及密码不入工具输出、Git 或日志。
- 待 M6 模拟器并发工作结束后，按既有隔离脚本运行两套真实版本，固定同一候选 lock（传入 -CandidateLock），复核 web build、OCR 资源、MSVC DLL、真实 NSIS、WebView2 嵌入媒体及两个安装包 SHA。D6-B/C 尚未完成；签名和版本号变化不等同于程序已验证升级。

## 重连后：D6 专用真实介质和打包前后门禁

断线前客户端下载实际已完整完成，重连后重新核对：

- 微软官方不可变地址：<https://msedge.sf.dl.delivery.mp.microsoft.com/filestreamingservice/files/dce095bb-66f3-4fd6-b0f0-fe4592ee7bc4/MicrosoftEdgeWebView2RuntimeInstallerX64.exe>。
- 295,200,992 bytes，SHA-256 `3676000d661ef2532b384d985c4e508862f3f7c0426a9e7c66895c28d9f0c8ac`；Authenticode Valid，Microsoft Corporation，证书指纹 `1C74821BF8D0EC04326C05EAED18ADB3841B44F9`，文件版本和产品版本 1.3.329.19（安装器版本，不能误认为内嵌 WebView2 runtime 安装后的版本）。旧 Q8 media lock 未更改。
- 新增 D6 专用可选 `-D6VerifiedInputs`：独立临时 bundler cache 使用 Tauri 官方 `bundle.useLocalToolsDir`（CLI 源码 metadata.target_directory/.tauri），固定微软 HEAD 地址与长度、程序签名与摘要；从双重核对的官方 NSIS/插件媒体暂存。封包前再查 fwlink，封包完成后强制检查真正生成的 release/nsis/x64/installer.nsi 中 offlineInstaller 及实际 WEBVIEW2INSTALLERPATH 恰指向唯一指定介质，再验证其 SHA、签名、版本，另存脚本摘要。验证失败拒绝导出候选。不修改 CLI，不改变普通候选路径、日用配置或 Q8 许可锁。
- RED：新增 PS 合成测试因辅助实现尚缺退出 1；GREEN：10/10 媒体/NSIS 语义与偏离负向通过。PowerShell 两个脚本 AST 0 错，原有候选合同测试 13/13。实际独立缓存准备入口成功运行，NSIS v3.11、微软新介质暂存后 SHA 与签名复验通过；未运行安装器。C01–C14 仍未执行。
- 原 Q8 已审查 ONNX Runtime 静态库 / DirectML 复制到 D6 隔离 ORT cache，原件和复制件 SHA 与锁一致（2/2）；固定 OCR 模型四件从原已存在缓存复制，均原生 SHA 复验（4/4）。没有下载其他模型或改原本缓存。
- 单独测试用 Tauri signer 已创建，随机密码加密私钥，密码另以 Windows 当前用户 DPAPI 封装；无内容或路径入 Git。公钥文件 SHA-256 `d5d3a4ce3c5f5b924692f8272954d5f31b20140d77d858e16bd25526b3d7e52d`。只用于 D6 app identifier dev.healthdesk.updatercandidate 和隔离 HTTPS 测试域名，非官方发布签名、非 TLS 信任授权。
- 两版本须用此同一 signer 公钥、同一 D6 媒体证据、同一精确候选 lock；构建与 VM 实测分开。VM 网络隔离尚需确认。新媒体仅批准本机隔离候选验证，不表示可对外分发；禁止复用生产签名或放宽 HTTPS 校验。

## 0.1.0 第一次真实封包失败与短路径修补（22:03 后）

- 第一次从 D6 独立 SHA `64afcee`，有效锁 SHA 与上述媒体、公钥身份一致，job=1，已实际 npm ci、Vue/Vite 及 Rust Release 编译；编译日志记录311条。OpenSSL vendored build（openssl-sys 0.9.118、openssl-src 300.6.1+3.6.3）nmake 退出2，候选原生构建失败；未导出安装器、未进入 NSIS 签名或来宾验收。
- 保留原始长路径构建与日志。仅从失败树复跑原 OpenSSL nmake build_libs 退出2，精确 C1083: cannot open compiler-generated file / Invalid argument。源文件存在（绝对长度249），要生成的 `libdefault-lib-cipher_aes_cbc_hmac_sha.obj` 绝对长度266且未产生。故障与传统 MAX_PATH 260 符合，不修改 OpenSSL/编译安全机制。
- 增加 D6 optional 短根 `D:\HD-D6-20261227`：必须与 D6 verified input 一起传入，需普通已准备目录、不允许 reparse point、明确 marker；严格 drive-root、生成叶、绝对长度、路径包含及新工作目录检查。原打包默认路径不变。实测故障对象预计215字符；扫描原 Makefile 4036条对象引用，最长相对86、预计绝对225字符。未改变系统长路径策略、驱动映射或原失败目录。
- 新增4条路径边界合成测试先失败（辅助函数未实现），修改后14/14，原门禁69/69，AST无错。接续使用同一产品源码、独立固定 Cargo lock、OCR/ORT、微软新介质和测试 signer；从新短路径创建完全新 target，不直接复用绝对路径耦合的旧对象。0.1.1 必须等 0.1.0 真实封包通过，不把路径预检作为签名或安装通过。

## 短根真实通过 OpenSSL 后，定位 ORT 空环境变量与同目录续建

- 从 `0c43b31` 的短根重新真实构建，原 C1083 的确切对象 `libdefault-lib-cipher_aes_cbc_hmac_sha.obj` 终于生成 25,703 bytes，完整路径215字符；libcrypto.lib 52,291,072 bytes、libssl.lib 10,490,648 bytes 均实际生成，Cargo 通过该原阻断。
- 后续已编译 updater 2.14.1，但 `ort-sys 2.0.0-rc.15` build script 以101退出，stdout 真实 `cargo:rustc-link-search=native=` 空值、错误 fallback panic。复验 PowerShell/.NET 进程环境：SetEnvironmentVariable(name, null, Process) 仍保留空环境变量；Remove-Item Env:name 才实际不存在。修复仅 D6 启动清理方式，不禁用 ORT、不要切换未知库、保留已有验证的 ORT cache。
- 新增合成测试先红，最终23/23（路径/介质/NSIS、ORT absent vs empty、严谨 manifest 语义比较），原69/69及3个 PowerShell AST零错误。
- 同路径恢复须校验 web/core 源文件逐个摘要及数量、原已构建 dist、version/endpoint/public key/独立工具目录配置、overlay 语义及 Cargo.lock、没有旧 app exe/installer、唯一微软介质、NSIS 工具摘要和 ORT 2/2 固定库。独立实际运行 preflight 退出0，无编译/签名/私钥读取。未直接复制旧长根 .obj；只恢复相同短根 `hd-upd-c4d0f0b907e6` 现有正常 Cargo fingerprint。初次失败日志和短根失败日志独立保留。
- 实际 Tauri CLI 对候选 Cargo.toml 做格式重排（原 generated SHA-256 `5fc4b8d9fdc77861825707f62c63b835c332da6af10debfd7f383e25773195e8`，重排后 `634947f7d1fa8fe26c08db9c567db7d0ea5a91d07b725350975638143782eb02`）；唯一非空格差异是 tauri-build="2" 与 {version="2",features=[]} 官方等价。使用 Python 标准 TOML 解析逐项比较，仅允许此规范化；两边规范化 SHA-256 都为 `499ccf901f5bd68b939b2bea4091daae0518e0c834a19980a232058a0110f452`。保留候选锁 SHA `94e90c347168b3ad0593e8de4ef8ecb7b8fba86b4303ab484370fac01855a96b` 未变，git diff 对产品 core/web 相比8c1a23f无变化。
- 本段仅证明原故障跨过和后段 ORT 恢复前置成立；完整旧版本封包/签名及来宾验收尚待真实结果。

## 0.1.0 真实原生链接已完成，官方 NSIS bundler 单独重试

- 断线后原恢复日志仅90 bytes，确认无 cargo/rustc/cl/link/nmake/makensis 进程、EXE 或候选输出，不盲启动。第二次同根恢复前置遇微软 fwlink HEAD 真实 TLS unexpected EOF；正常重试确认 HTTP200 精确 GUID/长度与已审查D6介质一致，未关闭任何校验。原日志保留。
- 同短根真正恢复后 Cargo 仅编译剩余项（原 OpenSSL 与前端不重做），`ort-sys` 成功；DirectML.dll 实际尺寸18,527,776及 Q8 lock SHA一致。真实 Release 链接 7m18s，0.1.0 候选 EXE 恰 81,541,632 bytes，四件 OCR 与 DirectML 门禁 PASS，链接原 EXE SHA-256 `01a5013c9ae54a801ff0cea5fb4b39d0ae8e036d24b1d6c6dc767cc465a22f93`。
- Tauri 官方真实 NSIS bundler 在类型 patch 后访问自己的微软官方 fwlink HEAD，真实 TLS io: unexpected end of file，中止无安装器/签名/NSIS脚本。原故障日志独立保留。此阶段不能标记封包成功。
- 官方 [Tauri 2.12.0 bundle.rs](https://github.com/tauri-apps/tauri/blob/tauri-cli-v2.12.0/crates/tauri-bundler/src/bundle.rs) 明确对 NSIS EXE 类型固定 marker UNK→NSS；中途失败还未来得及恢复 EXE。实际保留 patched SHA-256 `8ec0fa78606eeb0d3ee3d5bfe996300f9fe131d8224e9adac71bbcabaa980abc`，唯一 NSS marker / 无 UNK。先只在内存反向这一官方 marker，得到原冻结 SHA 完全相同；保留 patched 独立证据副本及字节完全相同的原链接 EXE 副本，然后仅在明确 D6 短根恢复原始字节并重新计算 SHA。非其他二进制补丁，不跳过官方 bundler patch，不使用 no-binary-patching。
- 增加严格 D6 bundle-only 恢复参数仅接收同一保留短根及精确原生 SHA；不能接受第二 EXE/既有 NSIS 输出，必须复验同源/lock/原 config/媒体/ORT、OCR及 DirectML、Windows 0.1.0 版本资源、已固定 CRT/DirectML 资源集合及配置。新增5条合成先失败后28/28，原69/69；实际 bundle-only 只读预检再次遇 EOF 后正常重试通过，完整原冻结 EXE、全部 OCR、DirectML 和版本复验通过。
- 接续运行官方 `cargo tauri bundle`，不重新编译或改变端点、密钥/许可、署名要求、TLS 校验。真实媒体前后锁和签名输出仍是门禁。若 official HEAD 持续 EOF，保留冻结原生结果，不能以新来源/放宽证书伪造包。未执行宿主或来宾安装，0.1.1 仍待旧版真封包。

## 0.1.0 真实旧版候选封包及独立签名核验已通过

- 严格 D6 bundle-only 实际调用官方 CLI 2.12.0（无需重编译），微软 fwlink HEAD 正常成功，真实 NSIS offlineInstaller 脚本引用唯一已核验媒体，NSIS 3.11 LZMA 实际封包、Tauri 签名、原包装导出、D6后置媒体检查全部 exit 0。未执行候选程序/安装器。
- 独立候选五件文件复验如下；断线重连后安装器再次完整 SHA 复验一致。仅保留在 D6 本地隔离候选目录、不向公网或远端分发。
  - `HealthDesk Updater Candidate_0.1.0_x64-setup.exe`，343,588,855 bytes，SHA-256 `374395cbcff3c8577d2fb858d49f2a461819985a4fa39b2c2e9ae2dfc26d2a47`；
  - 同名 `.sig`，464 bytes，SHA-256 `e72aaee4711815f1c6d6e6bf4aed45102eb8c4ca37e160ffcb2085a6dd068a3b`；
  - `latest.json`，711 bytes，SHA-256 `1ca1863dd0f95ce1c94fe1220c0122332b35a6cf7104f9a920eb0c1e0c8acabd`；
  - `Cargo.updater-candidate.lock`，146,738 bytes，SHA-256 `94e90c347168b3ad0593e8de4ef8ecb7b8fba86b4303ab484370fac01855a96b`；
  - `D6-media-evidence.json`，807 bytes，SHA-256 `c27625a6b7b8db8264bb2bdd3e4afed6790c70979ffc92a59505c0df59122792`，实际引用微软介质SHA `3676000d661ef2532b384d985c4e508862f3f7c0426a9e7c66895c28d9f0c8ac`，真实 NSIS 模板SHA `6e026e40d8ef938d37179b58e77e8cdc046befd5337c5a4ef173c638564af469`。
- 复核 `latest.json` version 0.1.0、固定测试 HTTPS 同源精确安装器URL与签名文本等于实际 .sig。单独用 updater2.14.1 实际代码中的同一 minisign 检查 API 和精确锁依赖 base64=0.23.1、minisign-verify=0.3.2，离线编译独立 [仅公钥验证器](d6-signature-verifier/src/main.rs)。运行真实旧候选 exit 0：签名成功，签名所覆盖的 trusted version 为 0.1.0；错版本拒绝；只在内存改变安装器首字节后验签拒绝。没有修改原安装器或读取签名私钥。
- 仅旧版候选封包/签名及离线安装介质门禁闭合，不等于干净VM首装、真实更新、重启保留和回退。0.1.1 必须使用同一产品源码、精确候选锁、测试签名身份和媒体且独立输出，不对已有0.1.0同版本原地覆盖。来宾隔离网络尚需实际核查。

## 0.1.1 初次启动前置异常及入口修补

- 同一精确 lock、旧候选 SHA 再确认且仅 D6 短根下启动新版，首轮进入 fresh 入口前失败：PowerShell 文本替换时意外丢失 D6 fresh 初始化调用变量，运行时将 "=" 当命令。没有构建或签名新版，旧候选和 core/web 产品源码不变。
- 仅恢复该行实际赋值语义并增加针对真实包装入口 AST AssignmentStatement 的断言：先红后29/29。实际从包装入口做合成无效签名占位/不存在一次性 verified input 的负向测试，真正进入 Initialize-D6BundlerInputs 后拒绝，未生成安装输出；原69/69。两个未编译诊断小目录和原日志保留，不复用未完成目录。真实新版本继续使用同锁、原媒体、已验证旧版公钥指纹的独立新工作叶。

## 0.1.1 真实新版候选与双版本验签通过（当晚）

- 从独立包装修补提交 `0b5c929` 的新短工作叶，冻结产品 core/web 仍等于 `8c1a23f`，同一精确 candidate Cargo.lock。真实 frontend build 16.36s，Rust Release 24m57s，OpenSSL/ORT 都通过，四件 OCR + DirectML gate PASS。原生 EXE SHA-256 `86ab0596bdf53e2d6892debebccaf3e2c3b114b410be1e85514f182a02f9712f`，Windows ProductVersion 与 FileVersion 均为0.1.1，81,541,632 bytes。真实官方 NSIS 路径与签名后置核验 exit0。
- 新版五件真实候选文件：
  - `HealthDesk Updater Candidate_0.1.1_x64-setup.exe`，343,610,337 bytes，SHA-256 `039a6060349a2ac30b7ae8616dd0f41d66055700762d18567f2b16d2073d2485`；
  - 同名 `.sig`，464 bytes，SHA-256 `046098ae3fd2774115cf5b48482af38731c3af7c381a81c3f9e7573e8b8080a0`；
  - `latest.json`，711 bytes，SHA-256 `1ab8fb6944a3a4d5f58edda48bca12949b0d85f1578df4289c938a13ac416c0a`；
  - `Cargo.updater-candidate.lock`，146,738 bytes，SHA-256 `94e90c347168b3ad0593e8de4ef8ecb7b8fba86b4303ab484370fac01855a96b`；
  - `D6-media-evidence.json`，807 bytes，SHA-256 `4b2c783f6b51d20c18fd1e765025213abe12a6c52d4ce49788de2253f40c35e5`，真实 NSIS 脚本SHA `f940aafb9459f9765fd3330affd6a28d23cf2c54cef9ac67f1ce2a1f6986d280`。
- 再次实际确认两个版本锁SHA相同、测试公钥指纹相同、微软介质SHA `3676000d661ef2532b384d985c4e508862f3f7c0426a9e7c66895c28d9f0c8ac` 与确切官方不可变URL相同；旧0.1.0原哈希374395cb...2a47仍未改变。两版本独立目录，未覆盖、未上传。
- 独立公钥验证器真实 0.1.1 运行 exit0：签名验证通过，trusted signed version精确0.1.1，错误版本和在内存改一字节数据均拒绝。额外试旧0.1.0签名对应新0.1.1实际安装器，验签明确拒绝。新清单内容与实际签名、固定同源安装器URL一致。
- **本专项当前闭合：两版本真实签名候选及固定介质、独立签名证明。尚未闭合：隔离VM C01–C14 真实首装、升级、重启后的档案保留/取消/无更新/异常/恢复路径。** 未碰宿主日用安装、生产服务、签名或真实数据，不授权发行。下一步按[双版本来宾交接清单](d6-candidate-pair-vm-handoff.md)进入隔离来宾。
