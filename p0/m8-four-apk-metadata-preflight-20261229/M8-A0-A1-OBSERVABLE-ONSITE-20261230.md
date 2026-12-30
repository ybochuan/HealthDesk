# M8 A0/A1 可见普通档案原位升级 · Windows 实测（2026-12-30 21:37 CST）

状态：A0 四件构建及同签名实物核验通过；A1 4KB 原位更新后正常界面合成普通记录保全通过，16KB 待执行。**不代表完整 M8 正向保全、T08-A 全部门、非空可携归档恢复或正式发行通过。** 用户 21:17 明确选择先隔离原位升级，范围只限正常 UI 与合成数据。正式 main 82bbc8e 不变；未经批准的 raw witness/原始数据审计 overlay 无，原空档拒绝门禁不变。

## A0 冻结及实物
- 新建独立 LF worktree，old 2d732ca3e932f6676a501e0c8a59658ba9d59e62 tree ba833a7e83c54c6ae97d4e67e1c2fed62735c12b；new cae76e58754a0efd96514ecf2ce5a293b0126c17 tree dc84803c742e7cc7e3190a4a9eeb5de410a1087a。旧检出干净，新仅在独立 Debug 检出改 app/build.gradle 的 versionCode 3→4、versionName 0.3-m2→0.4-m8-synthetic（原 blob e1d2fd5cf794fdad53813adb948369a6dc84e172）。没有生产源码或权限变更，没有 raw 见证补丁，无正式版本改动。
- 本机 JDK17.0.21.1、Gradle8.11.1、SDK36 rev2/BuildTools36.0.0，独立新 Android 用户/新签名目录，独立复制旧离线 modules 缓存。两轨严格 offline / dependency-verification=strict，禁止 SDK/JDK 下载；各 `:app:assembleDebug :app:assembleDebugAndroidTest` 真正执行65 tasks，old 1m56s/new 2m04s，exit0。SDK XML/Compose graph 警告保留。仅 Debug 合成构件；不构建日用。
- 四角色唯一，同一 signer SHA256 831183b53ee948f69b573e6325ebd74342875e2ed7e9662849487d52bae8651c；apksigner v2 verifies, zipalign -c -P16 -v4 4/4；两 app 各6 ELF load alignment≥16KiB；app ID org.healthdesk.preview, min/target API36, arm64/x86_64；测试 org.healthdesk.preview.test，target org.healthdesk.preview，runner AndroidJUnitRunner。构件从本机实际读取，不把历史 APK 当本轮：
| 角色 | 大小 bytes | SHA256 |
|---|---:|---|
| old app v3 | 34404897 | 0e1478ed41ccdb5eefda8921cdbdf3564d2a1e3ab5fe69eada9920e803e6c7f8 |
| old test | 2523075 | 1daef7036f294c5dbf3782b2e2a3dd58f7422e6b63ce25daff59c3051b666e37 |
| new app v4 | 34471137 | b95e3d3b236c06d869f91599135d3776aaabda5800b6619b2f5a948bafbc59d4 |
| new test | 2525027 | 67a0982d601564f54e5283961675eff0b0960138f8eed2f04a85923849ce9eff |
- 原始日志 old-assemble.log 648ecb0eb17ba8606889b9bab480f8ab6b8fa135784d416db2a4a931c1e96aea，new-assemble.log 6fe33463d31ef7ba2c9b7e23a296a28460ddfc0f2b4008c0c98f8c8723d65318；A0 实物校验摘要 a0-approved.json a7d6b2f881a2097c184a9641819b4b47f7763744a3a6d0e6e214c7837c3baa0c。只有标准测试签名，不上传密钥或构件。

## A1 4KB 正常 UI 合成保全
新建专用 Android16 r07 Google APIs x86_64 Pixel7 AVD HDM8A0A1_4K_20261230，User0，PAGE_SIZE4096，1080×2400/420dpi；飞行模式、Wi-Fi关闭，独立 boot 89e0ddbe-af78-4499-9de0-71aa18d2e8e1。仅安装旧 app，再原位正常更新 new app；两份 test APK 已构建/核签但**不安装、不运行原生夹具**，避免将原始读取当正常 UI 保全。不是实际用户手机。旧包安装后初始脚本读取 Android36 dumpsys 的 userId 字段失败，实际 pm appId+UID 双核；从设备只读已安装 APK bytes SHA 证明是同一旧 app，未重装、清库或改门槛。独立辅助脚本只作正常 UI，使用本项目既有正常系统凭据交互流程，合成临时凭据不出日志、不触及真实凭据或原始数据库。
- 旧 v3 firstInstallTime 2026-12-30 21:26:04, appId/UID 10216；正常界面显示创建两个独立成员，设置新合成设备屏幕锁并正常认证。A 输入 71.23 kg、保存、正常 UI 修订为 71.24 kg，理由 M8syntheticCorrection；B 独立初始无读数，登录后录入 82.34 kg。A/B 均正常锁定切换，非空；A 历史上下滚动分别采两页，B 历史采一页。
- 锁定应用后一次 install update，v4 0.4-m8-synthetic，lastUpdateTime 21:34:57，firstInstallTime **不变**、appId/UID **10216 不变**、同一 boot；不卸载或清除数据。随后 A 与 B 重新正常认证并通过普通界面选择各自记录，逐项核对显示值、修订原因、动作、来源、填写/保存时间及时区、记录精度。独立顺序复核 A-history 9项、A-history2 13项、B-history 7项逐项及顺序相同，A 只含两版71.23/71.24 kg，B 仅82.34 kg。最后正常锁定、合成 UI 结果 PASS，关闭本轮 AVD 保留日志。
- A1-4k-observable.jsonl 14条，SHA256 12d7d890271322d791cbccaf8f9adfdf3316900487e2976e7645c10cd3aa8695；本机实验目录 D:/HD-M8-A0A1-20261230；上述仅虚构记录。身份与可见数据对账不是对全部原始业务表、未知字段、离线待发送内容/原始回执、真实归档恢复的证据。

## 尚未结项
16KB 待以独立 fresh guest 同两件 app 实跑相同 UI 场景。仅在所述合成范围可将 A0、4K的A1观察子门标已通过；R3 完整非空原始保全、独立恢复中断/未完成状态、便携非空HDMB格式、真实跨端同步、发行、正式 CI 仍为待验/未实现，不修改任何认证/旧档拒绝门禁。本轮无 Codex、无 CI、无主线/日用操作。


## 2026-12-30 21:43 CST · 第二轮 16KB 非兼容正向 UI 子门通过（追加）

此前 4KB 真实用户可见子门证据不变。新 AVD HDM8A0A1_16K_20261230，Android16 API36 r07 x86_64 PAGE_SIZE=16384, 1080x2400/420dpi；新 boot identity 6fabec26-4566-4d9b-9c53-c931470e9c0b，不同于 4K 89e0dd...；User0、飞行模式1/Wi-Fi0，Android 官方页大小后向兼容关闭，before/after linker_compat=false pm_compat_disabled=true。使用与4K**完全相同**的 old/new app APK；test APK 仍不安装/不运行。初始16K old v3安装实物成功但命令输入流 EOF，原证据只1条 old-install、SHA256 669d05a4803548350fbb09c0413dffb7c2d12e1104d078b2589aa9287ba29257；未进行屏锁设置或录入。独立修订仅命令文件读取及严格续跑身份，原证明、同一 boot/UID/firstInstallTime/已装旧 APK SHA均保持；不重装/清库/放宽认证。正常 UI 同一序列执行，实际每个成员重新系统凭据授权（一次提交无自动重试）；B创建时0读数/无A记录，B录 82.34，A 71.23→71.24及修订理由，锁定后正常原位覆盖。v3首次安装 21:40:10，v4最后更新 21:42:30，UID/appId 10213 和 firstInstallTime 不变。升级后 A、B home 均1读数、各自数值且未出现另一个成员数值。独立 Python 复算两页各 A-history 9、A-history2 13、B-history 7 项逐项顺序完全相同（每页29个**可见观察**，有交叠区块，不声称29个独立字段）；A完整含原值71.23/修订71.24/理由及两保存时间，B 82.34 来源明确。16K r2 UI 18条证据 SHA256 1482e837aa7eb8677cfc9026c53b2e5410a57d747ccb58d4503235ca9cf9214b；批量脚本正常 exit0，不把原输入流失败计入通过。关闭前独立只读已装 new app 文件 SHA256 b95e3d3b236c06d869f91599135d3776aaabda5800b6619b2f5a948bafbc59d4，兼容及离线状态保持；两专用 AVD 关闭、未清理，实物及日志留在本机 D:/HD-M8-A0A1-20261230。

**更新结论：A0 四构件和 A1 两独立页正常可见普通档案原位升级均已证实。** A1仅两成员体重/修订的可见字段与安装身份；未观察完整原始存储、待处理/恢复全部不可变字段、真实回执、其他业务、家用真实数据。完整 T08-A 的 A2/A3、B/C 非空可携档案/跨端合同/恢复、发行验收仍未通过。新功能不能从 A1 推断。无 raw witness、正式版本、权限、main、日用、Codex或远端CI 变更。
