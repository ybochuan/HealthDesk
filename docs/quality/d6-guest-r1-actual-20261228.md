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