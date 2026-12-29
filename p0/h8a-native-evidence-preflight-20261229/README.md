# H8-A 原生只读事实 · F1 实跑证据预检（2026-12-29）

**只增加候选证据核对工具，不新增生产读取、SDK、跨端交换、数据库、权限或功能。** Android 实跑仍全部未完成；本包不会启动任何 AVD、ADB 或真实设备，不接触真实健康资料。不把主线 CI 或伪造的主机测试 ZIP／日志当成通过的 Android 产物。

## 缺口与冻结依据

承接 [V2.1](https://github.com/ybochuan/HealthDesk/blob/e5eac8c071facbe85e1a98a7d0f0c65a64e65a7e/docs/P5-unified-delivery-blueprint-v2.1.md) 和 [F1 原生准备 75b3715](https://github.com/ybochuan/HealthDesk/blob/75b3715fab14253756cfa9ba0b0b59de33115fb0/p0/h8a-native-preparation-20261229/README.md)。实际 GitHub 比对：产品基线 `cae76e58754a0efd96514ecf2ce5a293b0126c17` 到主线 `f50aacf25121cc007ac95fa923b6a50aa2444809` 仅 PROGRESS.md 新增 7 行，未变原生源码。独立候选不是新主线 App。

原 [evening_evidence.py](https://github.com/ybochuan/HealthDesk/blob/e0d05b86c10a6e631a6fcd7f5cf320ea4263cb1a/p0/evening_evidence.py) 核总数且注明不保证执行类；H8 F1 有明确 8 个新方法及 4K／16K 两类 AVD，不应仅凭 `OK (8 tests)`、另一批同数报告或旧 APK 宣称通过。新增仅离线预检，原脚本保持原字节；也不替代 [hc_final_ui_grant_probe.py](https://github.com/ybochuan/HealthDesk/blob/f50aacf25121cc007ac95fa923b6a50aa2444809/p0/hc05e/hc_final_ui_grant_probe.py) 的真实授权/实际 ADB 流程。该原探针给出公开标准镜像类型、页大小、兼容属性及原始 runner 状态格式，本包复用相同口径，不调用旧 SDK grant 流程。

|核对门|要求|
|---|---|
|源码|精确旧 F1 overlay.json SHA256 `0509be020656d7edf0c977ae0c2e4b29f166b657936b41152dcb5ae0d5810d29`，产品 tree `dc84803c742e7cc7e3190a4a9eeb5de410a1087a`，四份实际 overlay 字节逐 SHA256 核验；从真实 Kotlin 模板提取精确 8 个 @Test 方法。|
|Instrumentation 原始日志|每个原方法一个 START/通过终态，完整类名、原 runner current、numtests=8、无重复、无假类/缺项/跳过/假设失败/提前结束、准确 st/result stream 和 OK、最终 `INSTRUMENTATION_CODE: -1`。两页分别 8 个方法，不能合计为 16 个不同业务方法。|
|构件|每页附实际 App/test APK 文件，分别 SHA256 匹配、不同文件、同签名记录、原 APK v2 验证 stdout 摘要；两页同一对 APK 与同 signer。检查 ZIP 目录中存在 manifest 和 classes.dex（不等于真实 APK/DEX/signer 验证）。旧 CI 或伪测试 ZIP 不可外推。|
|现场记录|API36 SDK、ranchu、x86_64，唯一的新合成 AVD `HDH8Current4K` / `HDH8Current16K` 和对应机型、页大小、原官方 r07 image package；前后同一 boot、offline、三种健康权限皆 denied、已安装 APK 字节 SHA 相同。16K 必须同时记录 `bionic.linker.16kb.app_compat.enabled=false` 与 `pm.16kb.app_compat.disabled=true`。两页 boot id 不能相同。|
|归档|输入固定文件名、无符号链接、日志有界、套件捕获 JSON duplicate-key 拒绝，原日志 SHA 与原文件核对。不输出原日志、设备 boot id 或文件路径。|

此工具只校验**附带文件和人工/实际执行者产生的现场记录自洽**。正常成功标签严格为 `EVIDENCE_CONSISTENT_NATIVE_NOT_ATTESTED`，不是 native PASS；源模板已验也不能证明已被编译进实际 APK。捕获 JSON 和原 logs 可人为构造，本程序不负责真实性，亦不执行 apksigner、ADB 或独立验证实际签名。根负责人必须使用获准、独占的两套新合成 guest，核实际构件、真实 SDK 权限均拒、实际 app/test 签名与 DEX 类型、精确执行、原生日志、源、4/16KB 页等原门禁后才能认定 native 合成通过；真实 MemberGate 用户登录、真实 HC SDK 读取、完整原 raw（SDK lastModifiedTime 不等于业务源保存时间、原始来源主体与精度）、T08 非空档案、H9/真实同步皆独立后置。

## 复跑和输入捕获约定

先在获准私库精确冻结对象基础上，由原 75b3715 的 `stage_overlay.py` 生成独立新目录（不改正式源码）。本工具不生成或复制 overlay 到 App 树。可把原固定 manifest 与四份导出的原源文件用于**主机测试**，与真正 stage 产物的字节相同才通过 SHA：

```sh
H8_FROZEN_OVERLAY=/fresh/frozen-overlay python -B -m unittest -v
```

未来根协调完成真实测试后，单独提供真实证据目录 `/new/isolated-evidence`：

```text
4096/          capture.json, app.apk, test.apk
               instrumentation.log, app-apksigner.log, test-apksigner.log
16384/         同一字段和文件类型
```

`capture.json` 的精确结构（这不是可执行占位证据）：

- `schema` = `h8-native-evidence/v1`；`source_commit`、`source_tree` 是原冻结基线；`overlay_sha256` 是上述原 manifest SHA；`page_size` 整数 4096 / 16384。原官方镜像 `image_package` = `system-images;android-36;google_apis;x86_64` / `system-images;android-36;google_apis_ps16k;x86_64`，`image_revision` 整数 7。
- `apk_sha256` 与 `signer_sha256`：以 `org.healthdesk.preview.m5hc` 和 `org.healthdesk.preview.m5hc.test` 为仅有的两个 key，分别填实际文件 digest / 实际 verifier 证书 digest（小写 64 hex）。
- `before` 与 `after` 各含 `serial`（专用 emulator-偶数端口）、`identity`（`name,guest_name,sdk,hardware,abi,model,page,boot_complete,airplane,boot_id`，均为现场读回原字符串；16KB另含 `linker_compat,pm_compat_disabled`）、`installed_apk_sha256`（真实已安装字节核对）、`health_permissions`（三种精确 key `READ_WEIGHT,READ_SLEEP,READ_STEPS` 均为已核实的 `denied`）。不得以填写预期值代现场采集。
- `command` 为实际 runner 的原参数数组（不包括 adb 路径和已单独记录的 serial），`["shell","am","instrument","-w","-r","-e","class","org.healthdesk.preview.H8CurrentEvidenceNativeTest","org.healthdesk.preview.m5hc.test/androidx.test.runner.AndroidJUnitRunner"]`。 `exit_code` 真正退出码整数。原 `-r` stdout/stderr 归 `instrumentation.log`，独立真实 apksigner 输出各归指定文件（UTF-8），`log_sha256` 以三文件名为 key。
- 现场保留完整产物/隔离 SDK/签名/Cargo 或 Gradle/ABI/DEX/日志证据，而非只保留 capture.json。此工具仅验证上述范围。

```sh
python -B verify_native_evidence.py --overlay-root /fresh/frozen-overlay --evidence-root /new/isolated-evidence
```

错误即 BLOCKED，不允许改造原日志、跳过原方法或放宽既有门来取得绿色。该 checker 不在正式 CI 或正式程序注册，无新依赖。当前云端无 Android SDK/Gradle/native；此批只运行 Python 标准库主机验证。

## 本批实际验证

- 初轮 RED：基线用旧计数看法/未实现构件门模拟；19 个 host tests（含子断言）中 25 个负控断言失败，exit1；并非旧生产代码或失败 native 测试。
- 第二 RED：新增结果 stream 缺失、summary 出现在 final code 之后两种边界，23 个 host tests 中 2 个子断言失败，exit1。
- 最终 GREEN：`H8_FROZEN_OVERLAY=../source-overlay python3 -B -m unittest -v`，**23/23、exit0**。覆盖通过与逆序同组、计数-only/错类/重复/错方法、忽略、假设失败、错 current/numtests、重复字段/结果流、最终失败、页/AVD/compat/权限错、安装哈希/签名/boot/不同构件/文件篡改及 overlay tamper。
- 精确 main `f50aacf` 的原 `HcLedger.kt` blob `f81c530d956033913c4669d80b254f10557b5242` 与原 `current_sdk_sql_probe.py` blob `7581cbdcff6e850ea2d95d3b8bc04a661d671d3b` 独立导出后按 Git 公式回算一致，重跑原标准 SQLite 合成探针 **12/12、exit0**（非新的测试数、非 Android Room/SQLCipher）。
- 原四份 overlay 原字节 SHA 与固定 manifest SHA 全部匹配；没有实际 Android、实际 apk、设备、真实健康授权或构件签名验证。未改变任何原源码、现有测试、日用、CI。日志只用于核对测试执行，主机 tests 构造的 ZIP 与日志均为刻意合成负/正控，不能作为 Android 证据。
