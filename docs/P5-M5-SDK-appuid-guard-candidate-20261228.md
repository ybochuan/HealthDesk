# M5 16KB runner 退出冲突后的无提权 guest-guard 候选

父 73f7559f20fea5a2fbc9ec20189d11f1312f6fd0。真实4KB绿与16KB严格RED、堆栈、撤权关闭等历史证据见 e899bd2b5137f04bbc6180f764d75b27036e93ff，保持原样。真实16KB两个 instrumentation 并行执行期间虽用了 FLAG_DONT_USE_ACCESSIBILITY，最终 reader 在 Instrumentation.finish / UiAutomation.disconnect 遇到系统 UiAutomationService not registered 进程崩溃；不能把 status0 或 seed成功当作严格通过。

本候选仅移除两个 synthetic SDK fixture 的 UiAutomation 获取/注册/清理链，改普通 app 进程固定 ProcessBuilder("/system/bin/getprop", "ro.boot.qemu.avd_name")；不经shell、不采用shell身份、不授权限、不使用隐藏API、没有可变命令/参数。进程合并stdout/stderr、2秒真实waitFor、exit0、最多65字节；只接受三个原精确LF结束值 (HD05eSynthetic / HD05eFinal4K / HD05eFinal16K)，不trim、不以测试参数/host声明作为替代、无fallback。缺失、不可读、错误状态、超时、额外字节、异常、错名等全部拒绝，始终保留 API36/ranchu/x86_64/package/实测页/model 组合与专用名绑定。原 test 全部业务断言、原 writer 数据/权限、生产代码及 host checksum/双页/非兼容/正常UI一轮冷验收均不改。

真实 Android36 SDK android.jar Kotlin/JDK17 Java 编译已通过；实际 Kotlin decoder/identity JVM28/28，实际 Seed Java decoder JVM14/14，host Python5/5。负控覆盖空、拒绝、旧U1/错名、前后空白、缺少LF、多行、CRLF、超出上限、非法字节、ABI/页/API/model/package 错配；不因此宣称普通Android app UID具有实际读该属性权限。

**真实设备尚待证明：** OEM/系统 SELinux 属性可读性由系统决定；该公共只读命令在目标 app UID 中可能返回空/拒绝，若如此，fixture在读取/写入合成健康数据之前安全拒绝。禁止提升权限、使用UIAutomation/pm grant/私有存储或信任host名称绕过。当前先以 API36 实码编译和纯负控固定候选；新的 Android instrumentation test 实际构建和新独立16KB合成 AVD 的真实 app UID属性验证须另安排。即使后续可读取 property，也必须继续完整 normal UI 合成授权、同boot与精确APK、一次原all严格 runner、两端撤权。原16KB RED 不撤销，M6/M7等工作不再占用设备，不调用Codex、不触真实健康数据、main、日用。
