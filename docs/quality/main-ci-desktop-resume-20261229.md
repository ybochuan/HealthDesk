# HealthDesk 桌面 CI 最小承接及跨工作流影响策略（2026-12-29）

**本候选准备阶段无 ref，仅供根线程后续审核及实际 PR。不是新远端 CI 绿灯。** 父 main f50aacf25121cc007ac95fa923b6a50aa2444809（产品 cae76e58754a0efd96514ecf2ce5a293b0126c17）。Android P5 8 模式正式 CI 已绿，保留全部 Android 工作流、trusted policy、fixture/profile、锁、M1–M7 产品以及最新 PROGRESS 原样。不改规则、不运行现场验机、Codex、日用、签名/发布。如果 main 移动需重新核对共同祖先、blob 和 diff，不直接合旧PR。

## 原始红灯和最小内容

[PR18 / run30](https://github.com/ybochuan/HealthDesk/actions/runs/52310355969)，head 1b9a9371e78053f53569437070b75efff8af13e7：quick 与 web-contract/rust-default/candidate-isolated/candidate-p4 四路真实绿；release-verify job 161779242100 的零feature Release lib 672 pass、3 fail、4 ignored、669.47s，三个商业天气历史正向夹具收到 ai.permissionDenied，符合 Release 产品禁用设计。后续 bins、链接、OCR、provenance 和隔离 WebView2 尚未运行完成；aggregate verify 正确失败。保留红灯。[独立测试修补及旧证据](https://github.com/ybochuan/HealthDesk/blob/1f2d874590b91bb3e28c2418a8c5f5b692f262d8/docs/quality/main-ci-release-commercial-fixture-profile-20261228.md) 1f2d874590b91bb3e28c2418a8c5f5b692f262d8 仅修改测试注册/负控、独立配置 oracle、文档；原工作流未改。

旧两候选与最新 main 共同父 f0fdf662cdf2a6f7d884f5fd4af4bf9efdcb3b88。旧组合相对祖先29路径，逐路径核28条 main=祖先（含新增此前均不存在），唯一冲突 PROGRESS.md 已有更新（不能复制旧文档或回退M567）。仅10个技术路径精确搬迁下表目标，另此说明一文件。不带其余19个旧路径、preflight、清理报告/过期台账或 family_backup 注释差异，不整合旧父。

| 迁移路径 | 当前main原blob | 冻结目标blob（来自1f2d874） |
| --- | --- | --- |
| .github/workflows/main-regression.yml | 387f533493d4fcdd110c9704eb2163d02fd41dcd | 0dfceee5f3740c0cc788e4810b52157c61ae8388 |
| p0/verify_p4_commercial_test_profile.py | 不存在 | e7006522e53bc47da44b28fe2fd932956d104213 |
| p1/ci-tier-policy.cjs | 不存在 | 71166c70f3506282c2ec407495e171271d48e168 |
| p1/ci-tier-policy.test.cjs | 不存在 | 2af26c26538e8bebe52aecb9b5619b88a89123c1 |
| p1/core/src/p4_weather_commercial/tests.rs | 4fbd927614f0d8e21cccc9a1d941822378eba227 | 905681027eef0a10b2f4fab24076b7dcdb7c1a8e |
| p1/gap01-release-gate.test.cjs | 不存在 | bfbf5de45cf481a811d76b60082959887e2c9ea9 |
| p1/main-regression-split.test.cjs | 不存在 | 34e3fd5834403ac558a32a588285b1888f801440 |
| p1/release-provenance.cjs | 不存在 | 2d16631e2058a6700b41e7d4607d93c3533ef622 |
| p1/release-provenance.test.cjs | 不存在 | 94d717645d7610d451daac13a4ef7eeec02b8436 |
| p1/smoke.cjs | 617900853e8b3c4faa90367591e377a5deb9072a | c6bc7e2f81cd77b7a6d4c351018ff7dd3e3417a3 |

保留 Android workflow 04241ca4244b68b5cef78847791c609f52c18efd、gate e13dca84a1d06218a674d8a2c9aa5b5aa00849e2、build 68a9d82ad6cbf89b0bd06e0e42a2abcf600e460d、最新 PROGRESS 8d3c9d0297fbebcb0a6c9b4f91dfe3f54641d46a。p1/core/main.rs 6618a018daeed364e5ace82601828db67105b5ea、commercial生产 434c2198f1595e1c673a9574392bbe56ea30b557、Cargo.toml bbb1985168c1ceeb64eca47a0b2e700caa0aacf3、Cargo.lock 91277cf601e0b3e3492157a310604b8ac5ce92fc 不变。七旧正向测试函数体逐字节7/7相同，只在原feature注册加 debug_assertions；0新增或原ignore，parent模块仅cfg(test)。新非debug真实负控要求两个provider空产品/授权拒绝、无ticket/扣额/调用/交付，并核真实围栏；未run Windows全crate。独立 oracle 是真实生产 CommercialProduct predicate及实际测试注册+最小外围stub，不代真正账户、SQLCipher、额度或回执。

## 桌面五路与完整门禁

- quick Linux：可信base的ci-tier-policy（首次主线无此文件，full）。严格两侧raw diff、同PR merge双父、精确README/独立原型CSS的未可合并draft才能轻预览；缺/未知/未审输入full。正式PR、ready_for_review、edited、merge queue、main push、v* tag、manual/nightly均full。
- Windows web-contract 保留Web/Vue、原全部browser自动发现/46 floor、隔离、锁/合同/provenance；rust-default 保留 default/lib/bins/build/OCR和broker；candidate-isolated 原隔离四组对照及单feature；candidate-p4 原P4组合和Release check；release-verify 真实零feature Release全lib/bins、MSVC、link、OCR、Cargo JSON/metadata/exe/tree与provenance、真实隔离WebView2 smoke，始末哈希相同。独立runner固定前端/模型/链接，无跨lane制造或传递构件。仅带锁/平台/编译器/feature隔离的公共下载缓存，无target/node_modules/EXE/依赖重用假通过。
- verify 精确要求五业务lane与impact success；fail/cancel/skip/unknown/empty 均拒。轻preview故意不叫verify；原branch protection API曾403，未改或宣称已配置，负责人核精确PR所需check。顶层无路径过滤，不把未触发/跳过解释成功。权限/同步/档案/签名/旧版拒写/核心变化必须全过。旧workflow带03:43 UTC+08 nightly验证且不发布；根决定正式启用/调度频率。当前候选所有ready PR（包括Android-only）也会跑desktop gate，先保证完整复验，再独立评估对称N/A，不为省时偷删。
- 旧串行三次72m59s/82m32s/87m31s，新五路旧run30没完成真实Release，关键路径/缓存/排队实测不足，不承诺低于1h；完整新PR首次真实run和后续必要温缓存对照后决定进一步优化。用户要求不频繁逐小改动远端CI，使用独立静态/本机候选与明确里程碑切分。

## 实际云端复验

17个本地导出文件实际git hash-object逐字节匹配。工作流与旧run30执行blob 0dfceee5... 完全相同；Node24.24.0 的原命令 node --test p1/ci-tier-policy.test.cjs p1/main-regression-split.test.cjs p1/gap01-release-gate.test.cjs p1/release-provenance.test.cjs，25/25、0 failed/skipped，覆盖现main 236IPC、旧七段完整门禁、聚合、缓存、preview、Release provenance。stdout SHA df3f444f58d4e2f902596db6c0234718ba9e2162b66901042bdbc991da1b45bc。PyYAML实际解析5 Windows + impact + verify，不重称actionlint执行（原精确workflow早已actionlint过且run30已启动）。

使用 p0/verify_p4_commercial_test_profile.py、实际Rust1.101.0 x86_64 Linux（rustc SHA f7e796f38a878f4be6f05a8cea03f77e5eee535c0a0746589d6f93d1a534526b），编译实际原生产predicate+实际测试注册。旧default Release RED 1pass/3fail同名、exit1；新8配置 GREEN，Debug 4/4、4/4、3/3、8/8，非debug各2/2，共27/27独立编译oracle，不是完整Windows原生。RED SHA f751041062d936951c1e7b41f07ba41f764671160e0e205d4725c9f23685d46d、GREEN 45d60ce45ec6a117011678f43a0be56bf84303c81229bd2a2a4d7429d5a25c21。云端环境之后断线，无本机/远端实际追加构建，日志SHA已取得。

## Android CI是否会跑8模式？会，先保留

现 main gate 的 affected 只许可特定根文件、design/v2和 docs/sport、docs/ui、docs/ocr 下 md 为不相关。p1、其他p0和workflow路径均 impacted；m567 full为ordinary、m4、m5-synthetic、m5-readiness-arm64/x86_64、m5-hc、m6、m7。计划由可信base policy核HEAD、PR merge的base/head精确父、唯一ancestor与两侧name-only/no-renames，严格Android Gradle配置/metadata lock和profile；aggregate独立重算，缺任一必跑lane即拒。实际调用当前规则：本候选10个路径逐个都8，整组8；13个共享/未知独立路径+26混合README/CSS都8；原4个不相关路径控制为NOT_APPLICABLE（仅contract/build精确skipped）；4错误聚合组合拒绝。仅真实策略函数验证，不是实际PR/Gradle/APK。

实际共享依赖，不能排 p1/**：
- p0/verify_p5_plan.py blob 8e3ea345324ce43fbbdc1c7e67af62baba8b5a13 读 p1/core/src/main.rs（236IPC）、p1/web/src/navigation-preferences.ts、b2-messages.ts、docs/settings-registry.json、p5-android-map.json、P5三规范和8图、Android Gradle；所有这些shared full，错误码/权限/安全相关文档亦保守full。
- mobile/android/contract/build.gradle 8432f78be8c40dc53d67acc43f47158a5306c2ca 使用 ../../../p0/fixtures/mobile-ingest-r0。Android contract执行实际p0/verify_mobile_contract.py、P5 plan、auth和M4/M5/M6/M7测试及真实stub/DEX/ABI/permission；Rust R0/R3业务语义、跨端schema和词典视shared。
- 候选本次实际工作流变更及新路径必须让现政策full，不能为省这一次改trusted Android policy、空matrix或伪N/A。先稳定，不动已经真实CI绿的机制。

## 未来可选仅设计：Android N/A精确白名单、对称桌面 N/A

须另批准策略PR，实际桌面新版/Android各自全量主线证据稳定后，才考虑候选纯桌面验证叶子的明确文件名（ci-tier-policy.cjs/test、main-regression-split.test、gap01-release-gate.test、release-provenance.cjs/test、smoke.cjs、verify_p4_commercial_test_profile.py、p4_weather_commercial/tests.rs）。最后一个只在实际cfg(test)模块内，其余保持桌面完整门；本次静态观察不等于验证未来任意依赖。**初期不包含 .github/workflows、生产src、通用docs/p0/p1目录、非明确helper。** 只允许列举的现有regular文件修改，不允许新增/删除/rename/mode变更/symlink/gitlink/unknown。混合shared、未知或证据不全一律full。

增强可信base策略：从原双父、唯一merge-base出发，解析两侧 git diff --raw -z --no-renames --no-ext-diff --no-textconv --abbrev=40，只有有界、regular 100644→100644 status=M、精确白名单才可；对Android整树与P5 plan、shared R0/R3、源权限、错误词典、规范及实际runner/build/helper依赖闭包锁身份，若变化/新增/未确定则full。实际完整依赖闭包尚需验证（动态文件读取、Gradle sourceSets/task、Py/Node imports、runner/env、locks、git submodule等），不能以不充分的静态扫描当安全证明。策略新增依赖必须先走full；仍由可信base运行，aggregate重算并匹配精确状态，N/A不产APK、不称PASS_STATIC_BUILD_ONLY。反向desktop N/A独立证明相应Web、Rust、release、OCR、SMOKE与shared依赖后再做，不优先改本候选。

待真实策略测试（未实施）：白名单M且两侧准确才N/A；A/D/rename/chmod/symlink/gitlink、未知/混合/shared依赖变化全部full；无效父/合并身份、empty、invalid UTF8、malformed diff、未知profile只能fail/full；改head policy/workflow时可信旧base仍full，不能自选N/A；伪计划/错mode数/contract+candidate状态不符 aggregate失败；N/A只精确skipped才显式N/A、不伪静态构件结果。在实际依赖闭包验证后先独立Git合成负控，再由根线程安排唯一完整策略PR。

## 后续正式验收

根核候选与最新main仅10技术指定路径及此文，不回退Android、产品、最新PROGRESS。正式同仓main PR完整Windows五路/impact/verify及现完整Android8+contract+aggregate；出现红灯保留准确证据不合。实际 Release MSVC/Tauri、0-feature全lib/bins、真实link/OCR payload/provenance/真实隔离WebView2 不得以旧四绿或27 oracle代替；无ref仅供审核、未触实际远端CI，无正式启用、分支规则、发布或日用授权。
