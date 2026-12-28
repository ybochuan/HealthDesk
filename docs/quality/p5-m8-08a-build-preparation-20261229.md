# M8-08a 合成普通版同签升级对准备（2026-12-29）

**状态：构建准备/真实历史包排除门禁完成；尚无新的同签 v3→v4 APK 对，未进行安装、升级或非空档案保全。** 只增加独立测试/文档工具，不开启正式功能，不改变正式应用版本、权限、生产签名、Gradle 锁、验收 profile 或主线。用户授权合成隔离准备；不动日用版、真机、模拟器或 CI。

## 1. 固定真实源码，而不是把不同历史 CI 签名混用

| 轨 | 固定 base commit | 原 app/build.gradle blob | 原 verification-metadata blob |
|---|---|---|---|
| old / M1–M4 主线 | `2d732ca3e932f6676a501e0c8a59658ba9d59e62` | `7bdabca678f08a72de658618bc20e55dbd690274` | `39497d66f3ecc8bbb44c6bb54791ac42e1fad9de` |
| new / M1–M7 冻结产品 | `cae76e58754a0efd96514ecf2ce5a293b0126c17` | `e1d2fd5cf794fdad53813adb948369a6dc84e172` | `437527ed19fadd5661ad0f4e363d32507d924443` |

实际 GitHub compare 为 ahead，merge-base 正是 old，213 个变更文件；普通源码有 MemberGate、MainActivity、DailyWeight、MemberStore 等真实变更。两初始源码均 `org.healthdesk.preview / versionCode 3 / versionName 0.3-m2 / API36 / arm64-v8a+x86_64`。两端 app、contract lock（分别 `e7dca7b0debbd22a42f23f49a34426e4f4057300`、`836625a126406855ebfb099b434e41c1d727f3eb`）及主 manifest（`87c3f4ca00c18fb1fbe5c99232feb84a1a3e3f17`）同 blob。正式锁均已有经 CI 核验的 Linux AAPT2/三 BOM 条目；旧预验收分支 `4eeb5d2312efd753303dcd3015b2d94e68f0766d` 自身不是旧产品源，缺上述 Linux 元数据，不能用来代替本轮 old。

重点：实际 MemberDatabase.java 两端 blob 都是 `b1a47cc490323cf831f3d0a0392a7e277c5a5aee`，Room **schema version 6 不变**；本轮将来可证明真实新源码对旧合成非空档案的**原位版本替换/保全**，不能宣称跨 schema v6→v7 迁移。现有旧库迁移链另专项。

## 2. 历史两份普通 APK 真实物化、独立否决

正式 PR21 run2 `52360423068` ordinary artifact `18077592268`，正式 PR20 run5 `52369714173` ordinary artifact `18080908745`；本轮重新读实际 ZIP 字节与外层 SHA、ZIP CRC、APK v2 密码学 RSA 签名和分块内容摘要、二进制 manifest、实际 APK SHA、有两 ABI 各三原生库及 ELF PT_LOAD/ZIP16KiB 偏移、权限及 DEX 围栏。run5 正式 CI 构建及 aapt/apksigner/zipalign 已在其独立工作流通过，但本轮云端未运行上述 SDK 工具，独立只读解析非设备证据。两实际件：

| | run2 historical app | run5 historical app |
|---|---|---|
| ZIP bytes | 37,031,885 | 37,100,409 |
| ZIP SHA256 | `354bfd15e55ef45ed80d7754607f17c7e4843e999a8f347a873795551db5e3f4` | `e010d0e1fd28356ee8b1a1eeb8f3c87694d92e87ebb09820b0d2970f18789237` |
| APK SHA256 | `edb8a010b60a7ebffcfdbc9f615108e1eed7631eca55f38004dc522a4656dafd` | `fb3039af3caffdb822988203e9d41cd8a044b0339fc1089553bf8a32a23ec2ce` |
| 证书 SHA256 | `67b0c8ea4b5bf83540d9e5320fb067a92645c0b435ac272d8e4e59a62d8f0e19` | `57d392f6fded279a00dd121fbd4aa146a7b431841ddb7a2288edec391d81e77a` |
| versionCode/name | 3 / 0.3-m2 | 3 / 0.3-m2 |
| 包/双ABI/权限 | ordinary / arm64-v8a+x86_64 / 2 | ordinary / arm64-v8a+x86_64 / 2 |

两实际身份经原 gate 拒绝 `VERSION_NOT_INCREASING`、`SIGNER_MISMATCH_ROTATION_UNSUPPORTED`。实际 run5 `.m5hc` 与普通包的跨包输入还拒绝 `PACKAGE_MISMATCH`；实际 run5 ordinary instrumentation test APK（无 native）输入原 `inspect_zip` 拒绝 `NATIVE_INVENTORY_MISMATCH`，同次真实 app ZIP 库/ABI 检查通过。完整本轮本地只读结果 SHA `7aef636c087790a0869d9a95377c5ab1bfb2da3000bcbe2ba1b077c5e867c84f`；实际错包/无 ABI 错角色负控 JSON SHA `b9cb8ee8da812d8d82548c2859e23c5a2bf4ef2d5fcb09aec64beb1790506b80`；不将历史件重新签名/修改或当作本轮新升级对。

## 3. 一次性本地隔离 build 脚本

新增 `p0/prepare_upgrade_build.py`；原只读审核 `p0/verify_upgrade_pair.py` 从 [4eeb5d2](https://github.com/ybochuan/HealthDesk/commit/4eeb5d2312efd753303dcd3015b2d94e68f0766d) 逐字保留，Git blob `6d1f57e043cf8a498883b9e163cc59c5d3593008`；已有 `apk_candidate_permissions.py` 不改。原 30/30 预门禁不重计。

前提：独立合成工作区、有上述两固定 Git 对象的本地授权仓库；既有真实 JDK17、官方 SDK36 rev2 + Build Tools36.0.0、Gradle8.11.1 官方原始 ZIP（wrapper SHA256 `f397b287023acdba1e9f6fc5ea72d22dd63669d59ed4a289a29b1a76eee151c6`）；已预热的 `caches/modules-2` 文件及解析元数据。**不下载SDK/Gradle或补锁；不从历史APK构建。** 推荐独立离线合成电脑/私有 ASCII 路径，空闲盘需要超过保留余量加构建所需（Windows 30GiB 保留，Linux 5GiB 保留）。脚本退出非零即保留失败日志停止，不降低验证、不删除用户路径或共享缓存。

未来明确授权后，在已经装齐上述工具且具备本地对象的环境中运行（当前未执行成功路径）：

```text
python -B p0/prepare_upgrade_build.py --repo <existing-local-repository> --scratch <new-private-sibling-directory> --sdk <official-existing-SDK> --jdk17 <existing-JDK17-home> --gradle-dist-zip <official-cached-gradle-8.11.1-bin.zip> --modules-cache <existing-gradle-home/caches/modules-2> --confirm-synthetic-build
```

- 精确两 source identity+锁/manifest/Gradle blob，两个独立 fresh Git repo 按固定 SHA 仅从本地对象 fetch，detached checkout，临时 commit 的唯一改动为 `mobile/android/app/build.gradle`。old 留 v3/原 name，new 只改 v4/0.4-m8-synthetic；两临时文件附加相同显式 **Debug-only** 签名和唯一 `:app:assembleDebug` task gate（任何其他task拒绝）。源的正式分支、主线、其他模块和锁均不改、不提交/推送临时 overlay。
- 新生成一份独立合成 RSA/PKCS12（CN=HealthDesk M8 SYNTHETIC ONLY）；密码只在过程环境，不写命令/日志/项目/回执，不导出密钥、不接触真实或系统级 debug/release key。两个APK必须由同一实际证书签名并由官方 apksigner 再验；流程结束随机密码不保留。中断后的另一次 run 是新的构件对/签名，不能混用。
- 新 Gradle 应用缓存/Android user home，复制只读模块缓存而非个人 Gradle properties/代理配置/daemon/init/真实项目，禁继承 ORG_GRADLE 项目开关、JAVA/Gradle注入；禁 SDK/Java 自动获取。官方 Gradle ZIP 实际 SHA核验后隔离解包，真实 Java/Javac与 SDK文件存在/版本检查，实际工具哈希前后一致。固定构建 `--no-daemon --no-build-cache --offline --dependency-verification strict --max-workers 2 -Pkotlin.compiler.execution.strategy=in-process :app:assembleDebug`，无实验标志、release、install、connected 或其他任务。
- 逐份核真实 build exit0、BUILD SUCCESSFUL、原始日志 SHA、独立 overlay 父/树/仅一文件差异/干净索引，复制完整 APK 并回核 SHA。复用原 `validate_source_and_receipt`、`inspect_apk` 真实官方 SDK 签名/包/版本/ABI/ELF/ZIP/备份排除等门禁，最后同签严格版本递增。旧/new app SHA、真实证书、版本、源 commit/tree、完整日志及回执位于专用新目录。
- 仅输出 `BUILT_STATIC_PAIR_REVIEW_REQUIRED` 与 `candidate-unapproved-freeze.json`、`preparation-result.json`；`approved:false`。独立批准者核两个原始 SHA、两个实际 overlay、日志和签名/版本后才保存外部批准的 SHA 运行原 `verify_upgrade_pair.py`，脚本不会自己批准自己；原工具成功也仅表示 `STATIC_PAIR_ELIGIBLE_ONLY`。

## 4. 本轮实证和仍阻塞

新宿主测试 **11/11**，使用两份实际冻结 Gradle 文本的准确 Git blob；真实新临时 Git repo 只改签名/指定版本行，额外文件写入负控拒绝、输入源字节保持；错源/旧目录/未锁 Gradle ZIP/缓存 symlink/注入 environment/错误 task 等拒绝。输入早期 /tmp 不足的 RED、只读 sandbox 中不能创建临时夹具的 RED 没有降门禁，独立允许写的云盘重跑通过。最终日志 SHA `14427fe498fdeb423848050c79443193ff96d4e66edcc813c1dab919ec339909`。已有30/30原工具未重复计数。无完整 SDK36/JDK17/Gradle/cache 的当前云机器只有 JRE21 与固定 public API type stub；真实 CLI 前置测试拒绝 `SDK_TOOL_OR_FILE_MISSING` exit2、scratch不存在；另一错隔离路径实际拒绝 `SCRATCH_NOT_ISOLATED` exit2。没有任何新签名、APK或设备结果，不运行成功构建之类仿真包装。

下一步另经授权：具备真实离线工具后执行一次上述新对 build，独立复核，再按 M8 原 08a/T08 计划在隔离 API36 4K/16K 合成设备建立新的非空 A/B 档案与同一安装实例身份，做合法原位 v3→v4（无卸载、清数据、降级、恢复快照冒充），检查加密库、同UID/firstInstallTime、新 version/证书、用户数据和前置撤权等哨兵。**所有真实构建/签名、独立冻结、原位升级、非空保全、真机、M8 发布仍待验**。M5/M6/M7 实验不同 applicationId，普通轨不代替实验轨，不启 Health Connect 权限、BLE 或真网络。

