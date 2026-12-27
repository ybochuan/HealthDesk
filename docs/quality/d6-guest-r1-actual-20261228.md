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