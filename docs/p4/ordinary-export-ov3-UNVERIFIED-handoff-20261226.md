# OV3 UNVERIFIED 暂停交接（2026-12-26）

> **2026-12-28 历史交接标记**：保留原草案及 RED，不代表当前主线。后继整合 `2b080c9` 已由后续实际 Windows 合成 OV3 4/4、前端5/5、七日导出32行/10类核对与主线 CI 覆盖；见 [后续本机证据](weather-final-local.md) 与 [最终整合报告](../34-桌面最终工程收尾验收.md)。本补丁仍不可自动应用，真实厂商、正式分发与物理验收未通过。

用户已要求暂停天气相关研发并交本地 Codex。此独立 checkpoint 只保留草案、实际 RED 和接续说明；**可执行产品文件仍是精确已验 OV2 `71b58966ed2aaca93f841468b40a0bef91127ad9` / tree `8605012b28bf22c3edfc4b9d294d0d3e999f1425` 内容，不注册半成品**。不是正式接口切换、不可合并为 WA27 修复、不改主线或日用安装。

## 已保全（未验草案）

- `evidence/ov3-unverified-native-ui.patch`: 新 native catalog/typed Prepare/Commit/Cancel、MemberAuthority + nonce/digest/120s、原 writer 接线草案、已写出的 native publication 回归及原 native 测试迁移、Vue TypeScript DTO/转换 helper 和静态合同。补丁尚未经编译、review 或 GREEN；**不自动应用**。
- `evidence/ov3-unverified-visit-script.vue.txt`：已构思的完整 Visit script 草案（未应用），`evidence/ov3-unverified-visit-template-edit.py.txt`：已构思布局/确认/焦点更新脚本草案。第一次落地因实际闭合为 `</div></Dialog>` 而脚本寻找 ` </Dialog>` 失败。真实 Visit.vue 在 checkpoint 不变。后续 Codex 必须人工审查并完成真实模板/接线，而不是直接复制脚本。
- `ordinary-export-ov3-atomic-plan-20261226.md`：已获确认的原生目录→闭集选择→冻结原生确认→精确 nonce/digest 复验→guarded writer方案。旧 raw payload 路径移除必须与真实 UI/main IPC、smoke 同一候选迁移。

## 实际证据（不是 GREEN）

1. 新独立 Linux headless Rust/SQLCipher harness 从精确 OV2 实际复建，Rust stable 1.101.0；保留实际业务 core / 已锁定依赖基础，未编 Tauri WebView/OCR host。新增旧 writer 负控通过正常原生合成 W12 独立模块存储后，取当前干净 ordinary Session/stamp，却以同样合法 token/nonce 让旧官方 JSON writer 写入已知 W12 marker。安全预期 RED 0/1，实际观测和退出见 `evidence/ov3-unverified-red-evidence.txt`。它不是未经授权读取未知数据，也不宣称防止同用户复制。
2. 新静态 IPC/Visit 合同测试先在原始基线运行，0/1 RED；未提供虚构 GREEN。
3. native 草案、新 TypeScript helper、模板草案均未编译，未跑任何新候选 native/前端/Chromium/Windows 通过。OV2 历史17/17、全量626+4 ignored、Web403/403、build属于旧 tree，不继承为 OV3 证据。

## Codex 本地接续（用户重新授权开发之后）

1. 在 D:/HealthDesk 检查未提交工作，保护真实健康档案及日用版；同步当前 main，不覆盖用户改动。这个独立 checkpoint 可以作为源码材料，不必把其文档历史直接并入 main。精确 OV2 树与新 main 如有变化必须先核对并保留最新文档。
2. 检查本补丁（适用于精确 OV2 产品树），在独立清洁候选 `git apply --check docs/p4/evidence/ov3-unverified-native-ui.patch` 后人工 review/应用，不要单独合并或发布。先完成 `Visit.vue` script 和模板，修复草案定位问题；处理 TypeScript 真实编译错误、Rust borrow/visibility/serde/错误码清单；保留范围、原生冻结预览、print DOM 授权分别解释。
3. 迁移剩余现行生产测试调用面：`p1/smoke.cjs` 的 visitPrivacyGuard，`p1/qa-native-scope-recovery.cjs` 的多成员许可/回收，`p1/web/tests/q4-interaction.browser.cjs` 实际组件 mock，`ordinary-export-ov1-golden.test.mjs` 原来候选未注册断言改为精确原子新ipc/无旧入口。检查所有其他 `prepare_export/commit_export` 及测试不要保留任意 cells fallback。只允许新 DTO 一次迁移。
4. 本轮拟定真实 native 新测试 `ordinary_export::publication_tests`，先运行并排查实际失败，明确拒绝老 shape / W12 marker (JSON/CSV)、合法14类22行四组输出、真实 writer 精确 bytes、取消/同nonce错误digest/120s/重锁/切人A/B/A/同ID不同域/修订/私密及恢复中断。保留真实旧RED证据，不把编译失败当安全验收。
5. frontend 先 npm test、构建、错误码 inventory 同步但不可弱化错误扫描；实际 Windows隔离 SQLCipher/Tauri/WebView2/原生见文件、W12 marker、窗口焦点/小窗/中英深浅/打印明确授权；保留已有正常外发、AI/private/药箱路径。合成通过不证明供应商许可或已上线。完整端到端合格且被用户确认后再合并 main，日用版另行批准。

此 checkpoint 无供应商、真实Key、真实健康数据或网络调用；无完整远端CI。旧道路仍处于已知 WA27 缺口，明确风险和下一批接续，不称修复完成。

