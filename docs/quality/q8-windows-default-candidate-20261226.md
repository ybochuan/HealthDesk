# Q8 · Windows 默认构建候选本机验证（2026-12-26）

对象是独立分支 `feat/q8-provenance-dot-20261226`。本机验证候选不等于日用安装、第三方公共分发许可或正式发布；没有合入 main。对照[冻结验收矩阵](q8-default-build-provenance-acceptance.md)、[构建器合同](q8-default-build-provenance-implementation.md)、[介质双人复核](q8-windows-media-review.md)。

## 来源与本机验证准备

- 本次选择的构建源码：`8dd7b74cb09001c638eda382c6215945eefe83c9`，Git tree：`c2b362c860da9bea1f84de0f20cafea19e34ba2c`。模型、CRT、WebView2、ORT 分开固定；未使用其他项目、日用或天气的编译 target。
- 两项 Windows 介质只准入本机隔离验证。WebView2 的运行时版本来自固定 WinGet x64 记录，不把安装器资源版 `1.3.327.23` 当成内嵌浏览器版本。ORT 归档限量静态解包；原归档、两个成员及本机缓存各自复核，不执行介质、不推断二进制再分发权。
- 第一次实际 Windows 导出被逐字节检查拒绝。系统 Git 配置 `core.autocrlf=true`，787 个已跟踪 blob 在归档内的 CRLF 有别于仓库；不是缺文件。仅对构建器自己的 `git archive` 子命令设 `-c core.autocrlf=false -c core.eol=lf`，不改系统配置、不放宽任何 blob 检查。真实小仓库的反例及正例已加入合同测试。
- Windows 中文系统上的 E2 源树验收器另发现：Git 的 NUL 分隔 UTF-8 路径被默认代码页误解；严格 UTF-8 解码后目录集合正确。只改捕获 Git 文本的子进程，不改路径准入或系统代码页。
- 另一轮默认原生实编在 openssl-sys 找不到 `nmake` 后正确中止，未生成候选。在真实已安装的 MSVC x64 开发环境补齐进程级 `VCINSTALLDIR` 后从**再次新建的**私有 target 重新运行；不沿用失败 target 或任意历史产物。
- Windows 本地根级合同 `node --test p1/*.test.cjs`：66/66，0 跳过；Web `npm test`：399/399，0 跳过。这些是自动化用例，不是安装或真实 P6 结果。

## 验证方法

1. 从上述精确提交，使用本机 Visual Studio x64 开发工具链、Node 24 和预先审核的离线介质。入口 `pwsh -NoProfile -File p1/package-stable-candidate.ps1 -Commit <完整SHA> -OutputDirectory <新的隔离目录>`；从 Git 归档、新 web/dist、新 Rust target 构建。对原生源、编译结果、环境、封包及发布收据逐层核对。
2. 静态读取候选 NSIS 的成员目录，以 `7z l -slt -ba` 核对完整集合，再以 `7z x -so -spd <候选安装器> <精确成员>` 分别流式读取；逐个核大小/SHA256。程序及四个 CRT 对照同次发布物，DirectML 与 WebView2 对照审核锁；不执行安装器。
3. `HEALTHDESK_SMOKE_MODE=q8-default-closure`：运行同一次候选中发布的默认应用 EXE，在独立随机 `HEALTHDESK_TEST_ID`、临时 WebView2 配置及新合成账号下验证真原生 IPC。正控为成功注册、进入真实成员会话；负控为候选禁用、实际业务命令返回正确错误或原生命令确未注册。合法会话不能被随意无效 token 代替；前端 mock、仅看 UI 是否可见均不算通过。


## 17:53 本机结果：构建、NSIS 和独立 P6 均通过

| 项目 | 已核结果 |
|---|---|
| 默认构建 | Windows x64、Node 24.22.3、npm 10.9.4、Rust 1.100.1/MSVC；Cargo 根特性 `[]`，`dev` profile，新 target 的编译事件 `fresh=false`。922 个跟踪文件逐字节验证；275 个前端产物。离线 npm ci、web build、Cargo metadata、Cargo build、实际 EXE OCR gate、NSIS 封包、13 例 WebView2 合成探针均 exit 0。 |
| 构建来源 | 源清单 SHA256 `c9091ef6234f53cb1837a3e53793aaca9e5723a3112cb25bc3b7b7b0194dffbe`，Git 归档 17,057,910 B，SHA256 `f5bb34a2c85f0bc06c0f03d7d0a03169d8736c0aa2c93b7d407202a8c682ca27`。 |
| 应用和安装器 | 应用 96,029,184 B；候选安装器 `HealthDesk-default-feature-verification-candidate-x64.exe` 349,768,056 B，SHA256 `377b94954041d9138b670c88b428d6e3c91857cd1c0742a971bdd215adc5e0f2`。 |
| 候选发布收据 | 清单 `build-provenance.json` SHA256 `9fa0dc82e1e3c431e344109355628eda7ed1cb369593bceddaf948be80aa00a9`；`publication-verified.json` 为 `verified`，收据 SHA256 `2a58045b0bebc9df12380f9de171c4ffbfee6568ab1dc8b40ea81742b1ddf95c`，清单及产物已独立回读。此处“发布”指原子写入新的本地候选目录，并非对外发布。 |
| 真实 P6 | 启动上述候选的 `HealthDesk-P1.exe`，不是安装器。随机隔离合成账号注册、进入普通成员，取得真实 IPC 正控；检查 R3、安全卡、私密预览、P4 设置/探针/分析、W12、updater 的关闭状态。直接只读 IPC 得到各自准确的拒绝码，W12 主命令为 `Command p4_weather_history not found`；`HD_SMOKE_PASS q8-default-closure`，exit 0。Playwright 所用 URL API 有弃用告警，未影响断言，不作正式发布结论。 |
| 分层界限 | 构建时封存的 `nativeDefaultClosure=notRun` 必须保留原样；以上是**随后**绑定同一 EXE 和 manifest 的独立运行证据，测试/文档提交并非构建源提交。源清单仍是 `releaseReady=false`、`installation=notRun`、`signatureOfInstaller=notAssessed`、`externalReleaseAuthorization=notAssessed`。 |

### NSIS 内部数据（7 项，全部与基线一致）

独立的 7-Zip 26.01 静态读取器 SHA256 `77e1d5e6195a2716798be3fcab9d076e7c5dbfb8a015325dd540cba8a5ee7c4b`；未从构建器的封包前清单推断结果。对每一项实际流式读取全部字节，未执行 installer 或提取的可执行文件，未发现多余/重复成员。

| 成员 | 字节数 | SHA256 |
|---|---:|---|
| `$PLUGINSDIR/WebView2.exe` | 295406344 | `00e9d4b9a1fc262393234092f4aa5ec565479caed2801d2df01634a7429674eb` |
| `HealthDesk-P1.exe` | 96029184 | `6ed6d8132082f45d00bd437aa78f9a31cb16de4b4646879d09b5aed48b6e0d16` |
| `DirectML.dll` | 18527776 | `9c9e6d822561c6c41b90e6994b3e8857cf1d66dbfb1e0c4c799c7c89b4e92da1` |
| `msvcp140.dll` | 643512 | `7c26614e1d733892c2deac7e245ce115504b1d80592dd0a01b08e3e5a55f89ca` |
| `msvcp140_1.dll` | 35768 | `206c931bf90fdad8816de3b5e2ef80b2bcaa9406c89ecc05fe6fddffe251e982` |
| `vcruntime140.dll` | 178616 | `d1f4225df2cd877dbf130d5668a021dce3f94118455ff5ec952061c30afc9ce7` |
| `vcruntime140_1.dll` | 50112 | `a7146c08f89fe5b04541ab507cdb59ff7b44534d4ba3c668a426c6450a03434e` |

只保留去标识化摘要在 Git：独立 NSIS 读取日志 SHA256 `04923c2f38f740dda5cb0c088028875668583b8580f7c3c46dcf8c23b4e1fe15`；真实 P6 日志 SHA256 `3cda514da345f4c88da280fc089fcdf5925056e2e53789eb47608a6dad7b94c3`。原始本机日志、合成账号、介质、实际 EXE/安装器、模型、测试临时文件均不提交。

### 尚未验证 / 明确不执行

干净 Windows 无 WebView2 断网首装、旧版升级/取消/重启保留、不同机器安装或 OS 物理行为、商业再分发权、签名及撤销、D6 正式发布均不由此证明。本批只在独立候选分支留存源码/证据；没有合入 main、发起远端 CI、运行安装器、替换日用版或开启联网能力。Q1–Q8 总分及高层用例分母不变。
