# D6 实际隔离来宾：R1 首装与双版本升级（2026-12-27/28）

本轮仅对用户确认的 Windows x64 Hyper-V 实验 VM 执行合成验收；不触碰宿主日用版、真实健康档案、真实账号、网络、生产签名或主线。候选来源及签名见[交接清单](d6-candidate-pair-vm-handoff.md)，真实 C01–C14 矩阵见[专项计划](d6-updater-preflight-20261227.md)。

## 1. 实际来宾隔离核对（北京时间 23:47–23:57）

- 用户确认初始检查点、无真实健康资料及宿主共享磁盘，23:43 确认挂载只读候选 ISO；23:50 明确授权仅隔离来宾设置测试域回环解析、临时专用 TLS 信任及实际合成升级，验收后移除或回滚。
- 已通过实际 VMConnect 界面查看设置：唯一网络适配器的虚拟交换机为“未连接”、来宾服务（Guest Services）未启用、增强会话未勾选；DVD 指向原来生成的 `HealthDesk-D6-private-candidate-pair.iso`；检查点设置显示虚拟机至少有一个检查点，标准检查点已启用。只读查看、取消关闭，未修改宿主设置或权限。
- 来宾资源管理器显示仅 C: 来宾磁盘 125 GB（约 107 GB 可用）与 D: CDFS `HD_D6_TEST` 655 MB（0 字节可写）；没有宿主映射盘。实际来宾 PowerShell 输出 OS architecture `64 位`、唯一网卡 `Disconnected`。宿主的 `Get-VM` 仍权限不足，未尝试提权绕过。
- 来宾通过 `Get-FileHash` 对每个 NSIS 独立核验，SHA-256 完全匹配：0.1.0 `374395cbcff3c8577d2fb858d49f2a461819985a4fa39b2c2e9ae2dfc26d2a47`；0.1.1 `039a6060349a2ac30b7ae8616dd0f41d66055700762d18567f2b16d2073d2485`。来宾实际逐项计算 SHA256SUMS 记录的全部 12 个文件，输出 `12`，无错误。
- 查看 `C:\Program Files (x86)\Microsoft\EdgeWebView\Application` 已有 WebView2 `159.0.4402.72`，所以只能覆盖 R1（已装运行时），无运行时的 C01/R0 仍**未验**。不删除 Windows 系统组件伪造 R0。
- 仅按 HealthDesk 产品名筛选来宾 HKCU/HKLM 卸载项，无匹配记录；启动候选之前 AppData 与 LocalAppData 专用 `dev.healthdesk.updatercandidate` 根的 `Test-Path` 均 `False`。

## 2. R1 独立旧版成品实际安装及启动（23:58–00:01）

- 在上述来宾 PowerShell 从只读 DVD 显式运行已验哈希的 `D:\v0.1.0\HealthDesk Updater Candidate_0.1.0_x64-setup.exe`；NSIS 的产品名为 HealthDesk Updater Candidate，目标为来宾当前本地账号的 `%LOCALAPPDATA%\HealthDesk Updater Candidate`，不是宿主日用安装目录。
- NSIS 实际显示预计 377.8 MB、可用 107.5 GB；正常完成页 `Installation Complete / Setup was completed successfully`，真实应用启动到登录画面，并显示“程序更新”入口。
- 目前只证明 **R1 已有 WebView2 的首装及登录页真实启动路径**。应用目录资源、合成账户、运行版本、PDF/OCR 和真正的 TLS updater 尚需进一步验收；不能将此等同完整 C01、C03、C12 或 C14 通过。

## 当前状态

截至 00:01，未安装 0.1.1，尚未配置 TLS 信任/hosts、未开启测试监听，C02–C14 的完整实机矩阵未验。安装器 SHA 与签名是此前独立产物核验证据，不推断实际升级成功；禁止手动安装新版冒充 updater 实测。
## 3. R2 合成数据哨兵及旧程序版本（00:04–00:08）

用户自行创建仅 VM 内的临时合成账号；没有索取、记录密码，也没有读取真实资料。工作台初始无健康记录。通过真实“快速记录”界面录入两条完全虚构数据（当天测量时区 Asia/Shanghai UTC+08:00），两次均出现“已保存”。健康记录有效列表总计可见 2 条，作废 0：

| 测量日期时间 | 类型 | 合成值 | 备注 |
|---|---|---|---|
| 2026-12-28 00:04 UTC+08 | 血压 | 117/76 mmHg | D6 SYNTHETIC ONLY |
| 2026-12-28 00:05 UTC+08 | 体重 | 63.4 kg | D6 SYNTHETIC ONLY |

设置中心“关于与诊断”显示 `HealthDesk · 0.1.0`。真实运行环境自检，数据库完整性 `passed`、原生版本 `0.1.0`、架构 `x86_64`、OCR `notLoaded`、WebView2 `159.0.4402.72`。这里 `notLoaded` 不代表 OCR 识别可用性的实测通过。实际升级后的双记录、原件、备份及其他 C12 条目仍待验证；未创建或查看任何真实健康记录。

## 4. 来宾专用 HTTPS fixture 工具和新只读介质（00:08–00:11）

由于来宾基本会话未开放任何文件共享，独立制作仅测试用 fixture；不替换原候选或改产品。源码和纯测试在 [d6-guest-fixture](d6-guest-fixture/)；测试先行（空实现实际拒绝，完成实现后 16/16 纯测试通过），使用 Windows 自带 .NET Framework x64 csc 编译，无额外安装。仅纯测试在宿主执行，fixture 未在宿主启动。它固定 D: 精确光盘标签、Hyper-V x64 且无非回环连接、原候选 12 项冻结 SHA、固定域名／回环地址和白名单文件；临时专用 TLS 叶证书不作 CA，时效 2h、当前来宾用户的唯一不可导出键；验后 quit 仅精确恢复 hosts 及删除同一信任和专用键，异常则保留证据并回到初始检查点。

- 新 ISO `HealthDesk-D6-private-guest-lab.iso`，标签 `HD_D6_LAB`，687,618,048 bytes，只读属性，SHA256 `254850fa54a1fd7a7249f09af4a55db442502b1f5b76a568016e2b39b43be25d`。用 Windows IMAPI2 生成并逐项以 tar 流式提取独立计算 SHA：18/18 个文件内容、大小均一致、没有其他文件。
- 旧只读 ISO SHA256 仍为 `97fa1cd94beebdec07adcc51008545dddb7ca38823891da3c2c6c45603b57186`。新 ISO 两版安装器、签名、清单和 Tauri 测试公钥逐字节与旧 ISO 冻结材料相同。原 `SHA256SUMS.txt` 维持 12 项；另有 4 项 `GUEST-HELPER-SHA256.txt`。
- fixture EXE SHA256 `492f51e728042250fc3638db5534d2cab9408ca47ed09803a92ef3738883e439`，不提交 EXE、私钥或生产材料。
- 明确风险待实测：包下载路径 `app_update.rs::get_package` 的 `ureq` 3.6.0 rustls 默认 `RootCerts::WebPki`，与清单配套的 reqwest/Windows CurrentUser 信任库可能不同。因此必须实际观察合法 guest TLS 握手与下载结果，不关闭 TLS／主机名校验、不改根信任来伪造成功。若包下载拒绝，仅记录真实拒绝及根策略证据，正向实装留待经审查的测试构建；手动安装 v0.1.1 不冒称 updater。

截至 00:11，尚未更换新 ISO、启动客体 fixture、配置 TLS 及 hosts 或运行真升级。仍无发布、宿主安装和主线操作。
## 5. 真实来宾回环更新实测：下载阻断（00:12–00:29）

用户实际将只读 DVD 更换为新光盘，亲自在来宾启动管理员 PowerShell并确认临时精确测试证书的安装提示；未获取任何密码。来宾实际查询：`HD_D6_LAB / CDFS / CD-ROM`、网卡 `Disconnected`、fixture SHA 与冻结证据一致；工具强制预检 `Fixture media 12/12 verified`，并实际输出 `READY: HTTPS loopback only; mode=old`。独立初始检查点存在；在本轮开始前专门 R2 检查点是否创建未取得直接证据，因此不擅自执行快照回滚。

补充升级前实际成员隔离：在来宾旧版新增完全虚构成员 B `D6 Synthetic B`，标签 `TEST ONLY`。B 初始无 A 数据，录入唯一心率 73 bpm（2026-12-28 00:21，UTC+08，备注 `D6 SYNTHETIC B ONLY`）；B 的血压/体重为空。切回 A，原血压117/76和体重63.4原样存在，A 无 B 心率，A/B/A 实际独立。已登录时设置中心“程序更新”明确提示须退出账户并且检查/下载/安装均不可操作；随后明确退出合成账户，再通过登录页原生程序更新入口运行下面测试。

| 实际操作 | 产品 UI/版本 | 独立服务/时间证据 | 判定 |
|---|---|---|---|
| 同版本清单 | `0.1.0`、当前已是最新版本，无安装动作 | 00:22:58，`FIXTURE old manifest 200` | 通过此子项 |
| 无更新 204 | `0.1.0`、当前已是最新版本，无安装动作 | 00:23:43，`NO_UPDATE 204` | 通过此子项 |
| 正确新版本清单 | `0.1.0`、可更新至0.1.1、版本说明；未主动下载、安装按钮不可用 | 00:24:39，`FIXTURE new manifest 200`；未有 package 日志 | 通过 C03 检查与下载分离子项 |
| 主动点击下载正确新包 | `无法下载更新，当前版本未变更。`；安装按钮不可用，仍0.1.0 | `FIXTURE connection ended`，并无 `package 200`；实际下载失败更早于包安装/验签 | **阻断；未完成 C03** |
| 同一 URL 的正常 Windows HTTPS HEAD（独立对照、非 updater） | 未安装或下载任何程序 | 00:26，`Invoke-WebRequest -UseBasicParsing -Method Head` 返回 HTTP `200` 和 `Content-Length 343610337`，与 0.1.1 冻结安装器字节数完全相符；fixture 此时才记录 `FIXTURE new package 200` | 同源 URL、来宾系统信任及静态包路由本身可用；仅HEAD、不等同真实应用下载或签名验证 |
| 停止测试源、移除临时信任后重新检查 | `无法检查更新，请稍后重试。`；当前0.1.0、安装仍不可用 | 00:28:37，测试服务已退出、网卡仍断开 | 通过不可达检查子项；待重新登录核对档案未变 |

真实测试未看到任何安装流程启动，不手动打开新版本安装器。控制台 `FIXTURE connection ended` 是通用处理，未记录 TLS 具体错误文本；下文 TLS 根策略差异由实际对照与精确依赖源码印证，不声称已完成修复或凭该通用日志推断所有根因。

### 精确清理证据（00:26–00:28）

输入 `quit`，仅移除此前 Windows 提示中的同一短期测试叶证书（精确 SHA1 指纹 `A5995AD5F462CFE67BEB24FE4F34E9D46F8A0224`）。实际控制台返回 `HOSTS RESTORED True`、`TEST TRUST REMAINING 0`、`TEST SERVER KEY DELETED`。随后来宾管理员 PowerShell 独立只读复查：本次精确指纹在 CurrentUser Root `False`、443监听数量 `0`、D6-GuestFixture进程数量 `0`、hosts 测试标记匹配数 `0`。原hosts逐字节恢复且未读取/导出真实数据。专用本地回滚证据按设计保留（不含私钥），后续用户可回到明确的初始隔离检查点；本轮不自动恢复检查点，以免破坏待后验的合成数据。

## 6. 下载阻断定位与修复建议（尚未修改产品）

- 产品冻结来源：`p1/core/src/app_update.rs` 中 `fetch_offer`（约 L165–177）经 `tauri-plugin-updater` 2.14.1 / `reqwest` 0.13.5 取清单，`get_package`（约 L213–227）却用 `ureq::Agent::config_builder().https_only(true).max_redirects(0)`，未明确同一根策略，任何 request error 映射 `NETWORK`，从而产品提示无法下载。`p1/core/Cargo.toml` 现仅给 ureq `rustls` feature。
- 固定官方依赖 `reqwest-0.13.5/src/async_impl/client.rs` 约 L759：默认使用 `rustls_platform_verifier::Verifier::new(provider)`；`ureq-3.6.0/src/tls/mod.rs` 约 L340/379：`RootCerts::WebPki` 是静态默认，`src/tls/rustls.rs` 约 L194 使用 `webpki_roots::TLS_SERVER_ROOTS`。官方源码同时明确 `RootCerts::PlatformVerifier`（Rustls 需打开 `platform-verifier` feature），现候选 overlay 锁已经列出 `rustls-platform-verifier` 0.7.1、`schannel`，但 ureq 不会仅因锁中存在而自动采用该策略。合理结论：清单接纳来宾系统授权信任、包下载静态WebPKI不接纳同一测试链，导致可发现但无法下载；实际 Windows HEAD 成功排除包源完全不可达。最后修复仍应有专门的握手/请求结果与负控证明。
- 建议经独立评审统一明确策略：在 Windows 私有更新候选的 `get_package` 仅此入口采用 `ureq` 官方 `platform-verifier` feature 及 `TlsConfig` 的 `RootCerts::PlatformVerifier`，与清单端现有系统信任和完整 TLS/SNI/主机校验对齐。需要确认个人私有 HTTPS 是否允许系统管理员安装的可信根；正式发布通道是否要求独立公共 WebPKI 策略须另行明确。不能用自写无验证 verifier、清除/关闭验证、连接 HTTP、预先导入供应商/生产秘密、接受跨源或手动安装 v2 来伪造通过。不要将该策略自动扩散至 `medical_reference_update.rs`（另一 ureq 入口）。现有 origin/URL约束、拒绝重定向、时间/长度/取消门禁、签名及版本、再次清单验证全部不改变。
- 先写会真实失败的复验：固定合法 guest test TLS 的 manifest 和 package HEAD/GET，在未信任根/错 SAN/过期证书时两个客户端均失败且不发布可安装包；授权的专用 guest 信任存在时两个客户端均可完成；在相同冻结签名包上逐字节完整下载、长度/绑定签名版本检查，再用 tamper/截断/错误签名负控、取消/源变化/204撤回以及无更新/网络故障。禁止将 TLS 测试风险扩大到宿主。第三方依赖保留来源和锁；不修改固定过往安装器的现有 SHA。再独立从修复冻结源和新精确 overlay 锁构建双版本测试候选，签名仍是专用非生产身份，生成全新只读介质。如需旧版试验已开始后的继续，优先从确认的试验检查点并重新建立合成档案；不覆盖现有历史证据。完成 C03 正向下载安装/重启、真实版本/receipt、A/B/A/备份复验后，才讨论正式日用闭包及 C14。

## 7. 阶段门禁汇总（截至 00:29）

- R1 有 WebView2 的实际旧版安装/真实运行、升级前双成员三个合成值、数据库自检：已取证；R0 无 WebView2、OCR/PDF实际读图/原件仍待验。
- C02：三个 UI/服务器子项均已实测（同版本 200、无更新 204、源不可达）；未自动安装，旧版0.1.0保持。失败后的档案再登录核对待进行。
- C03：正版新清单发现/主动下载分离已验证，下载实际失败，签名验证/安装/重启未执行；C04–C09、C11、C13–C14仍待验。
- C10：已登录时 UI 明确禁用更新，退出后入口可用；OS锁、休眠及并发/竞态完整矩阵未验。
- C12：升级前实际成员及记录隔离/数据完整性有证据，升级后版本/回执/数据保留、原件、备份恢复尚没有实测。
- 仍未发布、无真实健康数据、未安装宿主、未推进日用版、未改主线。隔离 guest fixture 已经停止及清理，不再依赖临时信任。