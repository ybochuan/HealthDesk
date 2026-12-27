# D6：双版本签名测试包交接（仅 Windows 隔离 VM）

已完成的两个封包都是独立内测候选，app ID 为 dev.healthdesk.updatercandidate。它们不是日用版升级包。构建机及来宾需隔离；未批准对外分发。

## 取包与核验

从当前 D6 独立工作区已产生的 `.p0/d6-tooling/candidates/0.1.0` 和 `0.1.1` 目录取包（两份安装器、签名、各自 latest.json、锁与 media evidence）。交接时用仅包含该测试材料的只读介质，不共享宿主或真实健康资料。签名私钥及其密码绝不进入验收 VM。

| 文件 | 0.1.0 SHA-256 | 0.1.1 SHA-256 |
| --- | --- | --- |
| Windows x64 NSIS setup | 374395cbcff3c8577d2fb858d49f2a461819985a4fa39b2c2e9ae2dfc26d2a47 | 039a6060349a2ac30b7ae8616dd0f41d66055700762d18567f2b16d2073d2485 |
| .sig | e72aaee4711815f1c6d6e6bf4aed45102eb8c4ca37e160ffcb2085a6dd068a3b | 046098ae3fd2774115cf5b48482af38731c3af7c381a81c3f9e7573e8b8080a0 |
| latest.json | 1ca1863dd0f95ce1c94fe1220c0122332b35a6cf7104f9a920eb0c1e0c8acabd | 1ab8fb6944a3a4d5f58edda48bca12949b0d85f1578df4289c938a13ac416c0a |
| Cargo.updater-candidate.lock（同锁） | 94e90c347168b3ad0593e8de4ef8ecb7b8fba86b4303ab484370fac01855a96b | 同左 |

两个 Tauri 签名均已通过独立公钥验证、signed version与清单准确匹配。原生构建、实际 NSIS、微软媒体前后核验见[证据](d6-updater-tooling-evidence-20261227.md)。

## 来宾需要的最低条件

用户已确认测试 VM Windows x64、初始检查点、无真实数据且不共享宿主盘。尚需实际确认网络隔离和纯净来宾 WebView2 状态；来宾不需要 Rust、Node、Tauri 或 SDK。仅使用测试账号、合成档案。未得到管理器/来宾操作权限时，请用户在指定 VM 内执行或另行批准可见协作，不能绕过宿主 Hyper-V 权限。

## 验收次序

1. 回到已确认的检查点、断开外网，核对包 SHA，安全首装旧候选。已有 WebView2 的只能记录 R1；干净无 WebView2 的 R0 单独验证真正断网首装。观察候选安装身份、AppData、UI、OCR/PDF。
2. 旧版真实启动后创建合成账号、档案、记录，留 R2 检查点和导出证据。不要用现有日用数据。
3. 固定测试端点已经编进两版本：`https://updates.d6.test/latest.json`。只在已隔离的来宾设置 DNS 风格测试名解析到来宾本地/隔离网段，建立专用途径和可信 HTTPS（证书 SAN 必须和测试名称匹配，仅来宾新测试信任域；HTTPS TLS 私钥与 Tauri 签名身份完全独立）。先验证 HTTP/TLS 与最终文件哈希，不打开宿主信任库，不放宽证书验证。使用不可变安装器文件名、同源配套签名。
4. 先提供旧0.1.0的 latest 验证无更新，再将经过验证的新0.1.1的清单原子切换为 latest.json；旧/新安装器仍各以自己的不可变名称保留。真正测试发现更新、取消、安装、自动重启后版本及合成档案完整；只把实际结果记为通过。
5. 按[完整 C01–C14](d6-updater-preflight-20261227.md)执行负向TLS/签名/版本/断网/回退及恢复，不将模拟、签名门禁或日志代替来宾实测。失败优先回到明确检查点，不能直接宿主安装或绕过签名/降级保护。

截止本文件：两个包实际封包和独立签名通过，**C01–C14 来宾实测尚未开始**。

## 已生成仅白名单文件的只读测试光盘

- 本机实际 Hyper-V inventory 读取仍被 VirtualizationException 权限拒绝。不能声称虚拟交换机、检查点、共享或可挂载性已独立核实。未改变 Hyper-V 权限、路由、信任库、共享、快照，未接入任何真实 guest。
- 已用 Windows 内置 IMAPI2 生成实际 ISO，位置：`D:\HealthDesk-worktrees\d6-updater-preflight-20261227\.p0\d6-tooling\HealthDesk-D6-private-candidate-pair.iso`。只读属性 True；687,572,992 bytes；SHA-256 `97fa1cd94beebdec07adcc51008545dddb7ca38823891da3c2c6c45603b57186`。
- 白名单仅13文件与两个版本目录：两版本各五件、Tauri测试公钥（摘要已核验）、README和SHA256SUMS。实际使用系统 bsdtar 静态列举与 Python 流式读取 ISO 内部文件，13/13与核验后暂存内容的完整 SHA 一致，无未知条目。不挂载、不启动、不含任何私钥、密码、TLS私钥、健康档案、宿主共享。
- 最小用户动作：选择已确认的专用测试VM，虚拟机设置里核对所有网络适配器为未连接（后续 HTTPS 只用该来宾回环），标准 VMConnect 会话且不要启用增强会话下的宿主磁盘共享；确认已有初始检查点。在该VM的 DVD Drive 选择上述 ISO 文件并挂入，只使用来宾专用测试用户。不要将任何宿主目录作为共享盘。完成后仅反馈“网络隔离、测试 ISO 已在来宾可见”。如果权限不足，停止等待，不临时放宽主机权限或转用日用本机。
- 来宾可从虚拟DVD读取清单并核验 SHA；实际首装/升级仍需独立验收。ISO只作为私有内部测试传输介质，不是发布包。
