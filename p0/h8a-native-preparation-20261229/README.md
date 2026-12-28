# H8-A / F1第一步 · 原生只读证据合成验收准备（2026-12-29）

冻结宿主产品 `cae76e58754a0efd96514ecf2ce5a293b0126c17` / tree `dc84803c742e7cc7e3190a4a9eeb5de410a1087a`，PR20新合主线真实run5 52369714173为原产品APK静态构建证据，不能传递到此测试overlay。[A F0 712ebd](https://github.com/ybochuan/HealthDesk/blob/712ebd356abed5b968693f20bc564396c4a729f1/mobile/health-source/native-f0/README.md)，[D3 ec10bad单HC g合成](https://github.com/ybochuan/HealthDesk/blob/ec10badc3c3365364ad4903b13ca97304094f5a9/docs/quality/od1-h9a-f0-20261229/canonical-f0/hc-weight-f0/README.md)，[A/D3终审423a164](https://github.com/ybochuan/HealthDesk/blob/423a1648517cf81f2d03a0ad29367082d3d87a87/docs/quality/p5-h8-od1-d3-final-review-20261229/README.md) 保留原验证边界。当前main仅docs新增不改变此产品冻结。先前已独立核真实 Gradle blob e1d2fd5cf794fdad53813adb948369a6dc84e172 与可信19配置/lock一致；本候选不触Gradle。34精确源Git blobs见source-map.tsv。

**这是已完成的原生合成验收准备，不是F1原生运行通过或产品开发接线。** 不变更原App树、Gradle/profile、ABI、权限、UI、SDK、schema、原测试、R0、OD1、主线、正式CI、真实资料。没有调用Health Connect、生产数据或真实设备，不复制第二账本。原A mapper与SourceMoment源码仅通过stage脚本从原Git对象生成两个临时AndroidTest快照，不在永久App树提交副本。新增两个源码模板同样仅独立p0，正式共享模块化接入另审Gradle和权限。

## 安全边界与实际代码入口

- 原HcPlatform.readFreshWithFact已在真实前台SDK scan、当前member/owner+权限验证后同步派发HcLocalFact；云端没有任何真实SDK权限或安全的真实原raw读入口，**不调用该平台入口**。新测试只走其已有内部真实路径：当前合成成员DB `HcLedger.currentSdkHead`（真实SQL选择、原source space/android.hc.v1/kind、origin/id/cursor serial、原review/seen/墓碑门）→真实 `decodeSdkHead` →真实 `withVerifiedSdkFact` + 712ebd原 `withCurrentSourceEvidence`，在同步callback消费，不返回/缓存到锁后，不新增读取原历史的API。不把native summary冒充full raw、stages、sourceSavedUtc、可比较源版、真实SDK认证或完整D3 fact/receipt/发送。
- 测试仅能使用新独占合成AVD `HDH8Current4K`（API36、ranchu、x86_64、sdk_gphone64_x86_64、实际4KB）及 `HDH8Current16K`（同API、sdk_gphone16k_x86_64、实际16KB）。普通 app UID固定 `getprop ro.boot.qemu.avd_name`，严格原字节+单LF/有界/2秒/exit0，不使用UiAutomation、shell或猜测，不放宽成任意模拟器/用户手机，旧M5夹具名称拒绝。必须 `org.healthdesk.preview.m5hc` 目标package且三项HC READ权限均被拒，测试前和每次合成验证均检查，无授权/撤权系统动作。将来现场host另实证两compat属性禁用（16KB）、官方image和精确serial/签名，不在测试里改系统属性。
- 通过上述guard后，每个测试用新随机space、独立 `noBackupFilesDir/h8-native-<space>`（必须不存在）、32字节随机测试key、原 `System.loadLibrary("sqlcipher")` 及 `MemberStore.attach(...,create=true,Slot.A)`。真实Room/SQLCipher用例只在未来隔离运行时才执行，原测试数据保留于一次性guest内，不重用已有用户或任何旧夹具路径。只向已准合成库构造并写原native格式的合成记录；合成LeaseArbiter + ExperimentLease、合成grant开关是夹具，不是生产Android授权/真实MemberGate用户登录。内层 `currentSdkHead`/外层 `withVerifiedSdkFact`、额外mapper末端checkScope/live均复用原实现；真实SDK读取权限一直没有。所有失败断言要求准确合成异常，不把SQLCipher/链接/无关失败伪装成安全拒绝。
- 原HC source/metadata/raw在既有唯一HcLedger权威，直接使用原HcWeight/HcSleep/HcPage/原JSON sidecar形状及SDK tombstone、segment index，未造第二转换器。实际观察点/source version/g raw文字/offset保原，不补原IANA、不合并0/no-record/gap/source-incomplete、不把NotCurrent解释为删除；源真实时钟表达取原SourceMoment与原域约束交集，D3有限合成非原SDK decoder。旧原始资料、source cursor及旧域门保留。

## 待实际原生验证（8个测试，每页同样8个）

| 合成方法 | 原生待验证 |
|---|---|
| actualCurrentWeightPreservesOriginalIdentityGramAndClock | 真实SELECT→callback一次，仅原identity/client/revision/g文字、UTC与原offset/未知IANA；双probe、游标/有效头不因观察而修改，同scope错issuer不产生值。 |
| actualRevisionCursorAndSdkTombstoneRemainAuthoritative | 原生v3 head、旧serial前置拒、ID-only真实源墓碑及后来的高版不能复活；此处NotCurrent仍是中性状态，非可外发tombstone。 |
| actualSelectedRowNeverEscapesChangedCurrentCursor | 选中旧事实后，第二刷新前在同合成源提交真实新cursor/头；原fence+mapper拒过时选择、零旧consumer，新当前头独立可查。 |
| admittedNativeOffsetOutsideEvidenceRangeStaysReview | 原native允许+15h，真实decoder所选后SourceMomentV1仍拒进入共同值；原始offset不被裁剪、修复或补IANA。 |
| actualCurrentRowNeverEscapesSecondSyntheticGrantCheck | 读原SELECT后第二合成probe失权，严格零消费，游标不变。 |
| actualCurrentRowNeverEscapesRevokedSyntheticLease | 在真实内层读完成后撤销原合成lease，内外fence拒，零旧值。不是实际用户撤销OS授权。 |
| nativeSleepRetainsEndpointEvidenceNotInventedStagesOrZone | 真实合成Sleep head，UTC_ONLY开始、OFFSET_ONLY结束恰等半开尾界，保留原时间，不造stage/原IANA/当地日归属。 |
| actualStepIndexDistinguishesAggregateGapAndNoRecordWithoutCount | 真实segment索引裁剪（不留raw）、HcPage合成official aggregate形状、HcLedger缺失查询，删除segment后no-record与原source-incomplete区分；原合成count0不是有效数值。 |

当前所有8个原生方法仅用真实源码/API类型**实际分开Kotlin friend编译**，尚未运行任何方法于4KB/16KB Android。未来每页独立8/8才可记录本项native合成验证，不将两页的同一方法视为16类不同业务；实际SDK真实权限、真实MemberGate前台生命周期、真实完整raw获取、原保存时间证据、非空T08/跨端同步仍独立后置。

## 已获得实际证据（云端离线）

- 34个source map实际Git blob，12个A原锁JAR SHA，固定AOSP API36 public types stub SHA `738e68485655e955b2703adfdd838f27b62a2f5fc4f95b2ad1be82ca3d7a9f46`。实际AAR在主线verification metadata锁中（HC connect-client1.1.0 ce1601af0ef671ec6a76b0f29d2af22acc578e408c7107d08ea23067d3822593、Room2.6.1 69624fd7add6ce5bfcc12362cd427341d2910e277ed5a6fcc46132a4899114d0、SQLite2.4.0 bb7fa113112f7e4857496e222e3051d73a910add74bf40761e1bdae55b0216af、AndroidX monitor1.7.2 868cc120d10d024b886fa157e1e1eaee0e6a8e5d55e7f765ef41d8fc0fea775b）。前3件和API stub复用已校验公开件，monitor从官方HTTPS Google Maven取且真实匹配原锁；包含实际InstrumentationRegistry类型，不用自行假造Android SDK接口。A的12锁JAR清单自身SHA bda6e6561775802d877d80f25b38090e7dd88f202e536cbfbba9e1a305fde2cb，不安装或下载于复跑脚本。
- 实际 stage overlay生成精确4个源码（原mapper和SourceMoment原字节+两个新模板），再次实际检查copy，以及已有输出拒、输入Git blob篡改拒。独立actual overlay manifest SHA256 `0509be020656d7edf0c977ae0c2e4b29f166b657936b41152dcb5ae0d5810d29`（evidence/overlay.json）。不写入正式checkout。
- 纯guard TDD：原测试对inert false实现实际3/4 RED，唯一失败正向合法guest，日志 `4be5a07cb37d0477493fb63cf08ae3776957ef9b337f0fe5e14eee744f359db2`；新实现4/4。最终锁定检查实际再次RED→GREEN，当前原19 HcCurrentFact/HcFactFence/HcSdkEvidence JVM + 新guard4 = **23/23**；实际原SQLite探针 **5/5 + 12/12**（标准SQLite合成，不是Room）。
- 实际JDK21.0.13.1/Kotlin2.0.21/JVM17，当前冻结真实HC/ledger/共享DTO编译到 app-type jar，不含合成authority/feed；真实HcPlatform/HcMapping/HcLedger代码均编译，MemberGate.ExperimentLease 和 MemberStore.attach从原source精确提取，OpenMember/MemberDatabase/Room生成接口仅用**明确不可运行的签名壳**。另以实际 app-type jar 的 Kotlin `-Xfriend-paths` 编译生成AndroidTest overlay（实际API36和AndroidX monitor），全部成功，不等同Gradle app/AndroidTest链接、真实SQLCipher、SDK、Compose、签名或APK验证。JVM纯23仅明确测试类被运行，不运行native类。最终一键 `check.py` exit0 SHA256 `663972b9760c95bb719c62a69b60751fc55c624c6b354edae79b8803b4d832f7`。
- 另独立**原A F0冻结**旧源check focused实际 **13/13，23条真实冻SQL→decoder合成见证**（71原Git blobs、12锁JAR）exit0 SHA256 `5b4f8a6d51457823adf32e2aa5ab0993f917e7415dae154aa2346931fb654b10`；不是新原生8、也未重跑A旧全量跨域/37方法，旧历史证据保留不叠计。

## 仅独立准备/复跑（无Gradle或Android）

在获准私库中，从source-map.tsv的精确ref授权离线导出至 <frozen-root>/<commit>/<path>（不要用当前branch隐式替代）。`--deps` 放A原锁12 JAR、`--type-deps` 放API36 public jar及HC/Room/SQLite AAR、`--monitor` 为实际校验的monitor AAR。脚本不联网、不安装依赖、不启动设备：

```sh
python -B p0/h8a-native-preparation-20261229/check.py \
  --frozen-root /isolated/export --deps /verified/JARS \
  --type-deps /verified/API_and_AAR --monitor /verified/monitor-1.7.2.aar
python -B p0/h8a-native-preparation-20261229/stage_overlay.py \
  --frozen-root /isolated/export --out /new/isolated-overlay
```

`stage_overlay` 只输出全新外部目录及manifest，拒已有输出/输入篡改，不能直接调用为仓库修改器。先由根负责人明确批准实际验收，核独立临时checkout HEAD与tree=上述产品base且干净，新guest名/serial无占用或用户设备；**另一步**只复制overlay/下4个文件进入该一次性checkout的既有m5HcTest源码集，保存overlay SHA和实际变更清单。不改Gradle/profile/schema/权限或生产源码。该树故意含合成测试overlay，**不是正式clean CI/Release APK**；不得纳入正常生产发布或假称新正式CI。根协调API36公开官方image、隔离签名及严格依赖实际构建（-Pm5Hc=true，app/AndroidTest，必要lint、现有可信app/test DEX门、aapt/同签/ELF/16KB ZIP真实核验），取得精确app/test SHA和原生产源码/编译对象一致证据；不得以旧APK hash冒充。核指定新4/16KB实际page、16KB禁用compat、三项健康权限均拒、无网络/真实账户/真实资料；仅运行 `org.healthdesk.preview.H8CurrentEvidenceNativeTest`（8个方法），保留完整instrumentation、signer、源manifest、页/guest与撤权证据，失败不补零、不重试掩盖。设备工作现在**全部未执行**；待用户明确授权和实际资源，并由根统一安排。同一合成guest停止后保留脱敏证据，不连接真实手机或日用版。

首批即保留测试-only事实观察。未来真正H8-F1产品接线须单独评审实际真实MemberGate、既有HcPlatform授权scope/serial和callback的安全可用入口、真实原SDK raw与SourceMoment/P1合法交集/源所有权、T08/旧件及完整真实端间证据；不能因本阶段云端全绿而启真实读取/同步、私密、真实BLE、厂商或扩大默认功能。
