# M1–M4 独立整合候选后续纯合同取证（2026-12-28）

本记录只补充先前候选 `3a028883af3fdcb542fd90e47a155d7b21e8b132`、tree `a61adbe3ae08aba4ae6f2f497c1c6d46a2d5fc80` 的云端合成合同实际结果。[原整合记录](p5-m1-m4-main-integration-20261228.md) 中的云端断线/未测状态是原时点事实，保留不覆盖。云端恢复后无产品修改、无 Android SDK/Gradle、设备、真实资料、main、PR #19、工作流触发或日用操作。此证据在独立文档分支发布，不变更 PR #19 被测 HEAD。

## 实际复跑

|项目|真实结果|
|---|---|
|冻结R0 Python oracle|exit0，IANA 2026f；schema、10共存投影、26拒绝批次、18原始JSON+5wire、7序列/30尝试通过|
|M4合成 PKI helper|3/3：expired、once、substitution|
|原生认证界面读取的合成 XML 判断|4/4：禁用槽、系统PIN焦点/启用 readiness、指定slot/app已开、焦点不等于输入就绪；无真实系统凭据/输入|
|M1 HDMB 合成加密合同|2/2；环境恢复后初次缺PyNaCl停在import，固定 PyNaCl1.5.0 安装至专用 Linux 临时目录（cffi2.1.1），无项目依赖变动，复跑通过|
|M1–M4全量纯Kotlin合同|30/30；22份原 Kotlin 主/测试文件、10个 JUnit 测试类；恢复并逐项核对该候选锁定 verification-metadata 的13个 Maven JAR SHA，JDK21 + Kotlin2.0.21 JVM17 + JUnit4.13.2/Jackson2.18.6。首轮29/30，唯一失败 R3CodecTest.desktopGolden 为执行cwd错误导致相对路径找不到 `../../../p1/core/src/ingest_contract/m3.json`；从实际 Gradle `mobile/android/contract` 目录、补齐精确 M3 golden、同一测试jar重跑30/30，无源代码、断言或fixture内容变更。首轮失败不静默抹除。|

全量纯合同复跑命令（在完整新候选 checkout）：

```sh
python -B p0/verify_mobile_contract.py
python -B -m unittest discover -s p0 -p test_m4_enroll.py -v
python -B -m unittest discover -s p0 -p test_android_auth.py -v
python -B p0/verify_hdmb_m0.py
# 使用项目已有严格离线 Gradle/JDK17；下方为正式合同命令，实际独立验证使用上述锁定JVM compiler
(cd mobile/android && ./gradlew --offline --dependency-verification strict :contract:test)
```

注意：这是实际 Linux JVM/纯Python合同，不是完整 Android Gradle/APK、SQLCipher实体/系统许可、真实 M4 双端新构件或远端CI。旧M1/M2/M3/M4原冻验证各自保留，不能由纯合同结果推定新APK实机已过。当前仍先完成 PR #19 单次 CI 及已安排 M6/M7 本机接力；等待独立资源再验普通/M4候选实际构件、真实桌面/Android 专用合成联调；生产真机、真实网络、发布独立。完整规划 Python 尚未恢复全部图文输入，前条236 IPC/50任务/接口匹配静态结果保持。

## 精确测试输入

R0、PKI/auth、Kotlin、HDMB的所有下面输入直接核对候选共享源 Git blob；Kotlin四个原文件末尾无换行，临时复制多一换行时先纠正再全部22/22精确；未修改仓库文件。R3 golden 实际回读与M4和现main相同。

|文件|Git blob SHA1|
|---|---|
| `mobile/android/contract/src/main/kotlin/org/healthdesk/contract/ErrorCatalog.kt` | `fe19f299015a0040b678b56cfe2de96b27835159` |
| `mobile/android/contract/src/main/kotlin/org/healthdesk/contract/Failures.kt` | `85daf4ff87197bf361d89e98a3cb67c7b8a771ab` |
| `mobile/android/contract/src/main/kotlin/org/healthdesk/contract/LeaseArbiter.kt` | `3a45f8d272556f737d41c7eefbf66bf31cae28f4` |
| `mobile/android/contract/src/main/kotlin/org/healthdesk/contract/ManualBatch.kt` | `8ff1069e282ae962c65a5587d4691d0ed1b486eb` |
| `mobile/android/contract/src/main/kotlin/org/healthdesk/contract/OneShotConsent.kt` | `2224ae7c426e0c69fb2694245b25834ce6095379` |
| `mobile/android/contract/src/main/kotlin/org/healthdesk/contract/PairRecoveryWindow.kt` | `b7b4b2e8808a1c466be46f38504560f0a0fe3bee` |
| `mobile/android/contract/src/main/kotlin/org/healthdesk/contract/Panes.kt` | `eea9fc6e3f93bda7c37503d6cf75d06f89a236b8` |
| `mobile/android/contract/src/main/kotlin/org/healthdesk/contract/R3Codec.kt` | `7e3ab5474ce2d7214288adf313d4650acfc018d3` |
| `mobile/android/contract/src/main/kotlin/org/healthdesk/contract/R3Json.kt` | `17f4412c1958c4f8bd15dff665bc4b7697bee1e6` |
| `mobile/android/contract/src/main/kotlin/org/healthdesk/contract/Regions.kt` | `cff52ea6d522b6e82252f84a25ed1e0a18c36990` |
| `mobile/android/contract/src/main/kotlin/org/healthdesk/contract/Scope.kt` | `c8e175cefe4e94f62d73f210fb4ed8c30bf12293` |
| `mobile/android/contract/src/main/kotlin/org/healthdesk/contract/Weight.kt` | `3f971719746dde1ac565666ffec98e896cea3e65` |
| `mobile/android/contract/src/test/kotlin/org/healthdesk/contract/ConsentTest.kt` | `daf8f43a08f3264cb2bb1b213b91070270b68dc7` |
| `mobile/android/contract/src/test/kotlin/org/healthdesk/contract/FailureTest.kt` | `c415c17cd36f3c0ae0263b9f41d099b032c3e0d9` |
| `mobile/android/contract/src/test/kotlin/org/healthdesk/contract/LeaseTest.kt` | `39cc37b2deec1ce53700ceac8dab7326404fec73` |
| `mobile/android/contract/src/test/kotlin/org/healthdesk/contract/PairRecoveryTest.kt` | `bfef29983803ce5f14fbbaa810180b81d3c47ce5` |
| `mobile/android/contract/src/test/kotlin/org/healthdesk/contract/PanesTest.kt` | `6084e1cd273407e355b427718a9d927cc9c935cc` |
| `mobile/android/contract/src/test/kotlin/org/healthdesk/contract/R3CodecTest.kt` | `b647710136ca5323a3be74cc630cc8f1e23eed92` |
| `mobile/android/contract/src/test/kotlin/org/healthdesk/contract/RegionsTest.kt` | `16436996bf7b30cb1889981c6ac247972bc493f7` |
| `mobile/android/contract/src/test/kotlin/org/healthdesk/contract/ScopeTest.kt` | `1b74993e8a4a22715eff4d5d8e160737433366b9` |
| `mobile/android/contract/src/test/kotlin/org/healthdesk/contract/SharedVectorsTest.kt` | `99cfdf83fbc53e31b33a843af810ffd8e63acf4f` |
| `mobile/android/contract/src/test/kotlin/org/healthdesk/contract/WeightTest.kt` | `8184bf20388acf30a65af560c43a74ccb091c8fe` |
| `p0/verify_mobile_contract.py` | `b3190af5ef35592c2341c137f654dc4f355b5d35` |
| `p0/m4_enroll.py` | `84ce8efbde19655ac2476f107eff02cdf368da48` |
| `p0/test_m4_enroll.py` | `09e65dd3d8371c87c726bbcfb2bee664bac0de46` |
| `p0/test_android_auth.py` | `8886077519451f215f6f2cd2424faa911a55328b` |
| `p0/verify_android_auth.py` | `6629559a173f551061d29cf39d6e8ba5cf5c3cdc` |
| `p0/verify_hdmb_m0.py` | `b4a9054964318c4aa95d00596071f0a6bfaefcc3` |
| `p0/fixtures/mobile-ingest-r0/batch.schema.json` | `6bce316a1600508a7b586d0a099bd542eb53ce9c` |
| `p0/fixtures/mobile-ingest-r0/golden.json` | `732228d33493815de40c9112391ab5bccb0013a1` |
| `p0/fixtures/mobile-ingest-r0/scenarios.json` | `78d7d239933ddb48e37f2c9bc4185019ec700fb5` |
| `p0/fixtures/mobile-ingest-r0/raw-cases.json` | `93b740de871721b184d75d0b6403ac9d49a90923` |
| `p1/core/src/ingest_contract/m3.json` | `1caa333675bee44106eca6df18c139752120af94` |
