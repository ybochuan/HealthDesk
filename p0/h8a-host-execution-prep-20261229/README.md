# H8-A F1 · Android 4K/16K 原生验收主机执行计划与证据装配准备

**候选准备，非实际设备执行程序。** 当前电脑离线，云端没有 Android SDK/ADB/emulator/KVM；没有启动或连接任何设备、修改权限、安装/卸载 APK、写真实数据或执行 instrumentation。此次只提供离线分阶段计划与证据编译器；脚本通过打印固定参数数组帮助现场负责人逐步采集，脚本本身不调用 ADB、不自动执行数组。无真实设备/程序验收通过声明。之后必须在获准、全新隔离的 Android 36 两 guest 上由根负责人统一执行，**不得用于日用或实体手机，不得因错误 guest 而换接其他设备。**

## 原件复用和范围

- [H8 8 方法原件/四源 overlay：75b3715](https://github.com/ybochuan/HealthDesk/blob/75b3715fab14253756cfa9ba0b0b59de33115fb0/p0/h8a-native-preparation-20261229/README.md)，原产品 `cae76e58754a0efd96514ecf2ce5a293b0126c17`、tree `dc84803c742e7cc7e3190a4a9eeb5de410a1087a`、overlay SHA256 `0509be020656d7edf0c977ae0c2e4b29f166b657936b41152dcb5ae0d5810d29`。
- [被动结果预检 4ab5b29](https://github.com/ybochuan/HealthDesk/blob/4ab5b29ab39cdc9997a560d34972eec05e6870fe/p0/h8a-native-evidence-preflight-20261229/README.md)，其 `verify_native_evidence.py` SHA256 `fa0af4325ff78c3b823ef0408905204799e600971223373fc2cd7a81f3339c3b`。新脚本校验其精确字节才加载，复用原 overlay 方法提取、状态/权限、日志/签名记录、构件哈希和最终 checker；不复制/修改前轮实现。
- 项目已有 [hc_final_ui_grant_probe.py](https://github.com/ybochuan/HealthDesk/blob/f50aacf25121cc007ac95fa923b6a50aa2444809/p0/hc05e/hc_final_ui_grant_probe.py) 与 [verify_android_m1m2.py](https://github.com/ybochuan/HealthDesk/blob/f50aacf25121cc007ac95fa923b6a50aa2444809/p0/verify_android_m1m2.py) 的只读公共 guest 属性、兼容属性和包路径/已安装 APK 证据做法，仅采用所需检查口径。**不调用它们的真实 SDK 权限、UI、安装、seed、生命周期或任何写操作**。
- 本次增加独立工具及测试，不影响主线、现有生产功能、旧 tests、CI、版本号、共享接口、SDK 或数据库。

## 计划步骤（每个 lane 独立）

根负责人须先获得明确隔离验收授权、真实可用的 API36 host、严格核官方 r07 image 的安装路径/source.properties、独占 guest、原 F1 overlay 构建与真实 app/test APK 签名/DEX/ABI/manifest 和完整合成专用环境的证据。构建/部署/准备 guest 不由本脚本处理。四个 overlay 源仍由 75b3715 原 stage 工具从原 Git 对象生成。**验证完整原 APK/权限及前后真实环境是根责任，签名记录 JSON 或此工具无法替代真实验证。**

|步骤|离线输出/要求|拒绝条件|
|---|---|---|
|1 `prepare`|只允许独立目录中精确五个文件（build.json、两个实际 APK、两个实际 apksigner log），验证封存 overlay、声明的 build/source、APK 字节及签名记录。只输出已指定 serial 的 `emu avd name` 查询。|真机 serial、未知 port/page、已有或混杂目录、错误原件/摘要。|
|2 `observe --phase before`|只在已记录精确新 AVD 名、名称查询 exit0 后，输出指定 serial 的只读属性、API36、实际 pagesize、offline、boot、16KB 双 compat、固定目标 app 的 package dump 与两个固定 package 的 pm path 查询。|名称异于 `HDH8Current4K` / `HDH8Current16K`，或缺少真实采集记录。|
|3 `pull --phase before`|核原始观测文件/退出码、该 guest/SDK/机型/页型/compat/离线、User 0 唯一及三项明确 denied；仅输出证实的两个固定 synthetic package **base.apk** 路径复制计划。 path 仅允许标准 /data/app/.../精确包名-后缀/base.apk，不允许私人库、路径穿越、任意包或 split。|任一身份、权限或查询失败；读取到多包、多 user、错误页/compat；未知格式拒绝（不猜测）。|
|4 `test-plan --confirm-isolated-fixture`|校验上述 evidence、两个已安装 APK 复制件 SHA 真实等于本地构件；operator 明确确认只做获准 synthetic fixture 后，生成不可覆盖的 test-plan.json，冻结 before 所有原始记录 SHA、plan SHA，只输出唯一精确 H8 8 方法 instrumentation 命令。|缺证、装错 APK、权限不合、前计划已经签发、无明确专用确认。|
|5 `name/observe/pull --phase after`|现场批准且执行一次原 runner 后保存实际 stdout/stderr 和退出码；同样独立采集 after 字节、guest、包路径、boot/页、权限和 compat。|不存在原 test-plan，或 BEFORE 冻结记录已变，或身份不匹配。|
|6 `finalize`|读取原日志及退出码，前后同 boot/包路径/身份/权限、已安装 SHA 等同真实构件，复用旧 checker 验证精确八方法日志。独占输出旧 checker 所需 capture.json，随即调用旧 verifier 的该 lane 核对。|错误退出、非精确测试类/方法、前证被改写、前后变化。成功仅标记 `CAPTURE_ASSEMBLED_NOT_ATTESTED`，不是 native PASS。|

上述计划输出标签都含 NOT_EXECUTED 或 NOT_ATTESTED；两个 lane 完成后再调用一次 [旧 checker](https://github.com/ybochuan/HealthDesk/blob/4ab5b29ab39cdc9997a560d34972eec05e6870fe/p0/h8a-native-evidence-preflight-20261229/README.md) 的双页检验，两页必须同一 App/test 构件、同 signer、新独立 boot lineage。即使 checker 返回 `EVIDENCE_CONSISTENT_NATIVE_NOT_ATTESTED`，也不能视作实际运行真实证明。只由根独立核实真实原生执行环境、日志和源→产物及签名后才能计为 Android 合成原生验证；真实 HC SDK/MemberGate、实际厂商/设备、完整 raw 与原保存时间、非空 T08、H9 双端均另审。

## 现场操作说明（不执行实际设备命令）

每页创建全新专用 `evidence-root/4096` 和 `evidence-root/16384`。两个 lane 各先复制四个实际构件记录文件（`app.apk`, `test.apk`, `app-apksigner.log`, `test-apksigner.log`）及 `build.json`，此时不得有其他条目。build.json 精确字段：

- `schema` = `h8-host-prep-build/v1`， `source_commit`、`source_tree`、`overlay_sha256` 固定如上；
- `page_size` 是 4096/16384 整数；`image_package` 是 `system-images;android-36;google_apis;x86_64` 或 `system-images;android-36;google_apis_ps16k;x86_64`，`image_revision` 整数 7。必须另保存现场实际 SDK metadata，不用 JSON 声明充当真实镜像证明；
- `apk_sha256` / `signer_sha256` 每个仅含 `org.healthdesk.preview.m5hc` 与 `org.healthdesk.preview.m5hc.test` 两包 key，对应实际 SHA-256 小写 64 hex。错误构件或证据不准填写为预期结果。

调用示意，用实际目录和经过验证的原 checker 文件路径代入；此处只是本地 Python 计划生成/验证命令，而非设备命令：

```sh
python -B capture_plan.py --checker /authorized/frozen/verify_native_evidence.py \
  --overlay-root /authorized/staged-overlay --lane /new/isolated-evidence/4096 \
  prepare --page 4096 --serial emulator-5588
```

后续用相同前三参数与相同 lane，依次执行 `observe --phase before`、`pull --phase before`、`test-plan --confirm-isolated-fixture`（仅在现场实际授权后）、`name --phase after`、`observe --phase after`、`pull --phase after`、`finalize`。16K 使用独立 lane 与确认的本人指定专用 emulator serial（例如另一个已确认偶数端口；勿直接猜端口）。每输出的 `commands[].args` 是固定参数数组，现场负责人逐项检查当时的隔离身份/serial后才执行获准命令，使用经确认的 SDK adb executable、该页 lane 目录作为工作目录；不把程序返回的 JSON 交给通用 shell/eval，不执行未知或编辑后的参数。任何阶段失败立即停止，保留 RED 实证，**不执行后续命令、不修改旧日志、不重试以掩盖失败**。脚本不会自动 launch/停机、权限 grant/revoke、install/uninstall、重连或切换 target。

现场每条命令实际 stdout/stderr 存为 `commands[].output`（受信执行时一次性以 UTF-8/LF 序列化文本，保存原始未修改日志另份；不得事后为了使 checker 通过而改日志）。若操作系统的真实输出结构与当前严格 parser 不同，应保留缺证并重新审查，不放宽断言。为每次命令真实退出状态记录以下结构的 JSON 对象：key 是该阶段计划中每个实际输出文件名，value 是真实进程退出码整数；缺失、重复或非零均不进入下一步：

|阶段|退出码记录文件名（例 before）|
|---|---|
|name| `before-name-exit.json`|
|observe| `before-observations-exit.json`|
|pull| `before-pull-exit.json`|
|instrumentation| `instrumentation-exit.json`（仅 `instrumentation.log` key，不得填预期码）|
|after|相应 `after-name-exit.json`、`after-observations-exit.json`、`after-pull-exit.json`|

pull 阶段还产生 `before/after-app-installed.apk`、`before/after-test-installed.apk` 四个实际 base.apk 复制件；本工具重新计算其 SHA，而非根据出口声明直接信任。保全这些仅获准合成 APK 与日志。遇到权限 dump 或包路径格式发生未知差异，应停下审核。禁止读取真实用户数据库等非 APK 文件。

两页最终 capture.json 兼容旧被动 verifier，另保留该阶段计划及产品构件证据。最终成功仍非实际运行事实的认证；脚本不会仿造退出码、ADB 输出、签名、真实 APK、权限或实际设备信息。任何失败后生成的部分 capture 文件也不是通过。

## 实际云端测试

Python 3.12 / stdlib only，使用实际 4ab5b29 checker 精确 SHA 和 75b3715 的四份原 overlay（固定 SHA），测试中的 APK-shaped ZIP、signer 输出、设备观测和 instrumentation 输出都是主机**明确合成夹具**。

```sh
H8_CHECKER=/authorized/frozen/verify_native_evidence.py \
H8_FROZEN_OVERLAY=/authorized/staged-overlay python -B -m unittest -v
```

- 初次 RED：16 tests、21 个负控断言失败（未实现 stage guard 的空壳），exit1，不是 production/native 测试。
- 最终 GREEN：17/17，exit0，含实际 Python CLI 初次仅发名称计划、重复 prepare 拒绝。覆盖真机 serial/未知页、错 AVD、读取计划白名单、越界 APK 路径、无明确确认、16K compat/权限缺证、命令非零/安装哈希错、重复签发、after 先于 test、错类/boot、before 被改、错误 build ref；双页合成装配结果实际由原 checker 验证并保持 NOT_ATTESTED。
- 原 4ab5b29 测试独立再跑 23/23，exit0（原回归，不增加新方法数）。
- 真正 4K、16K 实跑**分别 0/8**；SDK/ADB/仿真及真机运行、真实 signer/DEX、真实联网或真实 HC 数据、Windows 都未执行。不存在新 APK、无主线/CI/生产注册。
