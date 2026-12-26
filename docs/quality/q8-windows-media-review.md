# Q8 Windows 本机介质复核 · 2026-12-26

供 Dot 独立审核。补充 [上一轮证据](q8-media-evidence-20261226.md)，取代其中“未取得归档”的当时状态。未批准分发或更改锁。main 0530743c86c2b58f52c54baf1ab19577f1676bc2 与候选 20cb7affa08576a91f1671bc4f80bceb50e4f03e 合并时保留三份文档双方增量，再整合 ea7b2c711b7a74d45c7b5b5e76887ed96f4a8847。整合点 eb3c1a725a253c3b54a1647046493abf41792ca3。

## 实测身份

curl.exe -fsS -o <隔离文件> <URL> 三次均 exit 0，无重定向跟随。以下为字节数及完整 SHA256。Get-FileHash、Get-AuthenticodeSignature 和版本资源只读检查所在 PowerShell 进程 exit 0，签名判定单列。

- [WinGet 固定清单](https://raw.githubusercontent.com/microsoft/winget-pkgs/4225449a36b022010cafa4860029e511a732e0f0/manifests/m/Microsoft/EdgeWebView2Runtime/159.0.4402.55/Microsoft.EdgeWebView2Runtime.installer.yaml) 2640，ce0ed0e1a8ca8b3ccdaaea3c27fc18d94e09e194cb796716ae376c8724400c24。x64 user 和 machine 均为 [159.0.4402.55 安装器](https://msedge.sf.dl.delivery.mp.microsoft.com/filestreamingservice/files/43207df9-e138-4c66-b6d4-73b5f82d6702/MicrosoftEdgeWebView2RuntimeInstallerX64.exe)。现有 .p0/webview.exe 295406344，00e9d4b9a1fc262393234092f4aa5ec565479caed2801d2df01634a7429674eb，与两条完全一致。Valid，Microsoft Corporation，指纹 B2989172F6DC2A8DD97241B3E4DD10995A85CFA3。外壳 Microsoft Edge Update 1.3.327.23。未重下安装器，未验证内嵌运行时版本及架构。
- [ort-sys 2.0.0-rc.15](https://static.crates.io/crates/ort-sys/ort-sys-2.0.0-rc.15.crate) 59054，8d22b0417f1838db5a3ac0b3f98dfe39f6fb73624aa0a27c6bbb5040b9c7db2b，匹配 Cargo.lock。tar -xOf sys.crate ort-sys-2.0.0-rc.15/build/download/dist.tsv exit 0，3761，c97e3c8c098d9c704eb7e98bc568254bedd487fad9a61a7acb088d63e5de9675。复读确认与先按既有锁请求的 URL、摘要完全一致。
- [ORT 1.31.0 Windows MSVC x64 DirectML](https://cdn.pyke.io/0/pyke:ort-rs/ms@1.31.0/x86_64-pc-windows-msvc+directml.tar.lzma2) HTTP 200，2026-12-26 08:33:08 UTC，ETag "6ac98182-1ef43c9"，32457673，f99aaef23f12986abb05924c944d8433521263ad756b462df762a5a982c98405。归档无额外许可或签名文件。
- DirectML.dll 18527776，9c9e6d822561c6c41b90e6994b3e8857cf1d66dbfb1e0c4c799c7c89b4e92da1，PE 0x8664，1.15.4+241025-1615.1.dml-1.15.fac7597，Valid，Microsoft Windows，指纹 75C77AC2B0CA1DF3BAB130F0653A21192FA78AF3。
- onnxruntime.lib 359948106，62264c006c6071c95d0a2a08e50082015f8da1dfa2de08a8909086c6f76d0a47，Authenticode UnknownError，无可确认签名。

隔离目录 python check.py（Python 3.14.11，本地临时脚本）列举与静态提取两轮各 exit 0。每轮先断言完整归档摘要，再按 raw LZMA2 限制展开 512 MiB、要求 EOF 无尾流。枚举上限 128，实际精确两项，根级 ASCII 原名、尺寸集合完全匹配，仅普通类型 0，无链接、PAX、稀疏或附加扩展头，剩余填充全零。只按上述固定名排他新建，未执行。两个文件分别与前轮登记值及现场 dfbin 缓存大小、SHA256 一致。介质、缓存和日志均不入仓。

## Windows x64 本地回归

Node 24.22.3。以下计数为通过/失败/跳过，取消及 todo 均 0。

- 整合点 node --test p1/package-stable-provenance.test.cjs 为 21/16/0，node --test p1/*.test.cjs 为 48/16/0，均 exit 1。TEMP 为 8.3 别名，换独立长路径定向 37/0/0 exit 0。
- 58e2ce1690d6e90c63805063c6cf081bf042d9ac 仅规范化夹具临时根。恢复默认环境，同命令依次 37/0/0、64/0/0，均 exit 0，后者含前者、旧包装及 updater 等合同。生产路径检查未改。
- p1/web 下 PATH 无 npm 命令，改用 node <本机 npm-cli.js> ci --offline --ignore-scripts --no-audit --no-fund 和 node <本机 npm-cli.js> test，均 exit 0，399/0/0。
- 同一 SHA 执行 pwsh -NoProfile -File p1/package-stable-candidate.ps1 -Commit <完整SHA> -OutputDirectory <同盘隔离新路径>，环境 GIT_CONFIG_COUNT 被拒 exit 1。仅新进程移除 GIT_CONFIG* 环境覆盖后重跑，Offline media not-verified: WebView2, ORT，exit 1。两次 Test-Path 输出均为 False。

独立审核者仍需复核来源、签名范围、版本安全与许可，并单独审查锁变更。未进入 fresh target 默认 Cargo、前端生产构建、四 OCR 模型、实际链接 ORT/DirectML/CRT、NSIS 与内嵌逐字节比对、P6 原生闭集、权限隔离和合成档案冒烟。签名、干净 Windows VM 断网安装升级、物理及发布验收均待办。未操作日用安装或真实档案。

## 独立复核决定（2026-12-26，晚于上述待审记录）

第二位审查者在实际 Windows 主机独立读取固定清单、源 crate、归档和缓存，重新计算摘要；比对 WinGet x64 两条记录及安装器签名；独立在内存静态解包 raw LZMA2，确认无尾流、恰好两个普通成员，重新计算每个成员的 SHA256、核对缓存和 DLL 签名。与上表一致，没有运行安装器或加载 DLL。两项介质身份现批准仅用于本机隔离验证候选；锁中的 reviewed 只表示此范围的身份核验。公共分发、许可证/公告、版本支持、代码签名、宿主日用安装、干净 VM 及 P6 不在本决定内。未来变更任一字节均需重新审查。
