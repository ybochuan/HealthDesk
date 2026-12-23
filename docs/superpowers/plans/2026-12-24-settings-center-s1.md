# HealthDesk 设置中心 S1 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 独立设置中心视觉壳层、十类导航、跨分类搜索和安全返回，不引入未实现功能或新原生命令。
**Architecture:** Vue 独立 SettingsCenter + typed descriptor projection；Desk 保留原有业务组件和原生命令，先通过接口 slots/props 连接。正式设置入口在 S2 迁移等价验证后才替换；S1 可在隔离候选的纯合成页面进行验证。不要另造 native 权限层。
**Tech Stack:** Vue 3 / TS / TDesign / Lucide / Vue I18n / v2.css；Node 24 test runner；Tauri WebView2。
**Spec:** [v1.1](../../29-设置中心专项重构方案.md) / [registry](../../settings-registry.json).

## Global constraints
- 同一个 main window，保留窗口控制、托盘和锁定；无冗余 breadcrumb、头像占位；无真实或演示假数据。
- 216 DIP 目录，宽窄响应式，独立滚动；min-height 48/44，行允许增高，12 间距；共享颜色、Kaushan 仅字标、中文/英文、减少动效。
- 现存权限、原生 schema、升级签名/退出门槛不改。正式入口尚未迁移时不删除或重复现有对话框。
- Registry 只设计描述。新增/预留/候选不表现为可用动作；所有私密名称、计数、原始设备信息不索引；账号/成员状态消失时清空搜索。
- 无非必要依赖、外链加载、健康数据 localStorage、外部网络请求和自动升版。

## Review focus
1. 真实 capability 未启用但搜索关键字命中候选：不能展示操作及私密模块名称。
2. 切成员、锁定、关闭搜索：不复活旧选中项/旧焦点/敏感数据。
3. 853×480、长英文、125% 字号：标签/动作不裁切或横向溢出；窄布局选择分类可达。
4. 通知中心直接跳提醒设置：既有焦点可恢复，旧提醒编辑未经迁移保持原路径。
5. 更新禁用与已登录：未触发网络命令、无自动注销，可安全回到 Gate 的原更新流程。

### Task 1: registry projection & search contract
Files:
- create `p1/web/src/settings-registry.ts` and `p1/web/tests/settings-registry.test.mjs`
- extend `p1/web/src/messages.ts` with settingsCenter.* zh/en (existing global keys retained).
Interfaces: `SettingSectionId` 10 literal union; `SettingScope='local'|'account'|'member'|'private'`; `SettingCapability={signedIn:boolean,familyReady:boolean,privateEntry:boolean,r3Candidate:boolean,programUpdates:boolean,referenceConfigured:boolean}`; `visibleSettings(caps):readonly SettingDescriptor[]` includes only S1 reviewed public description/actual mounted entry. `findSettings(query,locale,caps)` normalizes NFKC whitespace/lowercase, searches titles/alias only (never dynamic values). Stable ID + section, no token, no dynamic medical data.
- [ ] RED: run `node --experimental-strip-types --test tests/settings-registry.test.mjs` from p1/web; tests require 10 unique ordered categories, no duplicate IDs, English/Chinese aliases including theme/OCR/password/update, no hidden private/disabled candidate match, empty/whitespace search reset, no capabilities inferred from query.
- [ ] implement a reviewed projection from docs/settings-registry.json into TS (design-only entries exposed only as explicitly labelled non-actionable informational text, not controls); no runtime importing arbitrary writable data. Consistent keys; private-capability state is supplied by existing native authority, not localStorage.
- [ ] GREEN run targeted, full npm test and type build; commit registry+tests+i18n only.

### Task 2: compact UI components and shell
Files:
- create `p1/web/src/SettingsCenter.vue`, `SettingsNav.vue`, `SettingsGroup.vue`, `SettingsRow.vue`, `settings-center.css`.
- create `p1/settings-center.browser.cjs` following repository browser regressions and a test-only fixture, not a production demo mode.
Interfaces: SettingsCenter props `capabilities, initialSection?:SettingSectionId, locale, theme`; emits `back` and `open-existing` with stable non-sensitive target; no native invoke in generic SettingsRow. SettingsNav receives static section IDs and filtered result list, emits section and selected descriptor ID. Row uses actual state passed from parent or read-only unavailable copy.
- [ ] RED browser fixture requires all ten navigation routes, query and selection focus, Esc, scroll independence, each group scope, focus visibility, read-only unavailable entries, no legacy breadcrumb/demo labels, no hard-coded real-looking values.
- [ ] implement shell using shared v2 tokens: directory width216/196, independent overflow, content max980, 12 group spacing, 48/44 height; 760 and 520 thresholds per spec. No style changes to login/workbench.
- [ ] add responsive tests 1440×900, 1280×720, 853×480, 720×480; en/zh, light/dark, keyboard only, reduced-motion; no whole-screen or right-pane overflow. Search category/row focus, no-result and fallback. Keep app render and memory independent. Preview actual screenshot on available Chromium; Windows WebView2 separate.
- [ ] run tests/build and fixture, evidence + screenshot; don't claim actual Windows results based on browser; commit.

### Task 3: safe integration contract for S2
Files:
- inspect `Desk.vue:130,459,565,645–679,1059–1099`, `WindowChrome.vue`, `App.vue`, `Gate.vue`, `DoseReminders.vue`, `MedicalReferenceUpdates.vue`, `program-update.ts`.
- write `docs/30-设置中心入口迁移矩阵.md` enumerating exact existing action, capability, authority and target section.
- [ ] Before replacing entry, test actual workbench settings and reminder direct entry with old P2Dialog, custom and back focus. Review state preservation: active page, date, target, unsaved draft, cabinetPublishing/sheetSaving/busy blockers.
- [ ] Plan S2 with Desk-owned settingsOpen overlay using inert background (keeps existing page/draft refs) and focus restoration only after real native validity. Native lock tears down Desk by token, invalidates sensitive contents, no rendering from stale response. Notification center routes to notifications and existing doseTarget without duplicating rules. Existing settings and family actions continue until migrated individually.
- [ ] program version only from app_update_info; capability may be false. S1 must never invoke app_update_check/download/install or auto logout. S2 uses existing signed-out-only Gate route; native guards unmodified.
- [ ] confirm old entry remains usable and S1 test fixture does not enter normal Vite build; update PROGRESS, separate stage review prior to replacing active entry.

## Verification commands
Node 24: `cd p1/web && npm ci && npm test && npm run build`. Browser harness on chosen isolated fixture: `node p1/settings-center.browser.cjs` from root with existing Playwright setup. Use synthetic IPC only. Run `git diff --check` and error-code --check; do not mark Windows or release passed until separately observed. After S1, deliver screenshot set and exact commit; do not merge or install daily release.

## S1 执行记录（2026-12-24）
- [x] Task 1：静态注册表 66 项、十分类、独立 settingsCenter* 文案 key、权限可见性和搜索。 targeted RED（缺模块；descriptor 冻结/伪造、文案冲突）→GREEN，10/10；全前端 264/264。
- [x] Task 2：独立 S1 Vue 壳层与主题预览、程序更新状态卡、5 组真实 Chromium PASS。发现并解决全局 header/aside/button 样式泄入、中文标题冲突；主题预览测试从 0/3 RED 到 3/3 GREEN。实际生产入口维持原样。
- [x] Task 3：[S2 迁移矩阵](../../30-设置中心入口迁移矩阵.md)，旧 window-shell 4 组与 program-update 5 组通过；modal-keyboard 1 组仅 Chromium 临时 runner（无 Edge，完整 Edge 12 组待）；生产 Vite build 通过，检查 fixture 未打进 dist。
- Ruling：项目本身平铺语言资源，使用 settingsCenter* key 而非嵌套命名；现有 scTitle 是安全卡，保留。
- Ruling：浏览器用例放项目长期惯例的 p1/web/tests 目录而非根 p1，命令 `node p1/web/tests/settings-center.browser.cjs`；生产 Vite 不增加 fixture entry。
- Ruling：云端无 Chrome/Edge，Playwright 下载失败后用临时安装的 Chromium npm 浏览器包（未改项目依赖），证据仅 Chromium；未声称 Windows 或原生升级通过。
- Ruling：S1 只完成壳层且真实入口保持，S2 才连接现有并替换；UI 的待接入行不是可用功能，已被设计规定禁止虚假状态。
- Final review：本次独立实现自审，跨权限、发现候选、程序退出门槛、组件主题、作用域冲突、UI fixture 未进正式构建；未使用额外代理。Windows 实机及 D6 发布独立保留。
