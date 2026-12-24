# Windows 程序更新候选包

此路径仅生成 Windows x64 测试包，不发布、不启动安装器、不替换日用版。2026-12-23 按用户批准，基于最新主线重新整合为默认关闭的代码候选，并以 Windows CI 通过作为合入门槛；程序更新正式启用仍必须先完成以下隔离 VM 实机验收。正常主程序没有 updater 插件，IPC 返回 disabled，只读取本机版本，前端隐藏入口。程序更新与医学参考库更新互相独立，不共用签名密钥或入口。

## 构建

在 Windows x64 的 Visual Studio Developer PowerShell 中使用 PowerShell 7.2+，按项目现有要求准备 MSVC、Windows SDK、Rust stable、Perl 和 Node.js。将 MSVC x64 Redistributable 随开发环境装齐。首次构建需要访问依赖和模型的发布源，**安装包的断网验证**不等于构建过程断网。

1. 安装 CLI：`cargo install tauri-cli --version 2.12.0 --locked`。
2. 在构建机从安全存储注入环境变量：`HEALTHDESK_APP_UPDATE_ENDPOINT` 为固定测试 HTTPS 清单地址，`HEALTHDESK_APP_UPDATE_PUBLIC_KEY` 为测试签名公钥文件的内容。另用 `TAURI_SIGNING_PRIVATE_KEY`（专用私钥文件路径或内容）及可选的 `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` 提供同一测试密钥对。不要把密钥写进代码、构建命令、日志、PowerShell 历史或安装包；禁止复用日用版、医学参考库或其他产品密钥。测试环境也不能关闭 HTTPS 证书验证。
3. 从项目根目录执行两次，目标目录均须尚未存在：

   ```powershell
   pwsh -File p1/package-updater-candidate.ps1 -Version 0.1.0 -OutputDirectory .p0/updater-01
   pwsh -File p1/package-updater-candidate.ps1 -Version 0.1.1 -OutputDirectory .p0/updater-02 -CandidateLock .p0/updater-01/Cargo.updater-candidate.lock
   ```

脚本在独立临时树构建前端和 release 程序，再调用 Tauri 2 内置 NSIS 打包并签名。候选专用 Rust 依赖在临时树加入并解析；本次实际构建按生成的锁文件执行，不改正常项目的 Cargo.toml 和 Cargo.lock。复验可通过 `-CandidateLock` 复用已核对的候选锁文件。保留新版窗体 main-chrome 最小权限配置，只启用 `app-updater` 和 Windows x64 NSIS，使用当前用户安装范围、独立显示名和 `HealthDesk-Updater-Candidate.exe`，候选应用标识为 `dev.healthdesk.updatercandidate`。Tauri 配置的版本覆盖值须与实际运行“关于”显示和清单版本一致。PP-OCRv5 模型由现有脚本校验并由 Rust 内嵌；`DirectML.dll` 与四个 MSVC x64 DLL 作为资源映射到安装目录中，与主程序相邻。WebView2 模式为 `offlineInstaller`，由 Tauri 打包器下载并嵌入独立运行时，不复用现有手写安装器的检测规则；是否能在缺少 WebView2 的断网 VM 首装，仍需实测。原 `p1/package.ps1` 与 `p1/offline.nsi` 不变。

交付目录包含候选 `*-setup.exe`、配套 `*-setup.exe.sig` 、可直接使用的 `latest.json` 和用于复验的 `Cargo.updater-candidate.lock`；锁文件不用上测试服务器。命令另输出 SHA-256 供记录，SHA-256 不代替更新签名验收；Tauri 签名绑定程序版本，客户端必须校验清单版本与签名版本一致；更新签名不代替 Windows Authenticode。未配置生产代码签名证书，不据此承诺 SmartScreen 行为。

## 测试服务器（仅经另行授权的隔离环境）

测试清单与安装包必须由**同一 HTTPS 源**直接返回，不通过重定向、预签名外链或第三方跳转。用测试机信任的证书。两个版本使用同一测试 HTTPS 端点与公钥。脚本生成的 `latest.json` 将带版本号的安装器放在清单地址同级，签名字段已经填入对应 `.sig` 的内容。先将 v2 安装器放到清单给出的地址（保持生成的文件名，不能原地更换同版本内容），确认可取后，再让预设测试清单地址返回 v2 的 `latest.json`。无需手动填写。格式如下：

```json
{
  "version": "0.1.1",
  "notes": "Windows updater candidate only",
  "platforms": {
    "windows-x86_64": {
      "url": "https://staging.example.test/HealthDesk%20Updater%20Candidate_0.1.1_x64-setup.exe",
      "signature": "REPLACE_WITH_V2_SIG_CONTENT"
    }
  }
}
```

## 下载保留、撤回与安装结果

- 已校验的下载仅保留在本次运行的内存中。重新检查失败不清空；同版本、同下载地址且签名完全相同的清单继续复用。无更新、更新被替换或撤回则不再提供该下载，不会自动下载新版。
- 点“安装并重启”才再次访问同源清单；确认同一个包仍被提供后，才交给 Tauri 原生验签和安装。不重新下载程序。发布端撤回可在原地址返回 HTTP 204；请对清单设置不缓存或必重验，并验收响应确实抵达 VM。离线或无法确认时不安装，已下载包可等网络恢复再试。
- 交接前在候选 AppData 原子保存当前/目标程序版本，不保存用户身份、健康信息、下载或凭据。新进程只按实际运行版本显示“已启动新版本”或“仍运行旧版”；后者不猜测用户取消、安装器错误或系统中断。打开结果界面不联网。原生安装器是否交接及新进程启动仍以 Windows 实测为准。

## S3c 设置中心传输反馈（2026-12-24）

- 下载改为固定 64 KiB 读取、总包上限 512 MiB，单次 32 位十六进制传输 ID 绑定版本。原生读取真实已接收字节；仅在原生响应提供有效总长度时显示百分比，否则保持不定进度。接收结束另显示签名校验，只有原生验证和发布成功返回 true 才进入已验证可安装状态。
- 取消使用明确的本次 ID，旧 ID 不能取消新下载；取消与最终内存发布在同一锁串行。原生阻塞读取或验签期间取消仅显示已请求，等待当前 I/O/校验结束；返回 false 才确认取消，无未校验文件或可执行包落盘。关闭更新对话框不会取消，重新打开可继续查看；活动传输/查更期间登录提交禁用，系统锁定与原生授权失效优先。
- 设置只读取本机当前版本、渠道、上次尝试及本次运行最近检查结果；未读取不等于未启用。不自动联网、不开放已登录时的操作。完全退出后手动检查、下载、安装二次明确确认相互独立。尝试回执用实际运行版本区分已更新、仍旧版、其他版本导致结果无法确认；不推断安装器执行结果。候选依赖和签名 VM 验收仍为 D6 单独门槛。

## 候选包运行库布局（2026-12-24）

打包分两步：先从 release 输出和 x64 CRT 目录，把 `DirectML.dll`、`msvcp140.dll`、`msvcp140_1.dll`、`vcruntime140.dll`、`vcruntime140_1.dll` 复制到临时候选工程的 `core/bundle-runtime/`；再向 Tauri 传入相对资源键 `bundle-runtime/<文件名>`，目标只写文件名。[固定版本的 NSIS 模板](https://github.com/tauri-apps/tauri/blob/tauri-cli-v2.12.0/crates/tauri-bundler/src/bundle/windows/nsis/installer.nsi#L639-L657) 将裸名写到 `$INSTDIR`，即主程序旁，不是安装目录中的 `bundle-runtime/`。这不改变默认关闭、窗口 capabilities 或签名要求。

隔离云端复验：打包契约新增用例在旧脚本失败，修复后 7/7 通过。PowerShell 7.4.13 解析脚本，并执行其暂存与配置生成片段：五个不同内容的合成 DLL 在含空格、方括号的路径下逐件复制，核对五个相对键、裸名目标及实际字节。未调用签名器或生成安装包；这一项不是 Windows 安装或升级证据。双版本签名测试包、解包/安装后五件核验以及旧版到新版的虚拟机验收仍待独立进行。

## Windows VM 验收（待执行）

- 在可回滚的 Windows x64 VM 用全新测试账户；先冻结未安装快照。在原日用版路径放一个合成哨兵，更新前后对比；不得打开、复制或迁移真实健康库。使用默认候选安装目录，不要手动选日用版目录。核对候选安装、快捷方式、运行进程、AppData 都与旧版分离。
- 用无 WebView2 的断网快照安装 v1。确认启动、PDF 文字层、扫描页 OCR，以及四个 MSVC DLL 与 `DirectML.dll` 在主程序同目录；用合成档案建一条记录并保留备份。
- 用服务端日志验证启动、进入设置、取消不下载；已登录、应用锁定或 OS 不可用时拒绝更新；手动检查只请求清单，手动下载才请求包；下载校验完毕后，还要再次明确确认才能启动安装器；此时只复查清单，不重复请求安装包。重启后应显示实际新版本。验证 v1 → v2 正常替换同一个候选安装（不另装平行目录）并启动 v2；日用版哨兵不变，候选合成档案与备份仍可读，版本号为 0.1.1。
- 用恢复的 v1 快照分别验证：离线/超时、较低或相同版本、旧版签名包被改标成更高版本、无效/错钥签名、包传输损坏或中断、HTTPS 重定向或跨源。均不启动安装器、不覆盖 v1、不改合成档案；修复条件后可重新手动检查。记录 UI、服务端请求日志、安装器是否启动和磁盘校验，不以提示文字单独判定。
- 下载 v2 后分别测试：网络故障时重查和安装均不启动安装器，联网后恢复，无须重新下载；清单改为 HTTP 204 或发布项更换后拒装旧下载；手动取消安装后重新打开，显示仍运行旧版。实际是否发生交接以安装器进程和重启版本证据为准。
- 测回退使用 VM 快照或单独签名的更高版本修复包，不给客户端放宽版本限制。发布和覆盖日用版不属于本次候选验收。

配置/API 参考：[Tauri updater](https://v2.tauri.app/plugin/updater/) · [Tauri Windows installer](https://v2.tauri.app/distribute/windows-installer/) · [Tauri CLI](https://v2.tauri.app/reference/cli/)。
