# HealthDesk P5 v1.4 · Android 16 原生底座深化专项与验收

2026-12-26 · 适用分支 feat/p5-android-m0-m1；桌面基线 013513c。本文为[P5 主规范](P5-Android客户端与桌面同步技术规范.md)的强制执行附件。所有子门禁当前待验，不能替代 T01–T11 或宣称实机通过。

## 一、决策与接续方式

- 唯一开发基准 compileSdk/targetSdk/minSdk 均为 36，主镜像为 Android 16.0，36.1/QPR2 为同代补充环境：一般兼容验证可后置，跨平台隐私边界在真实数据前必须单独验证；不开发测试 Android 16 以下。高于 36 或渠道目标另审。不为 minor API 提高构建基准；使用 SDK_INT_FULL 和实际 SDK 扩展/功能状态判断，未编译可用的新 API 不直接调用。
- M0 从定基线开始（不是从零推倒重来）：冻结 v1.4、核对工作树、旧 APK/源码/测试记录及目前 Gradle 配置，复核 R0、HDMB/1、权限矩阵、错误码目录、SDK 依赖和许可证。已有证据记录原 API 与 SHA，纯契约测试可重新运行以取得新证据；Android 旧 APK 不再当作当前验收。未提交成果原样保留，不能 reset/clean、覆盖真实数据或擅自删旧产物。
- M1 先补底座门禁，再进入 M2 本机体重。无真实健康档案、无真实证书、无网络与权限扩张；设备上用合成独立空间。M4 之后仍按主规范分阶段独立开放。正式发布、临床判断、云、后台全量读写及诊断推荐不在本轮。
- 实际源码审查：MainActivity.kt 的手工 panes() 只有首个 separating feature，双面阈值 260dp 与主规范 280/320dp 有偏差；返回由 BackHandler 处理，无正式导航/自适应依赖；MemberGate.kt 依据 Activity RESUMED/interactive/deviceLocked 判前台，分屏可能多 Activity 同时 RESUMED；异步创建只在结果回主线程后核 epoch；MemberStore.kt 先创建 wrapping key/封装文件，再建 Room 库，可能留下不完整空间。现有 FLAG_SECURE、禁明文备份和加密原型应保留，不宣称这些风险已实际复现或者修复。

## 二、M0/M1 基础技术落地

**架构**：沿用 Kotlin/Compose/JDK17/Gradle8.11.1/AGP8.9.2 候选，API36 的最低 AGP 为8.9.1。版本目录、Wrapper 校验、依赖锁、依赖校验元数据、Room schema、native ABI、许可证和 SBOM 均需实际验证；不能因为 SDK 升级而整体重写或盲目更新依赖。现有 app 与 contract 两模块先保留，在 app 内逐步分 design、session、data、feature、transport、source；只有明确独立测试与边界需求才拆成 Gradle 模块。UI 单向事件→ViewModel/状态→用例→仓储，事务与授权原生层权威，禁止 UI 直连数据库、系统数据源或网络。时钟、授权、数据库、I/O 与系统能力 adapter 可注入假实现；合成测试不能注册生产能力。

**会话与成员**：应用级唯一活跃普通成员租约，不因新的 Activity、分屏、多实例或窗口外显产生第二份授权。普通设备凭据认证的是本机操作者，不是被管理的家庭成员；本人/代录槽及独立私密凭据仍分开。原生 BiometricPrompt（明确 DEVICE_CREDENTIAL；如拟支持 BIOMETRIC_STRONG 则另列用户选择和硬件/失效条件），现代 setUserAuthenticationParameters，密钥有效期仅用于 KeyStore 操作，不替代 15 分钟单调时钟会话/独立许可；迁移失败安全关闭、保留密文、明确恢复指引。切人、锁屏、后台、顶层失活、非系统认证受控窗口失焦立即遮罩并失效，恢复焦点不自动解锁；认证系统窗口例外仅允许本次请求、不开放旧内容，返回后重新核对 owner/slot/epoch 和真实设备状态。失焦既不续期也不后台提交。onTopResumedActivityChanged 与窗口焦点、屏幕及 lifecycle 共同判断，不能只依赖 RESUMED；同一认证过程中回调必须有唯一请求号、超期、取消和单次消费。窗口配置变化中仅保留非敏感路由/选择状态与持久化加密草稿，不把授权、姓名或健康值放 SavedState；只在合法仍有效状态恢复，否则重新解锁。

**写入线性化与创建恢复**：在原生串行授权仲裁区中为每个操作绑定 account/principal/slot/epoch、操作号、用途/期限，定义撤权与提交顺序；提交前原子校验许可并提交，提交后锁定不回滚已合法提交，但不得交付旧结果。对创建空间使用独立事务意图、临时随机 ID 和独占归属标记；新库、Keystore 封装、对象清单全部验证完成后以唯一可恢复的权威清单发布，未发布空间不可列出或解锁。重启对账能证明归属的半成品；不能证明时保留并提示，不盲目删密钥或数据库；已发布完整且一致只补记，旧空间不覆盖；失效或错误口令不自动重建。注入封装前后、Room 开库前后、清单发布前后中断，撤权前/后交叉、同一操作双击、不同槽并发、A/B/A 回调和重新开库，要求零串档/重复空间/伪成功。数据库、WAL、SHM、暂存、缓存和日志无明文哨兵；native 库独立证据。

**统一错误码**：以[桌面唯一注册表](error-codes.json)及[规范](14-错误码与错误处理方案.md)为权威。稳定字符串 code 是标识（不另造数字编号或重复目录），共享 domain/meaning/userAction/ui/retryable/messageKey；新增项只有语义不同才登记，保持既有编号、字面量迁移和 Rust/TS 生成流程。M0 先分类清点现有代码；M1 新增 Kotlin 生成目录/错误类型与中英文资源映射，校验可追溯，生成产物与源一致；移动专属域建议按注册表规则评审（例如 Keystore/Health Connect/BLE/系统权限/布局能力），本方案不预先分配已注册码。桌面通用 session.locked、storage.failed、record.revisionConflict 等按现有意义复用，不把原生异常直接回显或补造错误。R0/R3 wire 码保持既有协议和命名表，明确 wire→规范 UI 码的有限映射；未知 HTTP/协议错误填受控 fallback（如 app.unexpected）并保留“未知送达”状态，不把 HTTP 202、超时或撤权等同重试许可。错误载荷仅允许版本/固定码/随机 traceId/经审定扩展；UI 本地化、缺键 fallback、错误来源隔离。日志、诊断包采取字段白名单（构建、系统/API/ABI、模块能力、错误码、随机追踪号、粗粒度运行状态），禁止姓名、健康值、原始异常、路径、标识、密钥、批次摘要、请求/响应体、截图和真实库。用户显式预览最小诊断，无自动上传；正式导出等 M8 审核。

**权限与能力中心**：设备级“我的 → 权限与连接”显示当前实际可用、未申请、已授予、拒绝、被撤销、不支持、需要更新、暂未开放；显示来源及最后核对时间，刷新时重新读事实，不将系统状态缓存为授权。M1/M2 只读能力和说明，不声明互联网/相机/健康/蓝牙权限；按 M4/M5/M6/M7 独立用户动作才申请相应权限。权限变化立即清理旧 UI、在途结果、缓存和草稿读访问；必要时保留密文及未决账本，不删除历史。默认禁后台、云、自外部链接自动调用内部操作。

## 三、移动设计系统与 Android 16 自适应

采用 Material 3 + Material 3 Adaptive + HdTheme，实际加入稳定兼容依赖后冻结版本；不复制开源参考产品资产，不引入 WebView。可优先用 NavigationSuiteScaffold、ListDetailPaneScaffold 与窗口/折叠信息 adapter，保留经过测试的纯几何函数；确保 UI 不依赖设备型号/横竖方向或固定分辨率。先实现一个统一布局宿主，禁止不同模块各造一套页面框架。

- 品牌和配色：保留 V2 色板与本地红心/Kaushan Script（品牌字标路径，非正文）；主操作蓝、浅色白/浅灰（#FFFFFF/#F7F7F7）与深石墨（#131416/#202125），趋势语义色保持 §8.1，令牌统一管理（surface、text、border、primary、状态、图表、focus），不以红绿判定健康。可选动态颜色只作用 UI 装饰，默认关闭；品牌及语义颜色不被动态化篡改，对比度不满足回退既定主题。适配 launcher adaptive icon 前景/背景/monochrome，实测浅深色、系统主题化效果。
- 组件：HdCard、HdButton、HdInput、HdStatus、HdChart、HdEmpty、HdError、HdSheet、HdDialog、HdPermissionRow、HdSyncState 等为设计名称，复用 Material 3 原生语义和主题；组件状态含默认、悬停/焦点、按压、禁用、加载、错误、锁定、空态；图表覆盖单位、无数据、原值回查，不依色彩单独传达事实；交互最小 48dp，支持中英/200% 字号/键盘/TalkBack/高对比/减少动态；持续动画不妨碍阅读，不用持续轮询耗电。
- 响应式：单屏底栏，中等屏按内容切导航轨与单列/双卡，展开按有效宽度提供列表/详情；书本姿态分两面、上下半折上览下操作，铰链两边各12dp。收集完整 FoldingFeature（包含不遮挡姿态和多分隔候选）；按窗口坐标换算 DPI、安全区、IME 与局部 pane 宽高，不能仅选首个特征或要求全屏。没有足够有效空间就选择可用单面，异常中间 geometry 当成安全过渡状态，不跨缝/不把敏感内容画在错误一面；宽屏可同时看趋势与记录，小屏保留位置；首页已有 M2-02e 自定义卡片闭集、空列表、排序、折展保持，不增加业务范围。
- Android 16 全面屏与预测返回：统一系统栏、切口、手势安全区、三键、自由窗口标题栏与 IME，避免双重 padding；表单使用可滚动内容和 IME 处理，保存按钮始终可达。使用支持预测返回的稳定 Navigation Compose/AndroidX Activity，取消手势还原状态，完成手势才导航；根页真实退出优先执行安全锁定，不为了动画显示健康内容、不使用 opt-out。应用内导航保留与桌面相同业务语义。
- 单独模拟普通屏、书本（1:1、4:3 内屏）、上下翻折、可调整窗/平板，连续20轮含输入、锁定、切人、节点变更、软键盘、字体、TalkBack、外屏/内屏。599/600/839/840 与适当临界实际有效 pane 宽高、横屏短窗、高 DPI、分屏、多实例及 36.1 同代补充切换，真实机型单列。目标至少 Android adaptive Tier 2 体验，但没有证据不宣称官方等级或评分。

## 四、M4–M8 后续阶段增强（不抢跑）

| 阶段 | 具体升级及边界 |
|---|---|
| M4 | API36 RESTRICT_LOCAL_NETWORK opt-in 合成验拒绝/授予/撤回、Wi-Fi 切换、前后台、网络消失和证书过期，不把系统许可等同成员/设备绑定；固定 mTLS、来源/回执及批次原样，默认无监听，未来 target37 ACCESS_LOCAL_NETWORK 另审。 |
| M5 | Health Connect 仅 Android16 系统 & Jetpack feature/extension 检测，逐类权限、历史默认读取窗口30天（首次授权前）、扩大历史权限另行明确；撤权、重装、分页/游标过期、原生步数来源（android 或设备 SPN，按实际元数据）与厂商 App 聚合重复、来源优先级、重扫及跨午夜/时区。只读本人、代录不读系统、无后台读/写/自动上传。不伪造来源或单位。 |
| M6 | 后台调度受 Android16 配额/Doze/系统撤权等影响；提醒只用按需权限和可恢复调度，非必要不申请精确闹钟或常驻 FGS，不承诺准点；通知锁屏通用，点击先解锁再处理，不自动入账。照片优先系统 Photo Picker/显式用户授权的单选 URI，验证实际类型/尺寸/来源、取消/权限/弱引用，必要时系统相机拍摄，禁止全相册扫描或私密外发；选择媒体可能来自云提供方，真实网络/读取需明确审定且离线候选拒绝不能证明本地的来源。 |
| M7 | Android16 BLE 远端 bond loss、系统重新配对提示、公用 CDM 能力按需使用；禁止自动复活旧绑定、盲目重新连接或代理设备归属，冻结已使用来源，逐型号实机回归。 |
| M8 | 同一冻结源码的 debug/preview 与 release 分轨（包名、签名、数据目录、能力、真实权限）；仅生产许可后发布。锁依赖/校验、SBOM、原生 ELF 和 APK ZIP 对齐、签名/AAB/升级/撤回/卸载备份测试；Macrobenchmark+Baseline Profiles 在固定实体机和合成数据上比较前后，记录启动、帧时、P95、峰值内存和耗电。诊断只读脱敏、自检不替代真实健康功能或正式签核。 |

**同代系统隐私**：API36.1/QPR2 引入可配置跨平台 data extraction。保留 allowBackup=false、noBackupFilesDir、限定 cloud-backup/device-transfer rules，核对跨平台传输默认与配置行为，禁止新增自动跨平台路径；无实际 36.1/iOS 验证不宣称支持或已排除泄露，实际健康试用前仅经 HDMB/1 加密口令和明确选择/授权恢复；系统自动恢复不复活授权、数据或密钥。16 KB 设备测试使用实际 getconf PAGE_SIZE=16384、检查 native ELF PT_LOAD 与 zipalign -c -P 16 4、AAB/bundletool 对齐；禁用兼容模式或证明未触发，x86_64/arm64 各 ABI 检查，原生依赖不满足时先升级兼容版本而不是跳过。

**扩展但不开放**：Health Connect Medical Records/FHIR 只预留候选的来源能力、权限和报表原文映射设计，有明确分期/合规和合成审计后才启用；不自动判读或改报告参考范围。桌面小组件/快捷录入仅未来非敏感入口；进度通知仅用户主动任务的通用进度（备份/同步）；默认不展示私密数据、成员名或真实数值，不增加常驻任务。无云同步、系统 AI 读取健康、自动全量采集、未审第三方设备 SDK。

## 五、分阶段子门禁（不增加 M0–M8 的 50 个任务 ID 或 T01–T11 分母）

| 子门禁 | 归属 | 证据/通过条件 |
|---|---|---|
| A16-G01 | 00a–00d / T01 | M0 重定基线：50 任务映射、R0 共享向量、HDMB 候选、权限与风险表、错误码复用矩阵、依赖与许可；锁定源码和三项 SDK=36。现有证据分类，不重新执行旧 Android 测试。 |
| A16-G02 | 01a / T08,T10 | 确认正规 API36 SDK、完整普通镜像、加速；干净重编、lint、JVM/仪器测试，新 APK manifest 及权限白名单、哈希；16 KB ELF/ZIP 与合成 SQLCipher 实际读写证据（16 KB 模拟环境可验 x86_64；arm64 实体独立门禁，不将模拟结果冒充真机；AAB 与正式签名单列 G12）。 |
| A16-G03 | 01a / T01,T03,T04 | 错误码注册、生成、两端同义、双语一致、未知码/未知回执 fail closed；日志合成哨兵和诊断预览无泄露（正式诊断出包留 08c）。 |
| A16-G04 | 01b–01c / T07 | 统一 HdTheme 和可复用组件；普通/折叠/半折/可调整窗；20轮姿态、全面屏/IME/预测返回、深浅色、对比、字号、导航、触控，零跨缝/溢出/丢稿。 |
| A16-G05 | 01d / T03,T06 | 应用级唯一授权租约、顶层焦点、屏幕/进程/多实例、系统认证受控例外、A/B/A、时钟/过期、取消/重放；授权前后结果与提交线性化，失焦不泄露、不自动解锁。 |
| A16-G06 | 01d–01e / T05,T08 | 创建、密钥、封装、库与清单故障注入；中断前/后原子发布、异常保留、只清可信半成品；加密换机原型、系统备份禁用的静态/合成运行验证；36.1 跨平台实机隐私为独立真实数据门禁，未验证不得开放真实档案。 |
| A16-G07 | 01b–01d / T03,T06 | 能力中心状态/说明/错误提示及权限变化；预览无真实权限申请、无网络行为。 |
| A16-G08 | 04a–04d / T03–T06 | 局域网拒绝/撤回/换网及 mTLS/成员绑定, 真实授权双设备体重，未知结果原始批核对，不重复提交。 |
| A16-G09 | 05a–05d / T02,T03 | HC 实际功能/历史权限、本人来源、手机原生/厂商重叠、增量重扫与失权；无额外后台权限。 |
| A16-G10 | 06b,06d / T06,T08 | 提醒配额/重启/锁屏隐私和用户选择媒体边界；无未经同意的全相册/云/后台读取。 |
| A16-G11 | 07a–07d / T02–T05 | BLE bond loss、明确重新授权、逐型号证据；多桌面身份和原来的业务同步门禁不降低。 |
| A16-G12 | 08a–08e / T08–T10 | 签名、升级、备份恢复、工件溯源、SBOM、16KB 实机与性能及隐私；通过适用证据才开放，未授权正式分发独立阻断。 |

关闭 M0 必须 G01；M1→M2 必须 G02–G07 且原 M1 合成目标通过，真实资料还需主规范物理门禁。G08–G12 对应阶段再关闭。每项登记 SHA、构建 ID/哈希、设备 OS（含 minor/extension）、ABI、页面大小、synthetic/真实标记、时间、输入边界、实际断言、结果和缺口；合成/模拟通过不替代实际仪器、真机、安全授权、签名和发行。只做本阶段适用的定向验证，里程碑完整回归一次，不自动发 CI。每次评审按主规范分母去重，子门禁只提供相应 T 项的阶段证据（例如 G02 不等于整项 T10 发布验收），不提高既有历史分值或凭方案给产品打分。

## 六、参考与实施证据

- [API36 target 行为变化](https://developer.android.com/about/versions/16/behavior-changes-16)、[所有应用的变化](https://developer.android.com/about/versions/16/behavior-changes-all)、[QPR2](https://developer.android.com/blog/posts/android-16-qpr-2-is-released)
- [AGP 兼容表](https://developer.android.com/build/releases/about-agp)、[16 KB](https://developer.android.com/guide/practices/page-sizes)、[Macrobenchmark](https://developer.android.com/topic/performance/benchmarking/macrobenchmark-overview)、[Baseline Profiles](https://developer.android.com/topic/performance/baselineprofiles/overview)
- [自适应质量指南](https://developer.android.com/develop/adaptive-apps/quality-guidelines/adaptive-app-quality)、[大屏方向](https://developer.android.com/develop/adaptive-apps/guides/app-orientation-aspect-ratio-resizability)、[多窗口](https://developer.android.com/develop/adaptive-apps/guides/support-multi-window-mode)、[全面屏](https://developer.android.com/develop/ui/compose/system/setup-e2e)、[预测返回](https://developer.android.com/develop/ui/compose/system/predictive-back-setup)
- [BiometricPrompt](https://developer.android.com/identity/sign-in/biometric-auth)、[Keystore](https://developer.android.com/privacy-and-security/keystore)、[系统备份](https://developer.android.com/identity/data/autobackup)、[最小权限](https://developer.android.com/privacy-and-security/minimize-permission-requests)
- [Health Connect](https://developer.android.com/health-and-fitness/health-connect/get-started)、[历史及原生步数](https://developer.android.com/health-and-fitness/health-connect/read-data)、[Medical Records](https://developer.android.com/health-and-fitness/health-connect/medical-records)、[局域网权限](https://developer.android.com/privacy-and-security/local-network-permission)
- [离线优先](https://developer.android.com/topic/architecture/data-layer/offline-first)、[架构建议](https://developer.android.com/topic/architecture/recommendations)、[调度](https://developer.android.com/develop/background-work/services/alarms)、[进度通知](https://developer.android.com/about/versions/16/features/progress-centric-notifications)

截至本次修订，所有 A16-G01–G12 尚未执行至通过；旧预览 APK 已构建且不等于 v1.4。严禁用文档校验冒充 Android 运行验收。

## 七、自审记录（2026-12-26）

自审纠正四处易误读：36.1 一般补验与真实数据前跨平台隐私门禁分开；配色严格复用 §8.1 色板；16 KB x86_64 模拟、arm64 实体、AAB 正式签名分开；G02 不是 T10 发布整项通过。静态复核：50 项主任务、12 个子门禁与阶段绑定通过；缺门禁、重复门禁、错阶段任务、旧 minSdk 和旧兼容 API 五个纯内存反例均拒绝；三份规范文档共 88 个相对文件链接核对通过（未重复验证外部网站），AGENTS/PROGRESS diff --check 通过。未运行 Android 新构建或真机。

方案自评分 **9.5/10（非外部评审，非产品成绩）**：业务与便利19/20，契约一致20/20，权限隐私19/20，自适应14/15，断网恢复14/15，性能维护9/10。剩余待明确在 M0/M1：候选依赖精确版本和实际 lock/verification 记录、移动错误码逐项注册/协议映射、QPR2/OEM 的真实能力差异、跨窗口失焦和底层创建中断的实际证据、16 KB 原生库及实机性能。不得为追求评分提前认定这些事项通过。
