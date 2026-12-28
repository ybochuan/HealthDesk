# P5 M5-05b：Android 16 真实分屏重新认证专项

- 原 05b 文档冻结：`d6797849ab24d5732496a0bbda0e3a4d1e134fbc`；本地独立分支 `fix/p5-split-auth-20261227`。
- 修复产品与可复现测试源码提交：`9263c45cbd4cd21d59ff7c9b4f972b366c5fffea`。
- 专用合成 API 36 x86_64 4KB AVD `HealthDesk_API36_M4`，1080×2400 / 420dpi；只安装匹配既有测试签名的 `.m5` debug APK。未安装普通或 M4 APK，不读取真实 HC、网络/上传/后台、真实成员、真机凭据，不修改 main、M4 冻结、原 M5 工作树或日用安装。

## 复现与原因

原 05b 的两次报告均在活跃 M5 界面进入实际分屏后锁定，但点选 A 后未观察到有焦点的系统凭据输入控件，未提交 PIN。原 APK 下方窗从已锁状态进入分屏，稳定聚焦之后可正常弹出真正 SystemUI 的 `lockPassword`；活跃页进入分屏则复现过启用按钮点击无凭据。

临时仅合成诊断记录显示分屏触发 Activity 重建，原 gate 正常撤销旧租约。新 Activity 的 `onPostResume` 先于 AndroidX Lifecycle 的 `RESUMED`；原 UI 的按钮只查看 inventory/权限事实未反映前台缓存。分屏焦点变化期间可能出现回调未齐及缓存持续关闭。不能通过可见任务/窗口焦点直接推断系统 top-resumed 授权。在实际两个任务中，各自都可能显示自己的 `topResumedActivity`；脚本须结合 focused app、window 和该任务 resumed，产品继续使用系统回调。

最终修复 APK 上下窗均观察到 Activity 重建后初始 UI 安全禁用并提示（即使系统当前焦点属于本窗）；实际切换到另一分屏窗口后再返回，原生信号补齐，可使用真正系统凭据。**不是绕过前台授权，也不声称 Android 平台回调缺省已消失。** 未能取得可信信号时退出分屏重试是保守路径。临时日志插桩未进入产品提交。

## 修复边界

1. `CredentialWindow` 四信号须同时成立：Android 原生焦点回调、当前实际窗口焦点、Android 原生 top-resumed 回调、真正 Lifecycle RESUMED；从真实 ON_RESUME 再评估，而非提前的 onPostResume。
2. 解锁/创建按钮仅在可用的前台授权状态、库存就绪、设备已有凭据且无其他请求时启用。未就绪时双语提示用户聚焦本窗，仍不能解锁则切邻窗后返回或退出分屏。
3. 触摸仅在未持有 ticket 时复核真实前台、刷新库存，不自动启动认证；旧缓存关闭时显式操作只刷新，不重放输入。系统实际凭据认证、ticket/owner/signal、Keystore 30s、凭据请求90s、批准返回1.5s、成员15分钟空闲及失焦/暂停/离开立即撤权均未放宽。
4. 已确认测试驱动：新增二条前台信号单元测试；未定义新契约时真实 RED 编译失败，产品后 GREEN。验收脚本等待真实窗口 bounds、系统焦点和实际启用按钮，只有发现真实 SystemUI 有焦点的密码控件后才提交单次合成凭据；无盲目重试。异常 finally 退出分屏，停止仅 M5 合成进程，保存尺寸/密度。

## 最终证据

| 类别 | 结果 |
|---|---|
| 上/下窗 | 最终 M5 APK 两侧实际活跃05b→锁定→安全禁用→显式切邻窗再回→真实系统认证 A-B-A，6 次成功且始终 multi-window；A 回归无旧合成授权 |
| 拒绝/取消 | 上下两次真正系统凭据取消、下窗一次特意错误的专用合成凭据由 Android 明确拒绝，取消后均保持锁定 |
| 焦点/隔离 | 两侧分别实际切邻窗失焦后旧空间撤销，B 显示代录来源禁止，A 重新确认需新许可；不展现旧待核对内容 |
| AVD 还原 | 分屏退出，M5 合成进程停止，尺寸和密度原样，未请求真实 HC 或变更网络权限 |
| 真正全屏 | M1实际凭据、M2记录入口、M5-05b真实Compose三页合成来源/待核对、B代录拒绝通过 |
| Kotlin | 32/32、0 failure / error |
| Android native instrumentation | 55/55，27.404s；M1/M2 本地数据与隔离、SQLCipher、恢复、加密、设计/键盘、权威11与来源14项等 |
| 三包独立构建 | 默认、M4、M5 各自严格离线 assembleDebug、lintDebug 通过；M5 assembleDebugAndroidTest 通过；三个 lint 均 0 error / 7 warning |
| 三包 aapt / DEX | 默认与 M5 不含 INTERNET、NEARBY、BLUETOOTH 或 Health Connect 权限；M4 维持仅既有合成网络权限。三包无真实 HC SDK/权限、M4/M5 实验类互斥，普通 APK 无实验类 |
| 静态契约 | P5 50 任务，R0 10 projections/26 invalid batches/18 raw JSON+5 wire/7 sequences30 attempts，通过 |
| 静态安全复核 | 独立只读复核未发现 M1 权限或旧租约放宽；提示和原生流程符合 fail closed |

第一次全55仪器直接启动（距先前认证已过30s）出现8条受 Android Keystore 保护的 UserNotAuthenticatedException；这是真实拒绝而非代码降低门槛。根据原 `p0/verify_android_m1m2.py` 前置方式，经过真实 SystemUI 新鲜 A 认证立即运行，55/55。保留首次失败日志，不将第一次改写为通过。未改变 Keystore 认证参数。

### 实际构建 APK SHA256

- M5（双窗最终实际安装）：`9f5dc6d227bbfcaa868612a2dfc9a5af4a8e3b3013c4d5ce9386791f673c4319`
- 默认（未装）：`5e35bc7f21ae46b9f75a6b439104be21ad2126492f34644cb5ce9b7f258bdfda`
- M4（未装）：`4bc796cdce1ae192678cc68275922c1e738c07c86cd408eb29be08ab6d8d0572`

### 可复现命令

在已配置 API36 SDK、既有离线 Gradle 依赖和专用 AVD 的开发环境使用：

```text
gradle.bat -Pm5Lab=true :contract:test :app:assembleDebug :app:assembleDebugAndroidTest :app:lintDebug --offline --dependency-verification strict --max-workers=2
gradle.bat :app:assembleDebug :app:lintDebug --offline --dependency-verification strict --max-workers=1
gradle.bat -Pm4Lab=true :app:assembleDebug :app:lintDebug --offline --dependency-verification strict --max-workers=1
python -B p0/verify_m5_apks.py --aapt D:/Android/Sdk/build-tools/36.0.0/aapt.exe
python -B p0/verify_m5_split_auth.py --adb D:/Android/Sdk/platform-tools/adb.exe --serial emulator-5590
# 全 native regression 必须先通过正常应用 SystemUI 实际凭据认证（响应后立即）：
adb -s emulator-5590 shell am instrument -w org.healthdesk.preview.m5.test/androidx.test.runner.AndroidJUnitRunner
python -B p0/verify_p5_plan.py
python -B p0/verify_mobile_contract.py
```

本机 R0 Python 依赖来自先前离线的 `r0-m0-deps` 缓存，未新增联网依赖。未通过的第一次直接 instrumentation 与重验结果一并留存。

原始日志（均仅独立修复树 `.p0/`，不入版本库；不保存凭据）：

| 证据文件 | SHA256 |
|---|---|
| `split-baseline-active-bottom.log` | `dc88faf6ae330d1a2059a032eb356d077c5110d76dffc7f2cbf6f1ff8f26e0c9` |
| `split-baseline-bottom2.log` | `971f96eec062c0c70897fb8903d9e9a7d14fc72ae0d042b5cb5e9a7f37752dcf` |
| `split-instrumented-bottom3.log` | `5874788fb4e3ef579d1843fc1c200cb4d85e421e9e4a830208314400737babfc` |
| `split-gate-events3.log` | `c1a6a889152c12a8efda1a76ed1ce2214d25be8a9a70856e053dc0cc8f962535` |
| `split-auth-red.log` | `e4b03221a1e7c1f82329118f21cac9294afe623f503437407acaadb36e628bae` |
| `split-auth-fixed-top2.log` | `73dde2c400d70cbba253bea3d562117b62472d70baf113f182e27ab351cdab81` |
| `split-auth-final-build.log` | `86eb91893d8d524d62ff491f4cfccb20029f1be96c30f2a73d7a713495013383` |
| `split-auth-final-real.log` | `872518975172d9083742ff3f548f406cdef6be2ecb0dae5cba2b01ea54ebeb36` |
| `split-auth-final-instrumentation.log` | `51358e8cfab89160a2252a56c3efbb0611d4840add6b6f86bd954427adf8f738` |
| `split-auth-final-preauth-instrumentation.log` | `b0bf90a696695933c74ae01f2a02f8a5dde641c6e9f035d644d9385a482e672c` |
| `split-ordinary-build.log` | `89954d64d00da995a614d720188fbefdd256f2476a1db8c804b2817f486c2f97` |
| `split-m4-build.log` | `f76263d721b8faef028dbdd4562fab56993cac13dacbd370c4109c52792849d9` |
| `split-auth-fullscreen-smoke.log` | `b02d9b565c2802e5d8ec09f37464c2b73c25c9baf14ee22bb33f4536d0fe77e1` |

## 尚未验收/交接

真实 HC、实体折叠屏/厂商多窗行为、ARM64、16KB 当前专项实机回归、真实局域网和正式发行均是独立门禁；不能用 x86_64 合成验收宣告完成。特定 Android 活动重建后原生信号缺省仍要求用户明示切换焦点，若不可恢复需退出分屏。未启用 05c/05d、06e、M6 或后续发布，没有推送或合并主线。原 M5 及 M4 冻结提交保持不变；后续若获授权，可以将本修复分支本地快进至原 M5 分支（须先核对干净且祖先相等）。
