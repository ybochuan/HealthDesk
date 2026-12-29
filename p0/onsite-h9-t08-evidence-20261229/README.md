# Android 现场统一验收准备 · H9/T08 被动证据适配器（2026-12-29）

**离线证据预检，绝非原生实跑。** 用户电脑离线，云端无 ADB/SDK/AVD。此脚本不调用任何设备命令、SDK、真实数据/凭据，不创建 APK、不自动连接、安装、配置、授权、测试或发布。旧 H8 两套工具保持原样，不重写、不合并分母。

## 冻结输入和边界

|专项|精确候选与源基线|原生真实待验|
|---|---|---|
| H8 | [4ab5b29](https://github.com/ybochuan/HealthDesk/blob/4ab5b29ab39cdc9997a560d34972eec05e6870fe/p0/h8a-native-evidence-preflight-20261229/README.md) + [d05c2c9](https://github.com/ybochuan/HealthDesk/blob/d05c2c90ef45f194a985c5914f808ba59d6981b0/p0/h8a-host-execution-prep-20261229/README.md)；原 m5hc 包、旧测试模板和 8 方法独立 | 4K 0/8、16K 0/8；继续按原流程。本工具仅复用固定旧 checker 的文件/JSON/hash/signer 助手，不接收 H8 capture。|
| H9 | [0cddb47](https://github.com/ybochuan/HealthDesk/blob/0cddb470fe31062b1bbcee25e06e2ae6f98e60c4/docs/quality/od1-h9a-native-overlay-20261229/README.md)；base f50aacf25121cc007ac95fa923b6a50aa2444809，tree 209d72cc68d00e052e12066f14b8424d84240234，一份经 stage 的实际 H9NativeReadProofTest.kt（SHA256 667c5b7cd9ba0d7711654db09303c4c9a4c62e8b754905dfb15dfc7924f18557）与原锁清单 | 4K 0/9、16K 0/9；普通 DEBUG 包与 H8 分离，仅可按原计划**串行**使用已确认的同名新 H8/H9 guest，不混 package、APK、日志和方法。|
| T08 | [9915883](https://github.com/ybochuan/HealthDesk/blob/9915883c0de78417088b232faf4fd779875af02b/p0/t08-android-old-archive-gate-20261229/README.md)；base cae76e58754a0efd96514ecf2ce5a293b0126c17，tree dc84803c742e7cc7e3190a4a9eeb5de410a1087a，精确 stage manifest e38f4f62f0c21fae374d183a227ab9034a6a611614a94876a1303cbb18f531f4，六份文件逐 SHA（模板及五个加密合成 assets）与原源锁 | 4K 0/3、16K 0/3；必须独立的 HDT08Archive4K / HDT08Archive16K 新 secure guest，不复用 H8/H9 guest。真实 Android 编译及 Keystore/系统凭据均未验。|

两边实际源锁分别由原 H9 preflight 与原 T08 stage 校验，**不重新实现、更改任何 staging/生产 code**。适配器读取实际 staged H9 文件与其原 lock、T08 完整 overlay 原件和原 source-map，精确校 SHA；H9 单文件的 stage_sha256 是本工具对此冻结 candidate/base/tree/lock/file 的确定性描述摘要（非实际构建证明）；T08 stage_sha256 是其原 manifest 文件 SHA。两边仅从精确已核源码自动提取 9/3 个 @Test 方法，不接受自报方法清单。旧 H8 checker 源文件 SHA256 fa0af4325ff78c3b823ef0408905204799e600971223373fc2cd7a81f3339c3b 才被加载；没有改写原类、方法数或执行记录。

## 每个 suite/page 的严格证据门

- exact suite、来源候选/产品 SHA/tree、源锁、stage、原 test source SHA、test class 与预期匹配。H9/T08 目标皆普通 org.healthdesk.preview、test 包 org.healthdesk.preview.test；H8 m5hc 或其他 test class/raw status 拒绝。实际 APK 内 package/DEX-to-source 仍需现场独立核验。
- capture 记载唯一固定 class 限定的原 raw runner 参数，退出码 0；真实 raw status 字段 class/current/numtests/test 与冻结方法集合完全一致，每个方法一次 START、一对终态成功、无重复/漏项/错类/忽略/assumption failure/提前结束，完整 result stream 与 OK、最终 INSTRUMENTATION_CODE: -1；仅计数的摘要不通过。runner 方法的实际顺序可变化，但每个 start 必须与紧接其后的成功 finish 一一对应、编号连续。
- 每页必须附真实 App/test APK 及独立 apksigner 验证 stdout 和日志，核实际文件 SHA、实际日志 SHA、两文件不同、同 signer 记录、APK v2 记录/ZIP 形状。两页同一对 APK 文件与 signer；H9/T08 跨专项不能用同一 test APK，即使全文合法重哈希。App 二进制可能相同（同产品源码、仅测试 APK 不同），不误判为失败；不能用这些记录代替实际签名/DEX证明。
- 每 lane 前后同已确认 explicit emulator serial、真实页型、API36、ranchu、x86_64、对应机型、新专用 AVD、offline、boot id、安装 APK SHA，16K 双 compat disabled。观测需覆盖 system user 非 managed、目标/测试包及 WEIGHT/SLEEP/STEPS 三个权限 denied；T08 另核专用合成 secure guest、未锁定。两页的 boot 不相同；合并核四 lane 时 H9/T08 相互不得重复 boot。H9 与 H8 实际是否可安全串行复用由根另行核对原 H8 m5hc 隔离记录，本适配器不读取 H8 boot/回执。
- 仅验证捕获的文件/日志与现场记录**自洽**，不能认证这些记录为真实。报告成功 status = EVIDENCE_CONSISTENT_NATIVE_NOT_ATTESTED，计划输出 FROZEN_SUITE_PLAN_NOT_EXECUTED；无原生或产品 PASS。单专项可显式核验，另一专项与跨专项隔离仍未验，不输出混合通过数。实际源→DEX/签名、设备执行、系统权限/身份/真实凭据/数据/SDK/归档/同步由获准现场独立验。

## 现场材料布局与使用

先按原 H9/T08 方案独立 stage，不改任何 sourceSet、生产 code、依赖锁或正式发布。H9 template 参数应指向实际 stage 生成的 H9NativeReadProofTest.kt；T08 overlay 参数指向原已核验 stage 新目录（含 overlay.json）。将精确 candidate 目录下 original lock 文件以及 H8 原 helper 文件提供给工具。

~~~sh
python -B suite_evidence.py --checker /frozen/H8/verify_native_evidence.py \
  --h9-template /staged/H9NativeReadProofTest.kt --h9-lock /frozen/H9/source-lock.tsv \
  --t08-overlay /staged/T08 --t08-lock /frozen/T08/source-map.tsv plan
~~~

plan 只验证并输出冻结源、精确方法、不同 guest/page、期望 runner 参数用于比对（不是授权命令，也不执行）。现场须按各旧入库候选自己的批准范围安排实际 SDK、专用 guest、真 APK/app-test DEX/签名、系统合成 credential（仅 T08）和原始日志；若实际环境缺证保持未验，不为通过门槛修改日志或放宽 guard。不得使用真实手机、已有日用 AVD、工作 profile、真实账户/资料。H8 原流程/材料继续单独存在。

为每个实际专用运行留原始输出与完整构件（UTF-8、LF 采集；保留原真实输出备查，不能事后编辑来使 checker 通过）：

~~~text
isolated-evidence/
  h9/4096/   capture.json app.apk test.apk instrumentation.log app-apksigner.log test-apksigner.log
  h9/16384/  同六文件
  t08/4096/  同六文件
  t08/16384/ 同六文件
~~~

capture.json 结构与旧 H8 思路相同，但由本工具按 plan 精确字段区分：

- schema = healthdesk-onsite-suite-evidence/v1；suite = h9 或 t08；candidate_commit、source_commit、source_tree、source_lock_sha256、stage_sha256、test_source_sha256、test_class，取 plan 的精确值。page_size 为 4096/16384 整数。image_package 为原官方 system-images;android-36;google_apis;x86_64 或 system-images;android-36;google_apis_ps16k;x86_64；image_revision 整数 7；源镜像 metadata 现场另证。
- apk_sha256、signer_sha256 与 before/after 的 installed_apk_sha256 均严格两个 package key：org.healthdesk.preview、org.healthdesk.preview.test。值填实际原文件/实际已安装 APK/真实 signer 验证记录的实际小写 64 hex SHA，不填示例值。
- before/after 各含 identity（name,guest_name,sdk,hardware,abi,model,page,boot_complete,airplane,boot_id；16K 同时 linker_compat=false, pm_compat_disabled=true，均是现场字符串）、serial、installed_apk_sha256、health_permissions（READ_WEIGHT, READ_SLEEP, READ_STEPS 实测均 denied）、profile。profile 仅 system_user 真布尔 true、managed_profile 真布尔 false、target_package、test_package；T08 增 synthetic_guest_secure=true、device_locked=false（必须现场实际独立合成 secure guest 证据，不存 PIN 或凭据）。
- command 记录现场实际 runner 参数数组，不含 ADB 路径和已单独记录的 serial；用 plan 查该 suite 的期望 exact class 命令。exit_code 记录实际进程整数，log_sha256 用三份真实日志文件名为 key。严禁用 prepare/模板生成的期望值伪造实际观测。

校验时使用与 plan 相同五个来源参数，最后改为：

~~~sh
verify --evidence-root /isolated-evidence --suite both
~~~

可用 --suite h9 或 --suite t08 单套核验；两页都必须有证，跨专项尚未核，不应报双专项验收完成。输入固定路径和原签名 stdout；遇到失败即 BLOCKED，不代替真实失败/日志诊断或自动重试。

## 本轮实际结果

Python stdlib only。实际原 H9 source/lock SHA、T08 manifest+6文件及原锁 SHA、旧 H8 helper SHA 匹配；完整 plan 输出已存 evidence/frozen-plan.json。RED 16 tests/34 负控子断言失败（未实现 exact gate 的 count-only 空壳）；最终 GREEN **17/17 host tests、exit0**，含实际 Python CLI plan 与 verify 两入口。覆盖错源/锁、T08 asset、H8/错类/跨suite混入、计数-only、重复/错方法、顺序/忽略/错误终态、错 package/profile/guest/权限/compat、boot/已安装 hash 变化、跨suite boot/test APK 重用、页间构件变更、重新哈希错日志、文件篡改/退出码/错误命令。所有 tests 构造明确虚假 APK-shaped ZIPs 和假录制的日志/身份，仅验证 parser/gate，绝不是实际 native。

未新建或安装真实 APK，H9 原生 0/9 各页、T08 原生 0/3 各页、H8 0/8 各页；不算 24 个不同业务通过、不算主线或原生验收。未改产品、原文件/stage 流程、权限、CI、主线，不触发任何设备调用。
