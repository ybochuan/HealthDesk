# P5 Android · M0/M1 首轮实施记录

2026-12-26，产品基线 013513c，依据 [v1.1 定稿](P5-Android客户端与桌面同步技术规范.md)。此轮只做离线候选，真实来源允许表为空。正式包不得使用预览包身份或测试密钥。

## v1.3 后续执行基准（2026-12-26 23:37）

用户指定只支持 Android 16 及以上。compileSdk/targetSdk/minSdk 均调整为 36；废止 16 以下开发、兼容与测试安排。下文 API 34 首轮实施、APK 与测试仍为历史原始证据，不换算成 API 36 成绩；旧镜像下载失败不再作为当前任务，不主动删除旧 SDK 或 APK。续工核实 Platform 36、完整 Google APIs x86_64 系统镜像与加速，复验二轮资源编译错误，按 API 36 重编、执行 JVM/仪器测试、APK manifest 静态验收、Keystore 与 T07 折叠屏测试。真实健康权限、网络和发布仍关闭。详见 [v1.3 规范](P5-Android客户端与桌面同步技术规范.md)。

## v1.4 接续执行（2026-12-26 23:50）

按 [主规范](P5-Android客户端与桌面同步技术规范.md)及[Android 16 原生底座深化专项](P5-Android16原生底座深化与验收.md) 从 M0 重定基线（G01），保留已有源码和首轮实际证据。通过后接续现有 M1，关闭 G02–G07；旧 API 34 不再开发/测试，SDK 三项均为 36。全部新门禁当前待验，不重写历史记录、不自动升级依赖、不扩大权限。

## v1.5 架构接续（2026-12-27）

[架构边界与契约深化](P5-Android架构边界与契约深化.md) 加入 8 项 ARCH 检查，作为原 G01–G12 的子断言。先复核实际 app/contract Groovy 工程；不把 SpaceLease/ReceiptKey fixture 当生产授权；现有 MemberDatabase 单例表待扩业务 schema，先完成原子创建和授权。M4 严格 codec 需 u32 全范围和精确代次；不改既有桌面五路协议。M0/G01 重定基线后继续 M1。不动历史首轮记录。

## M0 范围

| 任务 | 本轮依据和动作 | 未通过前的限制 |
|---|---|---|
| 00a | 沿用[映射](p5-android-map.json)及桌面 Entry 原始字段。首条传输只测试体重事实 | 不将采集回执当作桌面日常 Entry 身份 |
| 00b | [ScaleFixture](../mobile/android/contract/src/main/kotlin/org/healthdesk/contract/Weight.kt) 与 v1.1 §7.3 同一语义摘要；[HDMB/1](../p0/verify_hdmb_m0.py) 仅随机盐、两帧、合成空数据对象 | 未完成全部 Kotlin R0 反例、HDMB Android 互操作、真实业务对象清单与发布恢复 |
| 00c | [读取隔离](../mobile/android/contract/src/main/kotlin/org/healthdesk/contract/Scope.kt) 与回执状态机可独立验证 | 没有设备注册、实际读取、上传或服务端许可，桌面原生授权不可被本地匹配替代 |
| 00d | 版本目录、Gradle 锁文件、v1.1 §3.1 选型清单 | 发布前按各 ABI 和实际包复核传递依赖、许可与 SBOM |

### 首条字段字典

| 本机含义 | 合成 R0 样例 | 验证 |
|---|---|---|
| 本地空间 / 槽 / 代次 | 不入包 | 本机任务完成时与原租约逐项比较，桌面成员由原生授权确定 |
| 来源实例 / 批 / 事件 | source.instance / batch_id / identity.external_id | 各自独立，ASCII 首字符字母或数字，共 1–96 位，不接受展示名替换 |
| weight | payload.kind=weight、unit=g 或 kg、value 十进制字符串 | 保留尾零，样例 60125.00 g；本轮编码器只覆盖非空子集 |
| 时刻 | at.utc、offset_min=480、zone=Asia/Shanghai | 测试限 2026 年、毫秒精度，不能用于任意时区；生产仍需固定 2026f 规则 |
| 修订 | revision | 可靠的 1 至 9007199254740991；未知版另审，本轮不生成 |
| 来源和通道 | fixture.scale / device_bridge / test.logger | 仅 JVM 合成向量，不注册真实源，不传备注、姓名或凭据 |
| 回执 | batchId + digest + status | 当前会话及原始绑定、代次、批与规范摘要同时匹配。202 只能待核对，未知不重试 |

### 授权矩阵

| 输入环境 | 本机结果 | 桌面与网络 |
|---|---|---|
| 本人、读取系统源、当前空间与已登记 owner 一致、系统权限有效 | 仅允许通过纯逻辑检查 | 未接 HC，不产生提交 |
| 代录者明确手录、同一槽和来源 | 仅允许通过纯逻辑检查 | 未接表单，不产生提交 |
| 代录读取系统源、过期回调、切槽或身份不同 | 丢弃 | 不查其他成员 |
| 同一任务有效 200 committed/rejected | 只在测试状态机进入相应终态 | 无网络、无业务落库 |
| 未决、切代、撤销或错摘要 | 保持未知或已有终态 | 不换批、不自动重试 |
| 私密、药箱、证书、桌面普通历史 | 全关闭 | 无接口或导入路径 |

## M1 边界

- 工程位于 [mobile/android](../mobile/android/settings.gradle)。仅预览 applicationId 为 org.healthdesk.preview，预览首选本地可用的 API 34 编译和目标版本，minSdk 29。此选择不代表发布 targetSdk。Gradle 8.11.1、JDK 17、AGP 8.9.2、Kotlin 2.0.21、Build Tools 36.0.0。应用不申请健康、存储、相机或网络权限。
- 预览当前采用四入口、空状态、按日浏览与自检。未开放快捷记录和真实输入。品牌为仓库本地 SVG 路径转换的矢量资源，不包含字体文件。桌面和手机的样式独立。
- 01d 自检只使用 Android Keystore 临时专用密钥和随机字节，写入 noBackupFilesDir 后解密核对并清理。没有普通数据库或成员认证。01e 尚未接 Android 文件 IO。真实机密、健康记录、日用安装和外联均不参与。
- 复核命令：仓库根目录运行 python p0/verify_p5_plan.py、python p0/verify_mobile_contract.py、python p0/verify_hdmb_m0.py（独立测试依赖 PyNaCl 1.6.2）。进入 mobile/android 后运行 gradlew.bat :contract:test :app:assembleDebug。测试产物和本机配置不入仓。


## 2026-12-26 验证

- 首次 Gradle 构建时新增源码未进入已启动的主源集编译，测试编译报缺少 Hinge / SpaceLease 等。重新解析完整工程后构建成功。以本机已校验 Gradle 8.11.1 再运行 `gradle --offline :contract:clean :app:clean :contract:test :app:assembleDebug`，40 项全部执行通过。锁文件仅覆盖实际解析的配置。
- JUnit 7/7，WeightTest 3、ScopeTest 2、PanesTest 2。几何测试覆盖单屏、竖缝、横折与尺寸切换中暂时无效的铰链坐标。当前主界面在分隔时选择较大的一面，不声称完成双栏和半折交互。
- 本机 Python 复测 P5 50 项映射、R0（10 投影、26 反例、18 raw、5 wire、7 序列 30 次）、HDMB 合成测试 2/2，含错误口令和八种损坏。未处理真实备份。
- 在 JAVA_HOME、ANDROID_HOME 已配置的环境运行 `python p0/verify_android_preview.py`，调试签名、CRC、包身份、权限及双语键通过。APK 20830964 字节，SHA-256 `ba444cebbc73903c0ee4ea60288f640d70a10657a3ae4796afe12455a5098502`。仅有应用自身动态接收器权限。没有安装或联网。此处的离线指应用无网络权限及缓存完成后的离线重编，初次准备工具和依赖使用过网络。
- 未在模拟器或实体 Android 启动，未验证 Android Keystore 实际读回、实体折屏、TalkBack、备份发布、真实证书或传输。下一步优先补齐 Compose 状态测试、双栏及本机加密空间，继续关闭真实采集与授权。
