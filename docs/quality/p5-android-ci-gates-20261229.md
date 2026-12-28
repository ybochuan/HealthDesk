# HealthDesk P5 Android 独立 CI 门禁（候选 v1，2026-12-29）

## 1. 结论与范围

这是独立审查候选，只新增 workflow、四份 p0 策略/构建/负控/锁定依赖与本文件。基线 `3a028883af3fdcb542fd90e47a155d7b21e8b132`（M1–M4 已入主线）。Android 业务、依赖清单、Gradle lock、既有 `main-regression.yml`、PR18（桌面拆分/更新）、PR20（M5–M7）均不改。暂未开 PR、未触发 Actions、未配置分支保护，当前不宣称任何新 Android APK 或 Hosted CI 通过。

### 为什么必须拆开验证

- PR20 head `b34ecaff306678acbdfecf8f33edacfe5873b059`，当时 merge ref `a961cff5169cbae1b9e84ca9ae741fda57838f35`；206 个改动路径中 132 个 `mobile/android/`，无一命中旧主线回归的顶层 path whitelist。旧 workflow blob `387f533493d4fcdd110c9704eb2163d02fd41dcd` 在 base/head/merge 完全一致。
- PR19 #31 已成功、随后主线 #32 是桌面验证；两者与 PR20 无关。旧 workflow 有 `workflow_dispatch`，却没有 Android SDK/Gradle/原生测试。手动运行桌面工作流也不会补成 PR20 的 Android 必需检查。不可将缺检查、旧证据或其他 run 当作 Android 通过；不得撤销保护、绕过或反复空跑。
- 祖先中存在 `[skip ci]` 的存证提交，但上述 PR20 head 并无该标记。可证实的直接原因是路径过滤漏掉 Android，而不是有证据表明 GitHub 取消或已运行不显示。

## 2. 真实源码、固定门禁与触发

现有基线均为 org.healthdesk.preview、preview 0.3-m2 / versionCode 3、JDK17、AGP8.9.2、Kotlin2.0.21、Gradle8.11.1、compile/min/target SDK36、build-tools36.0.0；根使用 `LockMode.STRICT`，项目 metadata 校验 SHA256（不是密码学签名依赖验证的替代）。wrapper 固定 distribution SHA256 `f397b287023acdba1e9f6fc5ea72d22dd63669d59ed4a289a29b1a76eee151c6`。所有项目构建、锁文件、version catalog、wrapper jar/scripts 的 Git blob 是策略中的确切名单，共同基线14项、M567配置19项；PR20 比基线多独立 m5Hc、m6CareLab、m7Lab 等锁和模块。拒绝未知、不完整配置或从 M567 回退到 M14 的减项构建。未来 Gradle/锁升级必须有独立策略审查，不默默换依赖或减模式；现有名单不足以批准任何新增 SDK/生产权限。

新 `android-p5.yml` 只响应同私库、目标 `main` 的 `pull_request` opened/synchronize/reopened/ready_for_review；无路径级触发过滤、无 push、无 workflow_dispatch、无 schedule。重新指向 main 的 PR 应由拥有者确认正常评审/同步触发，不伪造状态。本门禁不处理外部 fork。权限只有 `contents: read`、checkout不持久化凭据、固定官方 action commit、无真实 secrets、第三方账户、个人数据、日用包/发行或部署。每个 PR 新变更取消已过期的 run；每个 matrix job 独立环境，最多3路并发，时间上限是保护而非测得耗时。

| Job | 规则与实际输出 |
|---|---|
| plan | 实际 PR event/base/head/GITHUB_SHA；checkout HEAD 必须等于合并 SHA、双父顺序精确、唯一 merge-base；两段 NUL 分隔 Git diff 取并集，检测删除、非规范路径与未知配置。根据实际 Git 配置身份选择2/8项而非 PR 自报 flag。 |
| contract | Android 有变化才运行，真实锁定 JVM、已有 R0、静态源码、配置正/负控，实际 JUnit/XML计数；无 Android 设备。 |
| candidate | 同一精确合并提交，逐 mode 独立 Debug app/test/Lint、真正 SDK 工具验 APK、静态 native ABI/权限/DEX，冻结 artifact。fail-fast=false，失败不吞；并行上限3；没有真实 APK 安装。 |
| android-gate | `if: always()` 无条件读取三个 job 的实际结果、重新计算同一个可信 Git plan（不得减矩阵、丢模式、停跑、fail/cancel、缺结果）。有影响只接受完整 contract + matrix success，结果 `PASS_STATIC_BUILD_ONLY`；无影响仅要求分类成功且两 job skipped，输出 `NOT_APPLICABLE`，不叫 Android 已验证。 |

分类宁可多跑：明确不相关的根文档、`design/v2/`、`docs/sport/`/`docs/ui/`/`docs/ocr/` 下 markdown 可以 N/A；Android、shared contract、核心会话/数据层、p0、CI 及未知路径一律有影响。若 profile 发生变化，N/A 非法。每次计划记录 base/head/merge SHA、模式数、变更路径数、排序后路径 SHA。所有四份执行规则从实际 **base** 的固定 blob 独立加载并运行；首装仅允许基线 3a02888 + 本候选六个纯新增路径，无任何产品改动、删除/重名，且要求独立拥有者审查。CI workflow 本身也须独立审查；这不是对可任意修改仓库或 GitHub Actions 的敌对贡献者沙箱。后续更新策略先单独审查，不用变更后的产品脚本替换本次可信计划，不以跳过 GitHub 必需检查替代审核。如 main 前移应重新核对 first-rollout 基线后才走独立 PR。

## 3. 初期矩阵（真实 build.gradle 已核对）

| 模式 | 实际 Gradle flag | 包名后缀；ABI |
|---|---|---|
| ordinary（当前 M14+M567） | 无 | 无；arm64-v8a + x86_64 |
| M4（当前 M14+M567） | `-Pm4Lab=true` | `.m4`；双ABI |
| M5 synthetic | `-Pm5Lab=true` | `.m5`；双ABI |
| M5 readiness ARM64 | `-Pm5Readiness=true -Pm5ReadinessAbi=arm64-v8a` | `.m5readiness`；仅arm64-v8a |
| M5 readiness x86_64 | `-Pm5Readiness=true -Pm5ReadinessAbi=x86_64` | `.m5readiness`；仅x86_64 |
| M5 Health Connect | `-Pm5Hc=true` | `.m5hc`；双ABI |
| M6 care | `-Pm6Lab=true` | `.m6`；双ABI |
| M7 synthetic native fixture | `-Pm7Lab=true -Pm7NativeLab=true` | `.m7native`；双ABI |

每个 job 先检查 Git 工作树实际产品/lock 未变、官方预装 SDK package.xml + source.properties、JDK、平台 jar 与 build-tool SHA（JDK17 Android runner 实际路径来自环境，不预设用户电脑），使用独立 `GRADLE_USER_HOME`、`ANDROID_USER_HOME` 和临时目录。固定 Ubuntu24.04 x86_64、CPython3.12。官方 runner 镜像清单列出 SDK36/build-tools36.0.0/JDK17；真正 runner 缺任何一项立即失败，不自动接受授权、升级 SDK、改本机 Android 或下载未知镜像。没有使用 ADB、KVM、AVD。当前云端没有该 hosted runner 的实际运行证据。

所有 Gradle 构建命令共享：`bash ./gradlew --no-daemon --no-build-cache --console=plain --dependency-verification strict --max-workers 2 -Pkotlin.compiler.execution.strategy=in-process`。真实依赖首次使用 Gradle 配置的公开仓库，可联网，但 wrapper+项目锁+metadata 不放宽；实际 APK 构建**不**称离线。随后用已有缓存执行 `--offline :app:tasks --all`，要求 Debug 存在、普通 Release 任务存在、所有实验 Release 不存在。此只证明离线配置，不宣称再次完全离线构建。无候选复用旧 APK、无跨 mode 共用同一 APK、无自动部署。M567 合同还实际逐一拒绝六个业务 opt-in 两两组合（15种），拒绝 M7 native 缺 M7Lab、未绑定ABI、非法ABI，共18项；须非0并匹配确切 Gradle 失败原因，不以断网/编译坏掉当负控通过。M14只有一个实验，此18项不适用。今后再加 mode 需明确锁和相同负控。

## 4. 合同组与 APK 组

- P5 原 `verify_p5_plan.py` 50项；auth/m4 两份现有 Python 测试；`./gradlew --dependency-verification strict :contract:test` 纯合同（M14至少30；M567至少46），真实 JUnit report 无失败/跳过及足量测试；Python 同样检查体量与退出码。原 R0 跨端协议（IANA2026f、10 coexisting projections、26 invalid、18 raw+5 wire、7 sequences/30 attempts）以官方 PyPI 固定 wheel SHA、`--require-hashes --only-binary=:all:` 安装，`pip check`，不引入未锁库、不开数据库网路。
- M567 扩展：`-Pm6CareLab=true :m6CareLab:test` 至少20；`-Pm7Lab=true :m7Lab:test` 至少59；旧 Python 确切断言3/5/7/7、两个合成 SQLite probes 5/12；M5 SDK Evidence 5条用现有锁定 Kotlin/JVM 编译器及 Maven jars；M7 detached `verify.py` 至少118+3（与59项及7项历史有重叠，不累加为总数）。构建进程使用 JDK17、目标17；依赖 jars 只按 metadata SHA 从真实 Gradle cache 取。
- **区别两个 SDK jar**：实际编译用 runner 正式预装 `platforms/android-36/android.jar`，记录其真实 SHA。M7 detached contract 另有现有源码固定 AOSP `3b7daadc4e54d51439e5ae9b4dbd96cda8b6104e/36/public/android.jar`，官方 Git blob `2374e9ca9a010b9dd87815a649351854e949059e` 和 SHA256 `738e68485655e955b2703adfdd838f27b62a2f5fc4f95b2ad1be82ca3d7a9f46`。runner jar 只有字节确实相同才可用；否则从原官方固定 HTTPS Git blob 取 Base64，限80 MiB、无重定向、两种身份均验证，再使用原脚本离线编译；绝不以其他 SDK 版本、手写桩或错误内容替代。它不是第二个 SDK 安装、不安装 APK、不运行 BLE。
- APK组实际 `:app:assembleDebug :app:assembleDebugAndroidTest :app:lintDebug`；Lint报告真实存在、无 fatal/error（记录 warnings），不接受已存在 APK/Lint。真正 `aapt dump permissions/badging/xmltree` 核验包名、现有 preview 版本、36/36 SDK、launcher、backup=false、cleartext=false、instrumentation target/runner；ordinary/M6/M7仅普通生物识别与本包内部动态 receiver 权限，M4新增三条明确网络权限且无真实同步声明，M5 readiness 仅该包内部 receiver，M5HC仅另有 WEIGHT/SLEEP/STEPS 三 READ（无 WRITE/BLE/外网），且限制 Health Connect usage alias。AndroidTest manifest 仅有限测试权限，不可请求真实健康读写或网络/BLE。
- 真实 `apksigner verify --verbose --print-certs` 必须单一现代 signer，app/test同证书；`zipalign -c -P 16 4`；从 APK 原始 ZIP 对每个 native ELF 按真实 machine、PT_LOAD alignment≥16KiB/offset-vaddr congruence、段界限与未压缩存储验证；普通等双ABI，readiness 单ABI，必含各 ABI SQLCipher/Sodium/JNI，拒绝空 native/DEX、缩小 ABI、混入真正或未获准 GATT driver、实验 DEX 类串漏/缺、错误测试类。PR20 逐mode复用现有 `verify_m5_apks.py`、`verify_m5_readiness_apk.py`、`verify_m567_hc_apk.py`，不改原断言。
- 证据每job固定 source plan、runner image/version、SDK/tool SHA、实际 argv/退出码/log SHA、JUnit/lint、APK SHA/byte size/package/version/permissions/signers/native列表/manifest SHA。成功artifact仅隔离调试构件和证据，保留7天；失败时另上传已有合成日志，不改变原 job 失败、缺日志不是通过。不上传密钥、缓存、用户 APK/资料。

## 5. 本轮已经实际跑过的候选验证（不是 hosted CI）

| 项目 | 实证 |
|---|---|
| 原路径过滤负控 | 实际使用旧规则运行新增移动路径必进门禁测试，1失败（预期），不是旧安卓业务失败。 |
| 新门禁单测 | 19/19（包含真实临时 Git 双父/删除/两次diff、模式完整性及降级拒绝、非 Android N/A、job cancellation/skip、未知配置/锁、APK权限/ELF/JUnit/Lint结构和 stub 负控）。`static-green-final.log` SHA256 `c7895d3e13534796c100b3409290833b3d7c0460668c7b7716d6dc6f08d854b3`。临时 Git 只合成文本，无账号数据，不是测试目标真实 PR。 |
| R0 | main3a 与 PR20 五个原始文件逐 Git blob 一致：使用 CPython3.12 fresh venv、锁定7个官方 wheel、实际 pip check 无破依赖、原 oracle 运行通过，覆盖上述全部数量。依赖锁 SHA256 `a4b10c6b1bed00d663f422aa4ab6372f663cd3ec3c06768137c29c3082151730`，完整安装log SHA256 `c503a0ac9d35e387b0e81a34c70b12f1450252cf983b20f4c62ab27f66bf114d`，oracle log SHA256 `de4a3ec815fcc2cd4502c5452dd8235eb1df31084eb65bcad5a72cd5888b6f1a`。 |
| M7 固定 AOSP 公开 stub 来源 | 本轮实际向上述官方固定 URL 只读下载，HTTP200，解码27,624,637字节，精确 SHA256/Git blob 都匹配（不声称本轮重新编译 M7）。 |
| YAML/脚本 | 本轮解析与 shell syntax 检查独立执行；脚本逻辑小测试为合成输入，不代替 GitHub runner。 |
| APK/真实Android | 本候选无实际 Hosted Gradle、SDK 工具、签名或APK生成、设备测试；待首个正式run验证配置、公开下载/代理可用性、Lint/依赖完整性及实际 ELF/DEX等。失败应完整保留并处理真实原因。 |

可在隔离源码复核：`python3 -B -m unittest discover -s p0 -p test_android_ci_gate.py -v`（静态策略测试）；R0 按上文独立安装依赖从项目根 `python -B p0/verify_mobile_contract.py`。不得以静态19条或R0的结果直接合 PR20。

## 6. 真实设备/运行时另行验收，不在本 CI 冒充通过

运行矩阵：API36.0 4KB 和16KB分别独立正常启动，准确 AVD identity/serial `emulator-*`、真实 page size、两项兼容开关实际关闭；不打真实 BLE、不授权用户的健康或系统数据、不操作日用程序或手机、不把4KB当16KB。安装后的 app/test/writer 逐字哈希/签名读取回证，对应本次准确构件和源，真实 Android/JUnit退出、具体测试与数量，成员 A/B/A、正常锁屏/系统认证、HC 双合成普通 UID preflight/公开系统授权和撤权、真实 SQLCipher 加密保存/事务（旧证据只接受原构件 SHA）。如果 hosted runner 未来没有可证 KVM、官方API36 16KB 镜像和系统 UI 条件，不把静态 ZIP16 或 ELF 对齐当 16KB native 实跑；另经允许使用专用夹具。SDK 36 镜像、许可和物理机验收均不由本 CI 自动获取。M7 实际 BLE 数据/云端厂商授权、跨端网络/设备、M8 签名原位升级和数据库/备份保全、日用及正式发布仍是独立门禁。现有旧验收证据见 M5 `e933502`、M6 `8500bf5`、M7 `aa120c9` 及 PR20 纯合同证据；当前候选不重复跑旧镜像、不外推旧结果。

## 7. 合法实施次序（避免额外空跑）

1. 拥有者独立评审本候选6个新增文件、固定动作/锁、实际 main SHA。仅获认可后建立独立 CI-only PR 到 main，单次正常 PR run 应得到 2 模式的真实验收；不把 PR18 或 PR20 代码塞入首次 bootstrap。若平台不产生新 workflow 检查，保留未通过，查事件/授权状态，不以 dispatch 假冒。
2. 仅其真实合同+全部APK组通过、必需检查对应同一 SHA 后才合入。核对本私库当前保护/ruleset 需要的旧 desktop verify 与新固定名 `Android P5 merge gate (static build only)`；新增或更改规则须拥有者明确批准。不得删除旧门禁来让 Android 过，且 N/A 与真实通过区分。
3. PR20 当前缺 Android CI、不得先合。第一 phase CI 合入后，重新核对 PR20 head 和新 main、合并树差异与 source SHA 后，以合法正常 synchronize 产生该 PR 的新 `pull_request` run（需拥有者分配；不是 dispatch）。必须计划 M567 全8模式+合同，并独立补齐旧必需 desktop 检查（如规则/共享改动要求）；若 PR18 尚未合入，仍保持独立，不能借它解决 Android。仅验证实际 required check 名/commit、无失败及被跳过组、完整 APK构件 evidence 后考虑合并。任何失败保留红灯，不用旧 #32、祖先 `[skip ci]` 或空提交假跑，不越过保护。
4. 实测真实 CI 耗时后再决定缓存/runner并行策略；初始不做持久 Gradle 缓存，避免错用依赖与签名，先保证证据可靠。后续针对安全 CI 限速、独立升级与设备运行组按批准逐步落实。正式 Windows CI、PR18、Android平台门禁不同任务，不能混为一个大 CI。

## 可信资料（用当前官方清单作预期，不等于 runner 当轮实证）

- [Ubuntu24.04 官方 runner 镜像软件清单](https://github.com/actions/runner-images/blob/main/images/ubuntu/Ubuntu2404-Readme.md)
- [Android Gradle Plugin / API 对应关系](https://developer.android.com/build/releases/about-agp)；[Android 官方16KB指南](https://developer.android.com/guide/practices/page-sizes)
- [固定 AOSP API36 公共类型 jar](https://android.googlesource.com/platform/prebuilts/sdk/+/3b7daadc4e54d51439e5ae9b4dbd96cda8b6104e/36/public/android.jar)
- [GitHub 跳过 workflow](https://docs.github.com/en/actions/how-tos/manage-workflow-runs/skip-workflow-runs)；[required checks 故障排查](https://docs.github.com/en/pull-requests/how-tos/merge-and-close-pull-requests/troubleshooting-required-status-checks)
- [checkout 固定 commit](https://github.com/actions/checkout/tree/3d3c42e5aac5ba805825da76410c181273ba90b1)；[upload-artifact 固定 commit](https://github.com/actions/upload-artifact/tree/043fb46d1a93c77aae656e7c1c64a875d1fc6a0a)
