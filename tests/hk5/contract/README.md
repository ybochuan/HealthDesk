# HK5 第三批 · 双端离线契约复核

源 `fd954ef67ea6f77b249e58832ee8dc6d24d9c14d`，父 `6753e8ee7c27da2007af6643849773af585be839`。独立分支 `candidate/hk5-dual-platform-contract-20261230`。仅本目录 README.md、trace.tsv、test_vectors.py 和 Verify.java。以下决策约束未来 V2 接入。当前两个原生入口均未接入，独立锚与新授权协议未选定，受管 V2 默认停用。HK4 未审核 154 篇无输入。

## 现状与各端边界

| 核对点 | Windows 桌面 | Android 16 独立 HK3 |
| --- | --- | --- |
| 现有入口 | p1/core/src/main.rs:2105–2117 注册 V1 ReferenceState 和四个更新命令，目录 medical-reference-updates。medical_reference_update.rs:146–189、198–216、238–265、307–365、413–458、530–545 分别处理验签、SQLite、初装判定、高水位、安装与回退。空目录可返回内置包。 | mobile/hk3/build.gradle:9–14 为独立 org.healthdesk.hk3，三个 SDK 值 36。src/main/AndroidManifest.xml 关闭备份和明文，未声明网络权限。以下 Kotlin 路径相对 src/main/kotlin/org/healthdesk/hk3。 |
| 当前读者 | p1/core/src/medical_reference_commands.rs:32–85 以 generation 拦截更新期间的过时分析和查询结果。V1 内置包、healthdesk-medref 域、公钥、撤回与命令不迁给 V2。 | Catalog.kt:26–50 限长并锁定 assets 摘要，缓存临时文件只读打开，核对 SQLite 和内层清单。Policy.kt 两包都为版本 1，单包撤回可手动选 BASE，版本撤回同时封锁两包。ReaderActivity.kt:28–44、78–82、101–130 的 hk3-pack 偏好缺失默认 initial，generation 丢弃迟到结果。这些本地测试回执不能授权更新。 |
| 本机保护 | p1/core/src/network_policy/windows_credentials.rs:83–94、158–163 使用 CRED_TYPE_GENERIC 与 CRED_PERSIST_LOCAL_MACHINE 保存网络凭据，禁止借用。 | mobile/android/app/src/main/kotlin/org/healthdesk/preview/MemberStore.kt:165–184 在另一应用使用 AndroidKeyStore AES 和 30 秒设备凭据。HK3 不共享别名、进程、数据库或授权。 |
| 拟议独立存储 | 单独 V2 应用私有目录、SQLite 单写者和不可变包，排除业务备份。Rust 持有根、锁与状态，Tauri 仅接收确认和预期版本，拒绝外部路径、URL、公钥。 | 独立应用 noBackupFilesDir 下的 V2 账本与构件，明确排除云备份和设备迁移，缓存仅作可丢弃副本。原生层持有状态，Activity 重建及重新前台先复核，禁止用 Intent、偏好或缓存恢复授权。 |

微软将 [CredWriteW](https://learn.microsoft.com/en-us/windows/win32/api/wincred/nf-wincred-credwritew) 和 [CryptProtectData](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata) 的最低桌面客户端列为 XP。前者允许更新原记录，后者通常绑定用户与电脑并提供完整性校验，均无法单独证明当前记录最新。DPAPI 仅为备选保护手段。[GetTickCount64](https://learn.microsoft.com/en-us/windows/win32/api/sysinfoapi/nf-sysinfoapi-gettickcount64) 计本次启动后的时长。

Android [Signature](https://developer.android.com/reference/java/security/Signature) 列出 Ed25519 从 API 33 可用，仍需在 API 36 验证实际 provider 和密钥导入。[Keystore](https://developer.android.com/privacy-and-security/keystore) 硬件保护取决于设备与算法组合，需检查安全级别。[KeyMint 的回滚保护](https://source.android.com/docs/security/features/keystore/implementer-ref) 涉及已删密钥不可再用，不能推断应用有可用的单调账本计数器。[Auto Backup](https://developer.android.com/identity/data/autobackup) 排除 noBackupFilesDir，部分厂商在 allowBackup=false 时仍可能执行设备迁移。[SystemClock](https://developer.android.com/reference/android/os/SystemClock) 区分可调整的墙钟与自启动经过时间。两端均不得仅凭加密、文件时间、验证凭据时间或启动内计时放行。

## 共同输入与判定顺序

1. 测试固定 Ed25519 公钥由一次性合成密钥导出。Python 固定原始 32 字节，Java 固定相同公钥的 SPKI。私钥不落库，禁止用于产品。信封严格为 payload、signature 两个标准 Base64 字段，最多 64 KiB，验原始 payload 字节的 64 字节签名，随后 UTF-8 JSON 拒重复、未知、错型字段。身份为原文 SHA-256。禁止从清单选根或将 V1 误投。
2. 以 ../governance.py 的 DOMAIN、FIELDS、verify 为准。format=2、channel=hk5-test、family=healthdesk.hk.local、profile=synthetic、schema_version=minimum_reader=2。sequence、version、pack_sequence 为正 u32，Kotlin 用 Long 严格检查，包内 sequence 等于 pack_sequence，此样本也等于 version。issued、expires 为非负 i64 秒，可信接收时间允许最多提前 300 秒，期限正且最多 31 天，过期边界拒绝。summary_zh/en 各限 1024 UTF-8 字节并按原规则过滤。revoked 最多 2048 个正 u32。size 为 1 至 16 MiB 的字节数，sha256 为 64 位小写十六进制。先锁精确字节再解析 SQLite，application_id=0x48444B32、user_version=2，内外元数据相符。仅固定重建包。不同工具链重建不符即拒绝。
3. 同域序号只能增加或同序同身份重试。不得降低最高版本，同版不得改变摘要。刷新清单可增加序号并保持包不变。撤回按版本永久取并集，包括内置版。拒绝的错域、错签、过期、不兼容清单不得写入。兼容旧读者的撤回清单必须先可送达，无法证明覆盖时停读，不能从未知格式提取局部撤回。此项为发布门禁。
4. 未来两端分别实现 prepare → remember → publish → read / rollback。绑定独立安装代次、包域、固定根、高水位、原文摘要、累计撤回、活动及前版、账本尾摘要。先持久暂停读取，再验签记账。有效撤回先于下载生效，安装失败也保留。包落盘同步并复核后，事务重查预期状态、切换活动引用。仅允许用户确认退至已验、完整、兼容、未撤回的较早前版或基础包，高水位不变。所有变更包括回退都需独立见证新状态。清空旧视图，提交前、读出前及异步展示前重查代次。程序之间只共享契约和公开向量。
5. 独立见证接口须能在本机快照域之外确认安装代次和最新状态，并按预期旧值推进。变更前预留不可读状态，待本地提交与见证确认一致才开放。任一步中断或两者顺序不明即封锁。禁止从待验证副本自己签发见证。完整恢复要重新取得独立可信的最新下限、累积撤回和新代次，再显式授权并复核。无法证明新鲜性就保持停用。具体锚、原子协调、轮换、失效和恢复权限另审。

## 用户可见决策（拟议）

| 场景 | V2 处理与提示 |
| --- | --- |
| 首装、重装、清数据、换机、迁移或备份恢复 | 不从空目录推断首次安装，不复制旧授权。提示“需要重新确认知识库版本和授权”。V1 保持原行为。 |
| 见证缺失、根或代次不符、重复账本、回滚、密钥失效、操作未决 | 停读并拒绝安装和回退。提示“无法确认最新安全状态，知识库已暂停”。不删库自愈。 |
| 时间不可信、时钟回拨或重启后失去时间依据 | 拒绝新清单和依赖时限的读取。提示“无法核实有效期，请重新验证”。不以修改系统时间解除。 |
| 离线 | 只有独立见证仍有效且可验证、包完整未撤回、可信离线期限未过才允许读，并显示最后核验时间及“离线期间可能有新撤回”。尚无批准的离线期限或见证时停读。 |
| 签名或兼容性不符、包损坏、空间不足 | 提示“更新未启用”。仅在旧状态仍获独立确认时保留原包，撤回优先。 |
| 当前版撤回 | 立即停读，提示“当前版本已撤回”。仅列合格的手动回退目标，否则提示“暂无可用版本”。 |

## 可复跑证据

trace.tsv 的 SHA-256 为 `857b981c020645fec060f3e2e9ef93772d70eb93c329a0e5f1b4c60cde72dd06`。按行连续执行，固定 now=1200，pack 对应 ../governance.py 的 PACKS，0 为空包。valid 只表示签名，result 为安装决策，state 依次为序号、最高版本、撤回集合、活动版本，read_sha256 为读回摘要，短横线表示禁读。deny 可能已经提交撤回。两个 Python 模型逐行比较完整 State 和读回字节，JVM 只复核签名。

首次缺 trace.tsv，Python 1/2，退出 1。补齐后 2/2。另测整目录副本，原阶段二模型在旧副本仍读出 v2，要求禁读的单测 0/1 退出 1。保留此反例。test_vectors.py 的 Expected 只由测试进程在已知正确的独立现场取样，checked_read 在同一事务对照代次、域、状态与尾摘要。旧副本、旧预期、缺失或错代次均拒绝。该预期随测试进程消失，未解决平台持久锚问题。

| 仓库根目录命令 | 结果 | 退出 |
| --- | --- | --- |
| `python -B -m unittest discover -s tests/hk5/contract` | 3/3，含连续 15 行与快照反例 | 0 |
| `cd tests/hk5/contract && java Verify.java` | OpenJDK 21.0.13 源码模式 15/15，13 个签名有效、2 个无效 | 0 |
| `python -B -m unittest discover -s tests/hk5/persistent` | 19/19 | 0 |
| `python -B -m unittest discover -s tests/hk5` | 11/11 | 0 |
| `python -B -m unittest discover -s p1/core/medical-reference` | 17/17 | 0 |
| `python -B p1/core/medical-reference/build.py --check` | 1/1，33 指标、34 来源 | 0 |
| `cd p1/web && node --test hk2/catalog.test.mjs tests/medical-reference-view.test.mjs` | 8/8 | 0 |

云 Linux 无 cargo、rustc、kotlinc、javac 命令、adb、sdkmanager，java 自带 jdk.compiler 模块。未运行 Rust/Tauri、Kotlin 或 Android 原生测试。下一步单独评审独立见证与恢复协议，在获准工具链上用同一向量核验两端严格解析、验签、撤回与重启，再测真实备份迁移、时钟变化、存储故障、断电和设备差异。未开生产渠道、自动下载、权限或发行。
