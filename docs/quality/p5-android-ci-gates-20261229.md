# HealthDesk P5 Android 独立 CI 门禁（候选 v3，2026-12-29：宿主 classifier 与首轮三件 BOM 精确补签）

## 1. 结论与范围

本 v3 独立审查候选仍仅新增原 workflow、四份 p0 策略/构建/负控/锁定依赖与本文件（6 ADD），并精确修改 Android verification metadata 四个经官方校验的同版本 artifact（原 Linux AAPT2 加首轮实际请求的三件 BOM metadata，1 M），合计7路径。原 v1 `67b00a0` 与 v2 `6cca1a9` 原样保留。基线 `3a028883af3fdcb542fd90e47a155d7b21e8b132`（M1–M4 已入主线）。Android 业务、依赖版本清单、Gradle lockfile、既有 `main-regression.yml`、PR18（桌面拆分/更新）、PR20（M5–M7）均不改。v2 已正式进入 PR21，首轮真实 run 失败，v3 未更新该 PR、未触发下一轮 Actions、未配置分支保护，不宣称任何新 Android APK 或 Hosted CI 通过。

### 为什么必须拆开验证

- PR20 head `b34ecaff306678acbdfecf8f33edacfe5873b059`，当时 merge ref `a961cff5169cbae1b9e84ca9ae741fda57838f35`；206 个改动路径中 132 个 `mobile/android/`，无一命中旧主线回归的顶层 path whitelist。旧 workflow blob `387f533493d4fcdd110c9704eb2163d02fd41dcd` 在 base/head/merge 完全一致。
- PR19 #31 已成功、随后主线 #32 是桌面验证；两者与 PR20 无关。旧 workflow 有 `workflow_dispatch`，却没有 Android SDK/Gradle/原生测试。手动运行桌面工作流也不会补成 PR20 的 Android 必需检查。不可将缺检查、旧证据或其他 run 当作 Android 通过；不得撤销保护、绕过或反复空跑。
- 祖先中存在 `[skip ci]` 的存证提交，但上述 PR20 head 并无该标记。可证实的直接原因是路径过滤漏掉 Android，而不是有证据表明 GitHub 取消或已运行不显示。

## 2. 真实源码、固定门禁与触发

现有基线均为 org.healthdesk.preview、preview 0.3-m2 / versionCode 3、JDK17、AGP8.9.2、Kotlin2.0.21、Gradle8.11.1、compile/min/target SDK36、build-tools36.0.0；根使用 `LockMode.STRICT`，项目 metadata 校验 SHA256（不是密码学签名依赖验证的替代）。wrapper 固定 distribution SHA256 `f397b287023acdba1e9f6fc5ea72d22dd63669d59ed4a289a29b1a76eee151c6`。所有项目构建、锁文件、version catalog、wrapper jar/scripts 的 Git blob 是策略中的确切名单，共同基线14项、M567配置19项；PR20 比基线多独立 m5Hc、m6CareLab、m7Lab 等锁和模块。拒绝未知、不完整配置或从 M567 回退到 M14 的减项构建。未来 Gradle/锁升级必须有独立策略审查，不默默换依赖或减模式；现有名单不足以批准任何新增 SDK/生产权限。两套受信构建 profile 均要求四件精确新增的最终 review metadata blob；旧Windows-only与v2 AAPT2-only metadata 在候选、未来main或M567均拒绝，只容许旧 M14 `3a02888` 成为唯一首次引入门禁的历史父树。

### 2.1 实际 AAPT2 宿主依赖缺口，必须先补同版 checksum

独立交叉审核发现主线3a和PR20 b34的 `com.android.tools.build:aapt2:8.9.2-12782657` 验证 metadata 只包含 `-windows.jar` 和 POM；Ubuntu 的 AGP 需要同版 `-linux.jar`。这不是升级 AAPT2/AGP、不是 SDK 已装 aapt2 可替代、也不允许关闭 strict verification。Google 原 [AAPT2 官方说明](https://developer.android.com/tools/aapt2) 明确各宿主 Maven classifier；[Gradle 官方依赖验证文档](https://docs.gradle.org/current/userguide/dependency_verification.html) 要求信任来源校验值。

- 实际 HTTPS200 只读取得 Google Maven [Linux jar](https://dl.google.com/dl/android/maven2/com/android/tools/build/aapt2/8.9.2-12782657/aapt2-8.9.2-12782657-linux.jar)，2,315,715B，SHA256 `ffb7b7d419c7341dd013f2f87bfb0148f8bff0a2a47c222f54935b3b8f233605` 与 [Google官方 SHA256 sidecar](https://dl.google.com/dl/android/maven2/com/android/tools/build/aapt2/8.9.2-12782657/aapt2-8.9.2-12782657-linux.jar.sha256) 发布的64字符逐字一致；SHA1、MD5同时与各官方 sidecar 相符。ZIP CRC通过，内容仅META-INF、aapt2、NOTICE，aapt2 ELF64/x86_64；未执行这个下载的二进制。
- 同版本官方 POM 实测 SHA256 `ea462f7f0d66a2bce906d761f51e391aeaea30bf790d8c4fe2082c747ef3be0b`，坐标精确一致；Windows jar SHA256 `a1c812cc3100ef5ae90d46c12b2b8288133691ab63c5ec7b0f9a5da23b26549e`，两者匹配原仓两套元数据，不变化。实物/sidecar对照摘要日志 SHA `a6db20ad1b1955e7a7a4a391e3bc810fe207ea5d8ce46fc0dc15e47bb6dea1f4`。
- 保留所有原 XML 字节，在唯一 AAPT2 component 插入3行、213B，`origin="Google Maven official SHA-256"`。实际完整 XML artifacts 对照没有任何旧项增删/变化。原M14 blob `c53ecd27c882643f27cd3ce786bdcee18f1e66b6` 902 artifacts → 新 `f3956fcddf359eb8cbebff9f90015cd68f8539ff` 903。原M567 blob `1411e81e73806521eac80ff8fa50aea078fd52b7` 923 → 新 `1004b48e20b2fe06cd8da1eb4bd4aba13ff16f68` 924。实际 `git merge-file` 对原 b34/3a/精确新增项的3a XML 三方文件合并 exit0，逐字等于预期新M567；证据 SHA `fd56c3906e6f211fa2e718cf4bf0603d6ba9579ec73f96d4e83c040c4a65349b`。此只证明 XML 层承接，不是 PR20 已合并或新 Gradle 已跑。
- 两完整 metadata 中另一个显式宿主 classifier 是 `kotlin-native-prebuilt:2.0.21` Windows x86_64 ZIP；Android/JVM这些任务是否实际解析 `kotlinNativeBundleConfiguration` 尚无法确认，当前不调用全配置 dependencies/native 构建，不预加其它依赖。如果真实 Hosted Gradle 请求其他未锁 artifact，strict 必须失败、保留准确日志、独立核证再处理。既有配置中的通用 JAR 与 NDK Android ABI 不是宿主 classifier，不盲改。
- 可选 Windows hosted runner 仍须实际官方 API36/Build-tools36.0.0/JDK17 预检，并另适配路径、签名工具、Python Windows wheel、脚本和ELF验证；不等于用户 Windows 环境或真实 AVD。其私库 runner 计费/计算资源与 Linux 不同，不能无依据承诺更快/更省。v2 采用 Ubuntu + 唯一官方同版 AAPT2 checksum；本 v3 只补首轮确证的三件 metadata，不使用 `android.aapt2FromMavenOverride`、lenient/off 或自动写整个 verification metadata。首轮仍需真正 hosted build验证全部锁覆盖。

### 2.2 PR21 首轮真实红灯和三件 BOM 缺失（v3）

正式 PR21 head `e9aa4a1f2f1ed8055da0b842e6cc5e408bd75c2f`, base `3a028883af3fdcb542fd90e47a155d7b21e8b132`, merge `f974bc60806e9c9006de378fd866c0087704353d`；[run 52358394651](https://github.com/ybochuan/HealthDesk/actions/runs/52358394651)。真实 plan job `161943728414` 22/22测试，准确7路径、m14两模式、`impacted=true`，paths SHA256 `9bbfc74e90ca4bbc190ec8d5cf8cdb3a5cc76acfb18f1f67b1afc301cbe9f678`；aggregate job `161944283865` 正确因 contract、matrix未成功而失败，不是 N/A 或假绿。原始私库日志保留原 run，完整解码日志分别 SHA256 `d39ab2136d0f126074b45563a9cc89caa41e333458f5d443111806fc6435c07e` / `ac4118692eacc56f11eb1fa5841e9d9c5749fd2606e8d092df6469deb01034aa`。

| 实际失效 job | Gradle root `classpath` 同3项未能验证（非编译、设备或SDK失败） | 原完整日志 SHA256 |
|---|---|---|
| ordinary `161943822456` | BUILD FAILED in 33s | `82b36f4f21f8103accb0de4c4cb43d1661667a13e950afab468399c332cb6cce` |
| m4 `161943822535` | BUILD FAILED in 29s | `07f962aedb928ea7bfe85008fb1a84b06bfbe44c6d698c2ebfcdcebc63471376` |
| contract `161943822537` | BUILD FAILED in 24s | `d07526edff269829ab686fcc9819e56d975b619ca54b3f2709b1018715ae23d1` |

三个 job 实际同时指出 MavenRepo 的 `org.junit:junit-bom:5.10.2`、`:5.9.2` 的 `.module` 和 `org.jetbrains.kotlinx:kotlinx-coroutines-bom:1.6.4` 的 `.pom`。两真实原 metadata 与v2追加 AAPT2 后的两真实预演树中，JUnit同坐标已包含原 `.pom` SHA，但这两 `.module` 从未存在；coroutines-bom1.6.4整个component缺失。这是明确缺失验证项，不是现有 checksum 不匹配；不能替换旧hash或新添可接受备份hash。

| 官方 Maven Central 原件（下列全部真实 HTTPS200，独立 `.sha256` 文件也是200/逐字匹配，`.sha1`也匹配） | Bytes | 经实物验算 + 官方 SHA256 |
|---|---:|---|
| [JUnit 5.10.2 module](https://repo.maven.apache.org/maven2/org/junit/junit-bom/5.10.2/junit-bom-5.10.2.module) · [官方SHA256](https://repo.maven.apache.org/maven2/org/junit/junit-bom/5.10.2/junit-bom-5.10.2.module.sha256) | 6995 | `de23b114b3e4119a8fe6eb17bed5a3852816698bace67071579d6d927ebb080a` |
| [JUnit 5.9.2 module](https://repo.maven.apache.org/maven2/org/junit/junit-bom/5.9.2/junit-bom-5.9.2.module) · [官方SHA256](https://repo.maven.apache.org/maven2/org/junit/junit-bom/5.9.2/junit-bom-5.9.2.module.sha256) | 6956 | `ab137ba5a8e32c9b066bf9126a1c76dd5614b724ba5c0b02549772b5e9f4cf1f` |
| [Coroutines BOM 1.6.4 POM](https://repo.maven.apache.org/maven2/org/jetbrains/kotlinx/kotlinx-coroutines-bom/1.6.4/kotlinx-coroutines-bom-1.6.4.pom) · [官方SHA256](https://repo.maven.apache.org/maven2/org/jetbrains/kotlinx/kotlinx-coroutines-bom/1.6.4/kotlinx-coroutines-bom-1.6.4.pom.sha256) | 4291 | `ab2614855fba66aa8a42514dbe3d5a884315ffe1ed63f5932e710a8006245ce1` |

- 实读两 JUnit 同版本已锁 POM 控制件及官方 sidecar，原 SHA256 `169dd904a4b0f6520cffe658cc62292bfe9f3c14a989fa92120724cde43a9968` / `2ed07d65845131f5336a86476c9a4056b59d0b58b9815ab3679bb0f36f35f705` 完全相符；各 `.module` 的 api/runtime 18项 `(group,module,version)`约束分别与原 POM 18项逐值相同、没有文件或额外依赖，继续对应 JUnit 5.x/JUnit Platform 1.x 原版本。原POM保留。
- 实读官方 `kotlinx-coroutines-core-jvm:1.6.4` POM（SHA256 `09d960f85922903c2e52e126b17e9fa5020b425c469ec61944b3c01835547224`）已直接 import 同一 `kotlinx-coroutines-bom:1.6.4`。BOM17个管理项全部仍为1.6.4。原 app lock `e7dca7b0...`、contract `836625a1...` 两树一致，M567的m5Hc `a68b3c86...`/M6 `4e58d990...`/M7 `746284e1...`及原其他全部 lock 不变；这些原已有 KotlinCompiler 等 classpath 的 core-jvm1.6.4，原 app运行时的1.7.1/1.7.3不变，未升级任何依赖。官方实物/sidecar/坐标证据摘要 SHA256 `a73f771942f996fa60a36212a6a15cfe1b7d0fd0071425464dddc28eaa2d996d`。
- 在同一个 metadata 文件保留原 AAPT2 +3行，新增以上两 JUnit artifact 各3行及 coroutine component5行。相对旧main/B34总14行955B，旧所有 artifact XML逐字不变、只加四项；相对v2额外11行742B。逆操作分别逐字恢复历史原件、v2，未重排、替换或生成全文件。原M14 `c53ecd27...` 902→906 artifact，新 `39497d66f3ecc8bbb44c6bb54791ac42e1fad9de`；原M567 `1411e81...` 923→927，新 `437527ed19fadd5661ad0f4e363d32507d924443`。实际 `git merge-file` exit0，结果逐字等于预期M567新XML；证明原两树XML层承接，不冒称PR20合并。完整预演摘要 SHA256 `31e67a4ddd22539f10a088b6eb19edc53f0b8bafac526d6863a405c730d8ae1d`。
- 四个job first-loader 自身、可信 Python首轮与2/8profile同时更新精确新blob与仅四项内容白名单，旧 v2 AAPT2-only也拒绝，不能沿用失败head重跑。为若后续再遇冷缓存差异时更好定位，在隔离 `GRADLE_USER_HOME/gradle.properties` 只设置 [Gradle 官方 verbose console诊断](https://docs.gradle.org/8.11.1/userguide/dependency_verification.html#sec:troubleshooting-verification)，不改项目配置、网络仓库或 `--dependency-verification strict`，不写 metadata。当前冷依赖完整图未在本候选重新跑，其他未知件仍必须先失败再按实际原日志和官方来源逐件核验。

新 `android-p5.yml` 只响应同私库、目标 `main` 的 `pull_request` opened/synchronize/reopened/ready_for_review；无路径级触发过滤、无 push、无 workflow_dispatch、无 schedule。重新指向 main 的 PR 应由拥有者确认正常评审/同步触发，不伪造状态。本门禁不处理外部 fork。权限只有 `contents: read`、checkout不持久化凭据、固定官方 action commit、无真实 secrets、第三方账户、个人数据、日用包/发行或部署。每个 PR 新变更取消已过期的 run；每个 matrix job 独立环境，最多3路并发，时间上限是保护而非测得耗时。

| Job | 规则与实际输出 |
|---|---|
| plan | 实际 PR event/base/head/GITHUB_SHA；checkout HEAD 必须等于合并 SHA、双父顺序精确、唯一 merge-base；两段 NUL 分隔 Git diff 取并集，检测删除、非规范路径与未知配置。根据实际 Git 配置身份选择2/8项而非 PR 自报 flag。 |
| contract | Android 有变化才运行，真实锁定 JVM、已有 R0、静态源码、配置正/负控，实际 JUnit/XML计数；无 Android 设备。 |
| candidate | 同一精确合并提交，逐 mode 独立 Debug app/test/Lint、真正 SDK 工具验 APK、静态 native ABI/权限/DEX，冻结 artifact。fail-fast=false，失败不吞；并行上限3；没有真实 APK 安装。 |
| android-gate | `if: always()` 无条件读取三个 job 的实际结果、重新计算同一个可信 Git plan（不得减矩阵、丢模式、停跑、fail/cancel、缺结果）。有影响只接受完整 contract + matrix success，结果 `PASS_STATIC_BUILD_ONLY`；无影响仅要求分类成功且两 job skipped，输出 `NOT_APPLICABLE`，不叫 Android 已验证。 |

分类宁可多跑：明确不相关的根文档、`design/v2/`、`docs/sport/`/`docs/ui/`/`docs/ocr/` 下 markdown 可以 N/A；Android、shared contract、核心会话/数据层、p0、CI 及未知路径一律有影响。若 profile 发生变化，N/A 非法。每次计划记录 base/head/merge SHA、模式数、变更路径数、排序后路径 SHA。所有四份执行规则从实际 **base** 的固定 blob 独立加载并运行；首装仅允许基线 3a02888 + 本候选六个纯新增路径 + `mobile/android/gradle/verification-metadata.xml` 唯一精确修改；每个job独立校验原新Git blob、仅允许四个精确artifact插入，六个A/一个M，无任何产品改动、删除/重名，且要求独立拥有者审查。CI workflow 本身也须独立审查；这不是对可任意修改仓库或 GitHub Actions 的敌对贡献者沙箱。后续更新策略先单独审查，不用变更后的产品脚本替换本次可信计划，不以跳过 GitHub 必需检查替代审核。如 main 前移应重新核对 first-rollout 基线后才走独立 PR。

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
| 新门禁单测 | v1 原19/19仍只对应旧归档；v2 22/22保留于前一候选并已真实 PR21 plan 重跑22/22；v3 23/23（新增固定四项+旧v2拒绝、diagnostic-only严格参数及原有真实临时Git 6ADD+1M受控首次版本、重复段/改旧checksum或其它XML/旧Windows-only降级拒绝、额外路径拒绝；包含真实临时 Git 双父/删除/两次diff、模式完整性及降级拒绝、非 Android N/A、job cancellation/skip、未知配置/锁、APK权限/ELF/JUnit/Lint结构和 stub 负控）。`bom-tdd-green.log` SHA256 `20c9ecaa104fe76da4a197cceee7483ceac1eee9106310621a8ccbd5b85dcde0`；增补负控先在原v2策略实跑22条，4个预期RED（3 error/1 failure），日志SHA `dbe47b20e3cf533532d2fe24e7eb79ac3059fb9c5b40b1f1db211d4edf4d4c32`。临时 Git 只合成文本，无账号数据，不是测试目标真实 PR。 |
| R0 | main3a 与 PR20 五个原始文件逐 Git blob 一致：使用 CPython3.12 fresh venv、锁定7个官方 wheel、实际 pip check 无破依赖、原 oracle 运行通过，覆盖上述全部数量。依赖锁 SHA256 `a4b10c6b1bed00d663f422aa4ab6372f663cd3ec3c06768137c29c3082151730`，完整安装log SHA256 `c503a0ac9d35e387b0e81a34c70b12f1450252cf983b20f4c62ab27f66bf114d`，oracle log SHA256 `de4a3ec815fcc2cd4502c5452dd8235eb1df31084eb65bcad5a72cd5888b6f1a`。 |
| M7 固定 AOSP 公开 stub 来源 | 本轮实际向上述官方固定 URL 只读下载，HTTP200，解码27,624,637字节，精确 SHA256/Git blob 都匹配（不声称本轮重新编译 M7）。 |
| YAML/脚本 | 本轮实际4 jobs、8固定actions、8 Bash blocks语法、4份Python bootstrap byte-identical且编译通过；另以最终可信政策直接验真实两套XML；独立临时Git合并树放实际原/新 XML、完整6候选文件，直接运行 workflow 内嵌4份Python入口：4/4正确七路径通过，4/4额外路径拒绝，4/4旧v2 AAPT2-only拒绝，4/4额外XML字节拒绝，综合日志 SHA `2d860c2340f6bc0082518a3feb18930161190da39fec79f42a2126ec1ee07e2c`（合成 Git commit ID，仅 XML 文件是真实字节）。脚本逻辑测试不代替 GitHub runner。 |
| APK/真实Android | 本候选无实际 Hosted Gradle、SDK 工具、签名或APK生成、设备测试；待首个正式run验证配置、公开下载/代理可用性、Lint/依赖完整性及实际 ELF/DEX等。失败应完整保留并处理真实原因。 |

可在隔离源码复核：`python3 -B -m unittest discover -s p0 -p test_android_ci_gate.py -v`（静态策略测试）；R0 按上文独立安装依赖从项目根 `python -B p0/verify_mobile_contract.py`。不得以静态23条或R0的结果直接合 PR20。

## 6. 真实设备/运行时另行验收，不在本 CI 冒充通过

运行矩阵：API36.0 4KB 和16KB分别独立正常启动，准确 AVD identity/serial `emulator-*`、真实 page size、两项兼容开关实际关闭；不打真实 BLE、不授权用户的健康或系统数据、不操作日用程序或手机、不把4KB当16KB。安装后的 app/test/writer 逐字哈希/签名读取回证，对应本次准确构件和源，真实 Android/JUnit退出、具体测试与数量，成员 A/B/A、正常锁屏/系统认证、HC 双合成普通 UID preflight/公开系统授权和撤权、真实 SQLCipher 加密保存/事务（旧证据只接受原构件 SHA）。如果 hosted runner 未来没有可证 KVM、官方API36 16KB 镜像和系统 UI 条件，不把静态 ZIP16 或 ELF 对齐当 16KB native 实跑；另经允许使用专用夹具。SDK 36 镜像、许可和物理机验收均不由本 CI 自动获取。M7 实际 BLE 数据/云端厂商授权、跨端网络/设备、M8 签名原位升级和数据库/备份保全、日用及正式发布仍是独立门禁。现有旧验收证据见 M5 `e933502`、M6 `8500bf5`、M7 `aa120c9` 及 PR20 纯合同证据；当前候选不重复跑旧镜像、不外推旧结果。

## 7. 合法实施次序（避免额外空跑）

1. 拥有者独立评审本候选6个新增文件及 metadata 仅四个官方同版artifact（7路径）、固定动作/锁、实际 main SHA。PR21 现正式旧head `e9aa4a1` 首轮已红；本独立存证commit `[skip ci]`，不能直接用它产生检查。获认可且旧 PR21 精确head未变后，创建非skip正常后继commit，父为现PR21 head、tree为本经审查v3 tree；仅非force更新现有PR21一次，核对相对main仍6个ADD+1个精确M。使用此真实新head的单次PR synchronize run，不启动旧SHA rerun、不重开/另建重复PR、不混PR18/20。首轮应重新实际验证普通/M4两mode、合同及aggregate；不得因原 plan通过而外推后续。
2. 仅其真实合同+全部APK组通过、必需检查对应同一 SHA 后才合入。核对本私库当前保护/ruleset 需要的旧 desktop verify 与新固定名 `Android P5 merge gate (static build only)`；新增或更改规则须拥有者明确批准。不得删除旧门禁来让 Android 过，且 N/A 与真实通过区分。
3. PR20 当前缺 Android CI、不得先合。第一 phase CI 合入后，重新核对 PR20 head 和新 main、合并树差异与 source SHA 后，核对真实合并树 metadata 恰为最终新M567 blob `437527ed...`（旧b34自身仍旧工件，不能独立作为Linux构建目标），以合法正常 synchronize 产生该 PR 的新 `pull_request` run（需拥有者分配；不是 dispatch）。必须计划 M567 全8模式+合同，并独立补齐旧必需 desktop 检查（如规则/共享改动要求）；若 PR18 尚未合入，仍保持独立，不能借它解决 Android。仅验证实际 required check 名/commit、无失败及被跳过组、完整 APK构件 evidence 后考虑合并。任何失败保留红灯，不用旧 #32、祖先 `[skip ci]` 或空提交假跑，不越过保护。
4. 实测真实 CI 耗时后再决定缓存/runner并行策略；初始不做持久 Gradle 缓存，避免错用依赖与签名，先保证证据可靠。后续针对安全 CI 限速、独立升级与设备运行组按批准逐步落实。正式 Windows CI、PR18、Android平台门禁不同任务，不能混为一个大 CI。

## 可信资料（用当前官方清单作预期，不等于 runner 当轮实证）

- [Windows 官方 runner 预期软件清单](https://github.com/actions/runner-images/blob/main/images/windows/Windows2025-Readme.md)；[GitHub Actions 计费规则](https://docs.github.com/en/billing/concepts/product-billing/github-actions)
- [Ubuntu24.04 官方 runner 镜像软件清单](https://github.com/actions/runner-images/blob/main/images/ubuntu/Ubuntu2404-Readme.md)
- [Android Gradle Plugin / API 对应关系](https://developer.android.com/build/releases/about-agp)；[Android 官方16KB指南](https://developer.android.com/guide/practices/page-sizes)
- [固定 AOSP API36 公共类型 jar](https://android.googlesource.com/platform/prebuilts/sdk/+/3b7daadc4e54d51439e5ae9b4dbd96cda8b6104e/36/public/android.jar)
- [GitHub 跳过 workflow](https://docs.github.com/en/actions/how-tos/manage-workflow-runs/skip-workflow-runs)；[required checks 故障排查](https://docs.github.com/en/pull-requests/how-tos/merge-and-close-pull-requests/troubleshooting-required-status-checks)
- [checkout 固定 commit](https://github.com/actions/checkout/tree/3d3c42e5aac5ba805825da76410c181273ba90b1)；[upload-artifact 固定 commit](https://github.com/actions/upload-artifact/tree/043fb46d1a93c77aae656e7c1c64a875d1fc6a0a)


## 13. M5HC fixture 分层门禁（policy-only 预审，2026-12-29）

**原始真实红灯保留。** PR21 的正式 f5d10138c05d48da6768c974a9eb23e71c717dda 已提供可信 CI；PR20 首次组合 run 52362588866（head 2352bd011de9ce7bcd2713e4cd856ca9ee56db54）中计划、合同和 ordinary/M4/M6/M7/M5 synthetic/两 ABI readiness 均实际成功。M5HC job 161958187314 的 Gradle app/test APK 与 lint 真实 BUILD SUCCESSFUL（5m23s），offline configuration 也通过；随后可信 DEX 检查在 SyntheticHcProvider 报错，aggregate 正确红灯。编译成功不是 APK 隔离通过，不能把旧结果当成新候选证据。

### 13.1 冻结分层与可信基线

本次 policy-only 预审以 f5d10138c05d48da6768c974a9eb23e71c717dda 为唯一父提交，只改 p0/android_ci_gate.py、p0/android_ci_build.py、p0/test_android_ci_gate.py 和本记录。不包含 Android 业务、Gradle 配置、依赖锁、XML、manifest、权限、CI workflow、Windows 或日用构建修改。

- 产品侧单一 m5Fixture sourceSet 方案预期 app/build.gradle blob 从 6672f8224cf8a4e9f0b04e46099b92a039fde6ee 变为 e1d2fd5cf794fdad53813adb948369a6dc84e172（精确两条 source directory：synthetic/readiness app Debug、HC androidTest）。本策略只认可后者，不再允许旧共目录泄漏配置；M14 全部 14 项配置和 M567 其余 18 项锁定输入不变。
- M567 必须存在 5 个普通 blob：m5Fixture 下 HcFixtureAuthority.kt / HcFixturePages.kt / HcFixtureWeight.kt / HcFixtureSleep.kt / HcFixtureSteps.kt，并且 HcLabController.kt 只位于 m5Synthetic，不允许旧 m5Lab controller 路径。已有模块完整性围栏、M14→M567、禁止回退、完整八 mode、独立聚合逻辑不变。
- 普通 / M4 / M5 synthetic / 两 readiness / M6 / M7 原 marker 及所有 modes 的签名、权限、SDK、APK、ELF、ZIP、依赖 strict 与离线配置检查原样；HC app 改为真正 SDK 路径的 8 个实际类定义（HcPlatform/HcKind/HcOwner/HcProjection/HcLedger/HcWeight/HcSleep/HcSteps），不再要求合成 HcAuthority 出现在真实 app。HC 权限仍为既有三项 READ + 原普通权限，不增加系统授权、网络、后台或真实数据操作。
- HC app 禁止合成 authority/provider/permission/snapshot、SyntheticHcProvider、PageFeed / 三具体 Feed、合成及旧 fixture facade、HcLabController/HcLabEntryKt/HcScenario 的精确类描述符与嵌套引用，并拒绝三种独有 synthetic factory 的精确 DEX 字符串。共享 DTO 的历史 fixture.aggregate 标识与通用 collectSource 名不被误伤。真实 app 不含 fixture，不能靠只改类名或删除测试过门禁。
- HC test APK 的类定义来源必须真实是 class_defs（不是 dex 字符串引用）：14 种 fixture 实现、10 种现存测试（HcAuthorityTest/HcWeightTest/HcSleepTest/HcStepsTest/HcCurrentFactTest/HcCurrentNativeLedgerTest/HcFactFenceTest/HcSdkColdFixtureGateTest/HcEmulatorTest/HcPlatformLedgerTest）全部存在；共享 HC app class 允许引用、不允许 test APK 重复定义，旧入口和 controller 也不得编入 HC test。逐个 DEX 读取有界 header/string_ids/type_ids/class_defs，并拒跨 DEX 重复定义、未知/截断格式和坏索引。当前只认可标准生产 DEX 035/037/038/039/040；[AOSP DEX 规范](https://source.android.com/docs/core/runtime/dex-format) 明确 Android 16 的 041 容器仍是实验，不静默解析未审格式。HC 旧 verifier 继续执行并显式接收 --apk 与 --test-apk（产品侧已按独立方案约定 CLI），保留其权限及测试目标验证。静态类定义与签名证明不等于实现或真机执行证明。

### 13.2 独立策略负控证据

- 在独立云端临时目录，保留真实 f5 原 gate/build 代码、只加入新策略测试先跑 RED：32 项中预期 11 failures、3 errors，exit1。具体旧行为包括旧 M567 配置仍被接受、缺 fixture 文件和旧 controller 路径未拒、旧 HC HcAuthority 被接受且新共享类无合成 authority 被拒、只有测试类字符串引用可冒充存在。RED 日志 SHA-256 84131bacefd14b1064797bb98b6b9d7de2b67e4967dea680b4fa0d4f6d90a70e。
- 新 gate/build 先获得 32/32，exit0（日志 SHA-256 41fe6ed52316db69a07b6b292e757fc56f64293e87763bb23260cd2a1ce45cb5）；追加 malformed class table、跨 DEX 重复定义负控，最终实际执行完整 test_android_ci_gate.py 34/34、exit0，日志 SHA-256 8c24ff69b961591a7a60bbaebb5e9921bdf91adf8a4a9e887a47ba76f5c87951。七个原模式 marker 正负回归、旧 bootstrap 四 artifact / 严格锁 / 路径 / aggregate 测试均包含在内。测试是有界合成结构和模拟 SDK 输出，不冒称真实 DEX、APK、Android 或 hosted CI。
- 此策略候选必须先独立审查并进入可信 main，才能用其新 profile 验证产品侧独立修复。策略 PR 的现行 loader **仍读取可信旧 base f5d1013 的脚本**，正常远端 CI 只做旧策略 M14 实构建（不能宣称已执行新规则）；需要上述独立测试与交叉审查作为新策略本身的证据。待策略真实合 main 后，按精确新 main/PR20 head/合并树重新核对 19 配置 blob，再一次真实 M567 八模式 + 合同 CI，确认 HC app/test 完整 APK 证据才允许收口。旧 PR20 failed run 保留，未绕过任何门禁；不自动安装/实跑真实设备，不合并日用版本。

## 14. 正式独立 CI 收尾补记（2026-12-29）

上文保留当时预审/失败历史，不再作为此时未合并的结论。实际 PR #21（f5d10138，run 52360423068）5/5、PR #22（2d732ca3，run 52368486007）5/5，均合入主线；PR #20（cae76e5，run 52369714173）11/11 jobs，包含八Android debug app/test APK模式、可信计划/JVM契约/汇总。该run实测 merge tree dc84803c742e7cc7e3190a4a9eeb5de410a1087a 与产品cae76e58754a0efd96514ecf2ce5a293b0126c17相同；归档前main f50aacf25121cc007ac95fa923b6a50aa2444809 仅多PROGRESS.md 7行。Android 独立静态构建门禁已合并并完成本阶段验收，不代表真实设备、实际厂商SDK、跨端同步、签发/发行或桌面CI全绿。
