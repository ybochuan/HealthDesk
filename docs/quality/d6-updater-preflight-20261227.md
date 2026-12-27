# D6 Windows 程序热更新：自用版前置复核与隔离实机验收计划

日期 2026-12-27；本专项精确基线 main `60c81e0c5292b1539a0c7206244ca6dab2437584`（PR #15 GAP-01 批1）。独立分支 `feat/d6-updater-preflight-20261227`。不发布、不签生产包、不接触日用或 Codex M5/M6。现有 [更新候选规格](../14-windows-app-updater-candidate.md) 是依据；下文补齐自用 profile、托管决策、可执行门槛和逐项证据，不改变程序策略。

## 1. 实际代码审查

| 范围 | 当前实现与约束 |
|---|---|
| 产品与隔离 | 正常默认没有 updater 插件。仅 `cfg(windows, feature="app-updater")` 构建；候选 app identifier 固定 `dev.healthdesk.updatercandidate`；debug 无频道，Release 的端点和公钥通过构建时 option_env 固定。GAP-01 批1 的 Release smoke 独立根特意不挂 updater 插件，`isolated_root` 固定 channel=None，也不读取日用根：这是隔离安全所需，绝不是更新成功。 |
| 清单与安装器 | `app_update.rs::safe_url/fetch_offer/get_package` 要求 HTTPS、无 URL 账号密码、查询参数或 fragment；包 URL origin（scheme/host/port）必须与清单一致。reqwest 清单禁重定向、20秒超时；ureq 包禁重定向、300秒超时，只接受 HTTP 200，身份编码/长度、MAX_PACKAGE 和验证均受限。对 204 的“无更新”判断依 Tauri 清单协议，需真实测试。不得把 302/CDN 跨域、认证跳转、带签名 query 的资产简单放行。 |
| 签名与版本 | 候选配置 requireSignedVersion=true、allowDowngrades=false。下载通过实际 `update.verify(&bytes)`；`DownloadTracker` 在验证及取消后才可发布内存待安装字节。SHA-256 是证据校验，不是签名或 Windows Authenticode。Tauri 更新私钥与医学参考库密钥独立。 |
| 操作授权 | 检查/下载/安装要求已退出登录且 OS/session fence 有效，busy 排他；取消绑定 transferId，失效请求不能发布；自动安装不允许。安装再次请求清单，要求 version/url/signature 三者相同，否则清空待安装并报变更；网络错误保留已验包但不能绕过再次检查；OS 锁和 signed-out 锁保持到安装交接。 |
| 安装回执 | 写 previous/target，启动时与真正运行版本对比：等于目标才 applied=true，仍旧版 false，其余 unknown；不从 installer 返回或 UI 文案假定升级完成。收据属于独立候选根且有限长度。注意更新器不是自动备份或失败自动回滚工具，实际恢复仍须另测。 |
| 封包 | `package-updater-candidate.ps1` 独立临时 Cargo overlay（updater 2.14.1、reqwest 0.13），CLI 2.12.0，配置真正 release 和 currentUser NSIS、独立 ID/二进制、offlineInstaller WebView2 模式、四个 MSVC DLL+DirectML、model gate；独立 lock、manifest、installer.sig，拒绝已有输出目录。正常旧封包 `package.ps1`/手写 NSIS 不是这个更新 owner。现有 updater 脚本只传 `--features app-updater`，不启用个人功能闭包。 |
| 个人九项候选 | 另一独立分支的产品源码 `829d31f` 已真正链接出九项 personal-full Release，未运行/封包。D6 新主线须待最终集成后重建；不使用其未执行工件伪装新版本。需单独证明 personal-full + app-updater 精确传递闭包、真实日用 app identity/安装 owner、新旧版本兼容；候选 ID 不可直接替换日用 ID，也不可把 debug fixture、旧天气、W12 等加进去。严格与 Muse GAP-01 后三批、GAP-07 运行时矩阵联动。 |

## 2. 当前工具和可用条件（本机已检查）

- Rust stable cargo 1.100.1 / rustc 1.100.1、Node 24.22.3、PowerShell 7 均可用；加载已存在的本地训练环境后 MSVC cl/link、SDK、NSIS v3.04 可用；指定 WebView2 独立包文件存在。未重新验证其 Authenticode（也未启动安装器），需在实际封包时核对。
- 预期的 `cargo-tauri.exe` 在本机既有工具链与用户 cargo bin 未找到；当前指定 Cargo registry src/cache 的 updater 精确依赖没有找到。不能宣称已备齐 Tauri CLI 2.12.0、overlay 两个版本锁包、Tauri bundler 的离线 WebView2 资源或 NSIS 模板。需获得批准后单独准备缓存，然后封包阶段可按锁定依赖构建。**本轮不安装/下载。**
- `Get-VM` 模块存在，但实际 Hyper-V inventory 返回 VirtualizationException；未取得可用的独立可回滚 Windows x64 VM 证据。需用户确认一个隔离 VM（不能用日用安装充当）。云端非 Windows 或只有合成 IPC 的环境不能代替。
- 没有读取、寻找、导出或使用任何真实私钥、令牌、供应方账户或生产数据。没有核验现有签名材料。测试 key/证书/信任库尚待经授权的独立 VM 和安全保管流程；不修改主机信任库。

## 3. 发布路径决策（用户确认前不创建项目、不上传）

| 路径 | 优点 | 必须满足 |
|---|---|---|
| 私有源码 + 单独公开 release-only 仓库 | 可将源代码、Git 历史与日用数据独立保留私有，公开仓库只放经过允许分发的安装器、签名、清单、必要许可说明。 | 公开二进制本身是公开分发，不等同私人自用；先确认发行与所有资产许可。GitHub Releases/browser/download/API asset 可能重定向到资产/CDN 源，尤其 API octet-stream 可能返回302；本轮**未请求**任何资产，不能假设固定直链可通过。GitHub 原生资产若返回任何3xx、跨域、预签名 query 或需要外发长期 token，则当前客户端按设计拒绝。可在经授权的受控 HTTPS 发布域提供同源直返的镜像，镜像只在后台同步已签名固定版本字节并核对哈希、验证来源；客户端仍不得跟随重定向。仓库公开选择必须单独批准。 |
| 私有 HTTPS 更新源（推荐先测试此种） | 自用程序安装器和清单不需要公开；域、权限、发布、回撤由本人掌控。 | 清单与固定版本安装器同一 origin、直接 200、证书受信、无重定向；客户端目前不传自定义身份凭据且 URL 不允许凭据/query，若需认证，应采用已单独批准、受控网络隔离方案；不得把 GitHub token 或秘密写入 EXE/URL。TLS 与 Tauri updater 签名两条独立链，启用受限访问不削弱签名。 |

参考：现有 docs/14 所列 Tauri 官方 updater、CLI、Windows installer 文档；GitHub 官方 REST release-assets 的响应约定（https://docs.github.com/en/rest/releases/assets#get-a-release-asset）。此处链接为下一步核对入口，并未本轮访问外网核定实际托管行为。无论选择哪种托管，必须先在隔离测试环境用实际状态码、最终源、服务端日志验证直返，不得修改项目现有 no-redirect 政策。

## 4. D6 可执行验证步骤

### D6-A 只读前置，本轮已执行

```
node --experimental-strip-types --test p1/package-updater-candidate.test.cjs p1/web/tests/program-update.test.mjs p1/offline-webview-gate.test.cjs p1/package-stable-provenance.test.cjs
node --test p1/d6-updater-preflight.test.cjs
```

- 第一条实际 63/63；PowerShell 包装入口 AST 仅解析，零错误（未运行脚本）。
- 新增 6/6：GAP-01 禁用和真实 ID、HTTPS/同源/禁止重定向/超时、下载验证与发布顺序、安装前 exact 三元组与回执、mock 路由场景、现 staging feature 边界，共 69/69。测试 mock URL 使用 `d6-isolated.invalid` 和无意义签名字串，纯内存分类，不发网络、不签名、不创建 installer、不改变系统。不能据此宣称验证过 Tauri 实际签名或真实 HTTPS。
- 先决项：选最终 main、审查 overlay lock/CLI 缓存、隔离 VM 可用性、候选 app identity、测试文件清单。GAP-07 若变化需重新核对只读 discovery/拒绝矩阵，不绕过。

### D6-B 隔离实验室准备（待授权／工具与 VM）

1. 建立新的可回滚 Windows x64 VM 与无真实数据的本机隔离测试账户，校验 app identifier/data root/WebView2 实际根均只属候选。准备快照 R0 无 WebView2/HealthDesk，R1 WebView2 已装，R2 v1+合成账户。
2. 仅 VM 中作测试材料：生成 **不同于任何日用、参考库或其他产品** 的 Tauri 专用测试 key pair，私钥安全保管、不入 Git/历史/日志。另建仅测试 VM 信任的 HTTPS TLS 证书，按 hostname 校验，绝不关闭证书校验，禁止主机信任库变化。真实密钥路径/密码不得写出。
3. 在测试 VM 同源 HTTPS 直接提供 latest.json 和两个不可变版本安装器。使用专用 DNS 风格的测试 hostname（可在来宾中解析到回环地址，但端点不能写 localhost/IP），证书必须匹配最终请求主机，服务绑定仅隔离网段；不给内外网第三方连通。文件先上架并验证，才原子切换清单；不原地替换同版本。
4. 依 docs/14 使用 CLI 2.12.0 和测试公钥/端点，两个全新输出目录，固定同一 overlay lock。原独立候选先作 0.1.0/0.1.1（应用版本、manifest、签名版本相同）；最终九项个人更新另需显式组合封包，不在 D6-B 擅改日用身份。测试私钥以受控安全进程输入，不记录或回显。保留两个版本、签名、端点、源码/锁/feature/EXE/DLL/NSIS/WebView2 哈希及发布顺序；安装器签名链与 Tauri 更新签名分别确认。
5. 用实际安装器和系统权限，记录已安装 identity、目录、进程、数据根、候选文件数量及运行版本。首次创建独立合成账户、成员记录、含原件且可恢复的合成备份哨兵；重启和升级前后逐一校验。真实个人数据一律不参与。

### D6-C 真实候选测试矩阵（当前均未执行，不将静态证据冒作实机）

| ID | 条件／操作 | 判据与取证 |
|---|---|---|
| C01 | R0 无 WebView2，断外网首装 v1 | 安装成功并真实启动，应用目录含6件资源，OCR/PDF可用；VM 安装日志、签名/哈希、AppData独立。 |
| C02 | R2 同版本、清单 HTTP 204、服务不可达 | 无更新/明确网络错误；不能启动安装，合成数据及当前版本不变。分别记录状态码、UI错误码、server request log。 |
| C03 | 成功清单及正确 v2 包，分离检查/下载/安装 | 检查不下载；下载明确同意、有进度、Tauri验签成功才显示可安装；实际安装需再确认并再查清单，旧进程退出，重启真版本 v2，receipt applied=true；同一候选目录与合成档案保留。 |
| C04 | 模拟包内容截断、长度异常、损坏、错误签名、另一测试key和伪造版本 | 不能发布可安装字节、不能启动；旧版保留，日志标明 package/error，不记录秘密。 |
| C05 | 更低/相同版本、用 v1 签名标高版本、安装器版本与 manifest 不符 | requireSignedVersion+Tauri/NSIS 拒绝，不能降级覆盖；实际包和签名绑定证据，而不是人为改版本字符串。 |
| C06 | 清单或包302/307/308、跨源、HTTP、错误主机、错误证书、带 query/凭据 | 不跟随、不请求目标、不关闭 TLS 校验；独立服务日志证明0次越界，旧版保留。 |
| C07 | 清单超时/下载中断（分别20、300秒上限），主动取消以及旧 transferId 取消新任务 | 正确错误/取消，过期任务不得 publish；进度、native完成、实际网络日志和状态校验。 |
| C08 | 临时中断清单（网络失败），已验包保留；后来可用清单恢复 | 失败不启动安装；恢复后仍须新清单 exact tuple；不能因本地已有 bytes 跳过。 |
| C09 | 下载后撤回204，或变更版本/URL/signature（三组），再点安装 | 二次清单检查拒绝、清空已验包；服务日志证明不重新下载/不启动安装。必须重新明确授权、下载并核验。 |
| C10 | 正在登录或锁定、OS suspend/lock、异步切换、并发请求 | 已登录/OS不可用禁止网络或安装，旧 session stamp失效；确认之后 OS barrier变化拒绝，忙锁互斥不松动；实机 OS 状态与调用证据。 |
| C11 | 用户在 installer 中取消／安装失败，重启旧版 | 实际仍在 v1，receipt applied=false；无将退出码假称成功，旧档案可读。异常其他版本是 unknown，不伪报成功。 |
| C12 | 正常成功后锁定/重启、合成多成员、备份恢复、旧档案 schema兼容 | v2 真实启动版本及程序文件不混用，SQLCipher/外键/原件/历史与独立授权正确，旧备份来源和恢复资格明确。 |
| C13 | 拔网发生在切换前/后、模拟崩溃、旧程序回退 | VM checkpoint 或经批准的同源正确签名更高版本修复；不强制下降版本，不关闭降级保护。验证旧/新数据状态、程序回退与档案恢复分开。不能因候选 UI 有回执就声明自动回滚。 |
| C14 | 最终 personal-full + app-updater 的真实 release-only 构建及干净/基础旧版→新版 | 独立 packaging owner 收据、九项选定闭包且 W12/旧定位/legacy weather 等不入包，默认关闭保持，M3 与正式定位合成回归及物理权限待验，实际日用 ID 升级只能在授权、隔离验证后。 |

## 5. 收尾门槛与下一步

- **现在完成**：本机代码门禁审查、工具/缓存前置、独立静态与 fixture 合同（69/69+AST）、私有/公开发布选项及 D6 矩阵；未改变产品/Cargo/任何权限。
- **下一阶段**：先给隔离 VM、准备 CLI/overlay/bundler 缓存、测试TLS和Tauri专用key两条链的批准；在 VM 执行 D6-B/C（冻结同一源码及产物证据）。不必公开仓库就能先做全部本地隔离候选签名/更新流程。
- **不能现在跳过**：真实 VM 与证书、候选双版本签名包、真实 HTTPS/安装/断网/回退、GAP-01 后续封包 owner、GAP-07 release runtime 门禁、最终主线个人功能闭包适配与用户真实安装批准。其中任何失败，停止实际上线，不改成 HTTP、跟随跳转、关闭验证或复用其他产品的密钥。

本专项未做真实签名、网络、安装、覆盖、发布或主线变更。测试结果只限精确源码及列明的实际验证。

来宾已开机时，按[一次性隔离确认与两种机器的分工](d6-windows-guest-preflight-20261227.md)继续。
