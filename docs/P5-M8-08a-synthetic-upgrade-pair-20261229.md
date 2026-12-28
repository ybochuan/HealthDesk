# M8-08a · 同包、同签名、严格递增升级对预门禁（2026-12-29）

**状态：只读选包工具与合成负控已通过；没有有效的真实旧/新APK升级对，08a/T08正式门禁仍未通过。** 本次只增加 `p0/verify_upgrade_pair.py`、`p0/test_upgrade_pair.py` 和此文档。未生成签名、未构建APK、未安装、未开展自动更新、未调用ADB/AVD或真实手机、未接触真实健康档案、未开生产功能/CI。

## 1. 证据与选包裁决

- 静态基线：`484cd1a76ae3a538e5176040c5e7fe0d07e8090a` tree `c9f7cca70ef34ef491bc701c4f8cf7024c5552b4`；原始 `docs/quality/p5-m8-preflight-apk-evidence-20261228.json` 的 SHA256 `d1003f3026eef6edb292def7ded9aa7ce1123f91d212e6ed928941cd2464530e`、Git blob `cc7ea6988a1ddbf8c4b3a46157b3fff29b8cf559` 保持。9个真实已检查的历史 Debug app + 1个80098普通包缺失；所有实际件的versionCode均3。
- 实际产品 `80098c9371e8cc95da138b5524d90f2cf74ca9e0` 与远端最终合成初始 `87c34938389abf10dc8d9d846d75722a2c343a1b` 的 build.gradle blob `6672f8224cf8a4e9f0b04e46099b92a039fde6ee` 相同：compileSdk/minSdk/targetSdk=36，versionCode=3/versionName=0.3-m2，arm64-v8a+x86_64，实验互斥、实验仅Debug、包名后缀隔离。
- 主manifest blob `87c3f4ca00c18fb1fbe5c99232feb84a1a3e3f17`；backup规则 blob `3e88e57ac9a2871a1b121cb3837b4cc26bce7062`；extraction规则 blob `60bc9b63b3325932e0b80bff57178c07b14f3f49`，显式排除9域及云备份、设备迁移两路径。不是非空档案恢复功能。
- 原矩阵9个正常读回APK，两两有向不同件共72对：72同版本不递增、60不同package，全部不能当升级对；4个ordinary同包却各用不同证书。云端仅重新分析原封存证据，不重新读实际二进制。
- 另已有M5最终实际 b860 app SHA `615b07d02764ac61e08b069580b7be5a7777d1d1b78e53b50bf61039d2ae261f`，签名 `383e6028f52b970ba0308c3377861bf816a30cc01b96a093f510a7a2fc6b02f4`；与最终本机test-only 04839a3 的 test SHA `b295465de26cc9bda3bc0e779a75716afc16bd3e74cafbd72ddd1a26485b90d2` 是 **app↔instrumentation** 配对，不是old↔new app。04839本机源/证据未上传；本轮未访问本机。0.3-m2这一轨道依旧没有新v4同签应用。不得把测试APK、writer、其他实验包、任意旧签名或重新打包件当升级源。
- p0原正式权限审计 helper `apk_candidate_permissions.py` blob `953f93dcd1eef364adb8be9d451d9106c92217f9` 原样复用；原白名单/原生装包门禁均不变。

## 2. 选定一条合成离线轨道，先冻结后验收

建议首先选 ordinary（M1/M2离线业务）；其他五类M4/M5/M6/M7实验分别独立，不跨包覆盖、不可据此开启网络/SDK/BLE。首次实验的 `ordinary` versionCode 3→4 可在后续明确授权后由两份独立冻结工作树产生；选择经过审查的旧源码与真正拟升级源。若新源码仅增加版本号，只能证明版本替换与原数据保留，不证明跨schema迁移。若不能从当前归档找回旧签名身份，不能重签旧历史APK后称它是已安装的旧版；可另外用两份冻结源码和同一个**专用合成Debug签名**建立从零开始的实验升级对，严格标为新实验轨道。均不得使用日用/发布签名，不能向仓库提交密钥。

旧/新完整APK由专用test workspace严格离线构建，固定依赖和工具版本，原构建不允许改权限、注入签名或改applicationId；专门登记commit/tree、apk_sha256、证书SHA256、versionCode、versionName、build日志哈希和真实构建exit0。独立冻结人核验这些事实之后批准冻结清单的**外部保存SHA256**。该SHA不要在验收时根据任意输入文件临时生成；冻结清单、构建回执和日志只是受控构建过程的证据绑定，不是可信第三方签名/可复现来源证明。持有设备前后证明与发布链另行门禁。任何缺失/歧义/不匹配都拒绝，不以历史文案代替真实文件。

签名范围：工具当前只允许同一单一签名证书且真实APK密码学验签通过，未实现签名旋转。官方有APK v3/v3.1 proof-of-rotation机制；如未来真实合法旋转，必须独立实现和审核新APK内可验证的有向历史、旧实际签名、API36 签名线及 installed-data capability；新旧证书不同、只有外部字符串/证书列表/未验证lineage或即使声称合法但无经检验能力的证明，这个版本一律拒绝。不得绕过签名检查。

## 3. 工具入口（未来仅对已授权的独立合成件实际执行）

Python >=3.11，复用已有可信 SDK Build Tools 36.0.0 的 aapt(Windows为aapt.exe)、zipalign、lib/apksigner.jar（通过显式可信 java.exe 运行，不调用bat或shell）；需要 Git。工具完全只读，不下载工具、不构建/写APK、不调用设备、不接受外部伪aapt transcript。使用工作树根和已确认绝对路径，工具与APK不可有并发改写。命令参数概形：

```text
python p0/verify_upgrade_pair.py --freeze <approved-freeze.json> --freeze-sha256 <在独立审批记录保存的SHA256> --sdk-build-tools <actual-sdk/build-tools/36.0.0> --java <actual-java-executable> --old-apk <old-app.apk> --old-source <old-clean-git-root> --old-receipt <old-build-receipt.json> --old-build-log <old-full-build.log> --new-apk <new-app.apk> --new-source <new-clean-git-root> --new-receipt <new-build-receipt.json> --new-build-log <new-full-build.log>
```

freeze JSON严格字段（下列占位符全部**不能**通过检查，必须来自真实受控构建）：

```json
{
  "schema": "hd-m8-08a-pair-v1",
  "scope": "synthetic-debug-only",
  "track": "ordinary",
  "old": {
    "package": "org.healthdesk.preview",
    "version_code": 3,
    "version_name": "0.3-m2",
    "apk_sha256": "<actual 64 lower-hex>",
    "signer_sha256": "<actual 64 lower-hex>",
    "source_commit": "<actual 40 lower-hex>",
    "source_tree": "<actual 40 lower-hex>",
    "build_receipt_sha256": "<actual 64 lower-hex>"
  },
  "new": {
    "package": "org.healthdesk.preview",
    "version_code": 4,
    "version_name": "<actual frozen name>",
    "apk_sha256": "<actual 64 lower-hex>",
    "signer_sha256": "<same verified 64 lower-hex>",
    "source_commit": "<distinct actual 40 lower-hex>",
    "source_tree": "<distinct actual 40 lower-hex>",
    "build_receipt_sha256": "<actual 64 lower-hex>"
  }
}
```

每个build receipt对应自己的 old/new 记录，移除 `build_receipt_sha256` 并加入且仅加入：`schema: "hd-m8-debug-build-v1"`、`track`、`build_log_sha256`、`exit_code: 0`、`argv`（真实参数数组，含 `--offline --dependency-verification strict :app:assembleDebug`）。普通包无实验-P；M4/M5/M6/M7实验仅允许对应原模式参数；M7明确双属性；可选现有固定编译器属性 -Pkotlin.compiler.execution.strategy=in-process。重复strict/改lenient、注入init/build/settings脚本参数拒绝。日志必须真实含BUILD SUCCESSFUL，不允许BUILD FAILED。另选实验要显式更改 track 和准确同包；readiness/test APK/split/AAB/release不进入本工具。

工具检查：
1. freeze 和build receipt的SHA256、无重复JSON key、字段类型；两份实际干净Git HEAD/tree 和隐藏索引、源码Gradle包名及版本/API36、实际完整日志摘要、严格离线构建参数。没有被核验的发行源证据就拒绝。
2. 真实APK SHA256两前后不变，不接受同一APK；ZIP应是完整base app，签名官方 `apksigner verify --verbose --print-certs --min-sdk-version 36 --max-sdk-version 36 -Werr`；仅一个实际签名证书、非模糊输出、至少现代签名方案，旧新证书一致；验证严格递增long version的当前32位范围，versionCodeMajor/split/instrumentation直接拒绝。
3. 真实aapt badging/permissions/xmltree：精准同包/两源码及回执版本、固定API36、对应原白名单权限集合，旧新权限不变；既有 helper 再独立回读同一APK。普通/M5合成/M6/M7仅生物认证及自包AndroidX声明；M4原三网络权限、M5HC原三只读健康权限；不新增权限。
4. allowBackup=false、cleartext=false、debuggable=true，无自定义backupAgent。检查实际manifest引用的备份资源ID，经真实资源表所列**每个配置**及默认资源回读对应编译XML，full-backup-content及cloud-backup/device-transfer均严格9域全部排除（含device-protected域），不准include或局部排除。不能凭资源存在/源码名/单个配置推断。
5. ZIP本地头、arm64与x86_64各准确三原生SO机器类型、PT_LOAD至少16384且实际offset同余、存储不压缩和16K对齐，真实zipalign -c -P 16 4。静态16KB不代替实体运行。
6. 再次核验两源码/回执与APK摘要，记录实际工具哈希；退出0只输出 `STATIC_PAIR_ELIGIBLE_ONLY`。任何被拒绝返回2；未知格式停止而不降低要求。仅设备验收人可另行批准后执行后续步骤。

官方依据：[Android apksigner验签及签名旋转](https://developer.android.com/tools/apksigner)、[Android备份与D2D迁移规则](https://developer.android.com/identity/data/autobackup)、[AOSP ResTable实际资源值输出](https://android.googlesource.com/platform/frameworks/base/+/master/libs/androidfw/ResourceTypes.cpp)（资源描述和解码字符串是连续两行，不是假定同一行；以该源码形状作合成解析负控）。

## 4. 真正原位升级的后续专项（尚未运行）

独立准备新冷API36官方合成AVD，不使用物理手机；4K/16K分别固定身份/页/两compat属性、独立目录、离线无外网。老App确切签名版本/首次安装时间/UID/Android用户/包名/数据根身份先封存，合成A/B两个成员及M6非空档案专项的受支持哨兵摘要先读回。初始真实权限和生产网络一律禁用。前置工具非绿不安装。新件只能在同一合成设备原位替换（正常Android package installer的保留数据升级），绝不删除/清空/卸载/重装、绝不降级开关或恢复旧快照冒充结果。

| 阶段 | 证据要求 |
|---|---|
| 旧版 | 同包/同签名/版本3实际安装，UID、firstInstallTime、非空哨兵和旧schema已读回 |
| 升级前 | 静态pair门禁绿、原文件SHA/实际已装旧件身份匹配、档案备份保护已独立证明 |
| 原位 v4 | 安装返回成功、同UID同firstInstallTime、新versionCode/签名、lastUpdateTime变化；新进程真实打开旧库并验证迁移链，对照旧哨兵成员/修订/撤权/待审等；不能用新建空库“通过” |
| 失败、错签/错包/非递增 | 预门禁禁止请求；如另有获准合成Android OS拒绝验证，单独负控且旧数据完整，不将同版本可能可重新安装等同于正式升级 |
| 回退 | 停止使用新版本；不以降级旧二进制直接读新迁移库；只走已验合成档案保全和支持的版本/恢复路径。失密钥、低空间/中断、恢复语义失败时 fail-closed 保全原数据。 |

M6/T08非空档案团队负责**业务数据内容和恢复**的真实断言，此处只传 `old/new冻结身份及APK摘要 → 同安装实例见证 → 受支持非空哨兵摘要 before/after`。不定义第二套档案格式，不声称加密存储或同步数据恢复已通过。没有其真实非空保全证据或原位证据，08a/T08继续BLOCKED。

## 5. 本轮云端实测

`python -B -m unittest discover -s p0 -p test_upgrade_pair.py -v`：30/30，含独立合成正/负控、真实历史9件元数据72对拒绝、空/错回执/改源/隐藏索引、实际字节摘要不等时在SDK调用前拒绝；原AOSP资源表双行解析因先前单行假设产生RED，修为实际双行格式后通过。源/回执测试使用临时合成Git工作树与虚拟文本，不是实际Android构建日志；ZIP/ELF测试使用不可安装的虚拟ZIP/头部，不产生APP或签名。云端无SDK36可执行工具及两件冻结APK，因此**没有跑CLI的实际APK成功路径**，其输出契约和真实工具格式仍待实际只读验收。历史矩阵未改变。所保留的是工具/计划的预验收，不是08a产品升级结项。
