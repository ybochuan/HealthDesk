# D6：已运行的 Windows 虚拟机如何接收双版本验收

适用：只验证 Windows 程序更新候选，非 Android/P5。虚拟机已开机只表示可以开始环境核对。除非证据来自来宾中的候选安装器和实际重启，不能把 C01–C14 标成通过。以下步骤不是对宿主日用安装或联网发布的授权。

## 现在只需要一次确认

1. 管理器中只选这台测试虚拟机，确认可以回滚；用管理器查看或建立当前初始检查点，并确认网络是隔离的（最简单是断开外部网卡，全链在来宾内完成）。不共享宿主个人文件夹、盘符或健康档案。不要为这个操作赋予长期宿主管理员权限。
2. 进入来宾，用**只做测试的本地用户**登录，确认是 Windows x64。可在来宾的普通 PowerShell 运行下列两行；不含个人用户名、IP、主机名或文件内容。无需打开调试服务、远程桌面或共享管理员口令。

    [Environment]::Is64BitOperatingSystem
    Get-CimInstance Win32_OperatingSystem | Select-Object Caption,BuildNumber,OSArchitecture

3. 回报这三项即可：**来宾版本/架构、初始快照已建与否、是否为无外网且无个人数据的隔离账户**。后续若需传包，使用只含测试包、哈希清单与测试证书公钥的只读介质；不要共享整个宿主磁盘或任何签名私钥。

## 两类机器，不要在纯净来宾装开发套件

- **验收机**只跑成品：不需要 Android Studio、Rust、Node、VS、Tauri CLI 或 Windows SDK。WebView2 是被验证的运行依赖，不能为了凑结果手动移除系统组件。初始干净且无 WebView2/HealthDesk 才标 R0；若已有 WebView2，只能作为 R1 覆盖已有运行时路径，C01 待另一干净镜像。R2 为使用 0.1.0 创建合成账户及样本后的快照。在每条破坏性路径前先确认对应快照；不要回滚别人的 VM 或真实数据。
- **打包机/独立构建快照**才需要 Windows x64、VS x64 Developer PowerShell 7.2+、Rust/Cargo、Tauri CLI 精确 2.12.0、候选 overlay 的锁/缓存，以及既定 NSIS、MSVC DLL、离线 WebView2、应用资源。不得将编译工具或私钥引入 R0/R1/R2。CLI 缺失、离线依赖不完整或未准备测试签名材料时，不把普通安装包当候选。
- 既有程序打包入口为 `p1/package-updater-candidate.ps1`，只在独立构建环境运行。两个不存在的输出目录分别装 `0.1.0` 和 `0.1.1`。两次基于同源 SHA、相同 profile/feature/端点/测试公钥，第二次通过 `-CandidateLock` 锁定第一份真实输出 `Cargo.updater-candidate.lock`；保留并比较 lock 哈希。独立 config 的 app ID 为 `dev.healthdesk.updatercandidate`；不使用会禁用 updater 的 Release smoke `isolated_root`。本阶段不生成发布/生产密钥。
- 运行时更新文件、清单和目标包须同源、固定 HTTPS、非跳转，使用实验专用 DNS 风格 hostname 如 `updates.d6.test`。可在来宾内私下解析到回环地址、服务只绑定来宾回环，或用隔离虚拟交换机；**端点本身不能写 localhost 或 IP 字面量**。TLS 证书 SAN 匹配测试名称，在来宾隔离信任域正确设置信任。Tauri 更新签名与 TLS、Authenticode 是三件事。不开公网，不关闭证书校验；此处不是对实际连通/TLS/签名的证明。
- 到包后在来宾比对两个安装器及清单的 SHA-256 与独立清单，再跑“R0/R1 首装 → R2 合成记录 → 取消/无更新 → 真正更新 → 重启重开验版本、回执和记录”。签名不符、越源、回滚等按[完整 C01–C14 矩阵](d6-updater-preflight-20261227.md)逐一记录，保存合成证据。安装目标或数据根不是来宾内的专用候选、复用真实凭据或缺回滚条件，停止，不在宿主补跑。

## 2026-12-27 本轮证据

- 本地仓库代码基线 `8c1a23f`，实际复跑合同与合成门禁 63/63 + 6/6，打包 PowerShell AST 零错误。63 项中临时目录联接在受限沙箱首次报 EPERM，同一测试在允许建立临时联接的环境重跑 63 项全部通过。
- 真实打包入口做两个无密钥的负向预检：`https://localhost/latest.json` 在端点校验拒绝；`https://updates.d6.test/latest.json` 通过端点语法校验后被缺少测试公钥拒绝，均退出 1、没有创建打包输出。没有访问网络或使用任何签名密钥。
- C01–C14 均未在来宾执行；不把宿主进程、预检或模拟当作来宾实机通过。另跟踪干净 WebView2 首装是否可做、候选成对安装器、隔离服务和签名材料。未修改产品、磁盘权限、日用版或真实库。
