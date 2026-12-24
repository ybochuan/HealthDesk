# S5 Settings Center legacy entrance closure

> **For agentic workers:** Use superpowers:executing-plans. Steps use checkbox syntax.

**Goal:** One member settings surface, retaining all existing authority and explicit candidate gates.

**Architecture:** Keep SettingsCenter, the existing native lifecycle, and independent dialogs for private authorization, backups and medical reference. Remove the duplicate settings modal, its backdoor and dead styles only after mapping each action. Route legacy desktop smoke assertions through genuine settings controls rather than adding test-only production interfaces.

**Tech Stack:** Vue 3/TypeScript, Tauri 2, Node 24, Playwright/WebView2.
**Spec:** docs/30-设置中心入口迁移矩阵.md and docs/31-设置中心集成验收及冻结.md; main 681f409.

## Constraints
- No new native IPC, schema or health records; no updater network or installation while signed in; candidate gates, separate credentials and notification write semantics unchanged.
- Retain physical Windows/D6 and rollout gates. Test synthetic data only. Preserve 66 item registry.
- Preserve actual notification, language/theme, private entry, reference, member backup and navigation semantics; no legacy selector alias in production.

## Tasks
- [x] RED: assert the old route, compatibility link, old copy and desktop smoke references are absent while the real settings path is present.
- [x] GREEN: remove modal and compatibility route, make closeSettings callback-only. Keep normal entry, deep link, guarded navigation and focus.
- [x] Migrate desktop helper/category selectors, all specific tests including private candidate and reminders; preserve functionality and assertions, independent dialogs untouched.
- [ ] Update production browser tests to assert no duplicate settings and equivalent reminder/update/privacy boundaries. Rebuild, run complete Node scripts, Edge suites, native settings and D4/D5 smoke; preserve all failures.
- [ ] Update PROGRESS and migration docs, commit isolated branch and run Windows CI before main or daily rollout.
