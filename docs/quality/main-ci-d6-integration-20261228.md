# D6 主线与 GAP-01 分层 CI 的独立整合候选

- 主父：`f0fdf662cdf2a6f7d884f5fd4af4bf9efdcb3b88`（tree `327d35abf3bcb9517c23654fe06e2d9eedaacfb0`，D6 热更新专项已合、用户明确日用版暂不构建/不更新）。
- 第二父：`111fd9eee6eeaf47128f625bfc7da5bd7e5d2f9d`（在 `f1f0c34` 五路并行候选上加入严格草稿快检）。
- 共同祖先：`60c81e0c5292b1539a0c7206244ca6dab2437584`。两边分别 18 和 5 个新增提交。相交文件仅 `PROGRESS.md`；CI 的24个其它文件直接采用冻结 blob，原主线 D6 全部其它文件保持原样。不动 main、不动原候选、不打开 PR、不触发 CI、不调整保护。

## 范围与冲突

- PROGRESS.md 只在原文件头增加整合条目，将旧 CI 候选新增的连续段插入 D6 新段之后、共同历史之前。程序移除新条目和旧 CI 段后得到逐字一致的 D6 主线文件；也保留原 CI 的新增段及全部共同祖先正文。
- family_backup.rs：主父与共同祖先同 blob `110014e3f779b67de019f4049b3aa136974477a4`，CI blob `62fdfebb133a42e034086c0257816d56a1d57309`。仅将已有两行注释换为四行，避免误称 Windows 断电耐久性已证明；其余所有行逐行一致，无行为变化。
- D6 产品信任边界、签名、下载与更新文件、依赖冻结锁、错误码及工具证据原样保留；工作流不增加真实更新功能。仍需独立完成实际更新后的档案对账、清理与其它剩余验收，不因 CI 变动宣称完成。
- CI 工作流/脚本/合同/预检与第二父一致。正式主线、非草稿 PR、merge queue、v* tag、手动、夜间全跑；草稿快检只允许四个明确路径的既有文件修改。原始七段验证、64 个精确编译隔离负控、五 lane fail-closed 聚合、真实零 feature Release provenance 不变。后续讨论和所需实证见[原并行方案](main-ci-parallel-split-20261228.md)与[分层方案](main-ci-tiered-preview-20261228.md)。

## 实际整合复验

在独立 Linux 临时目录，复制并比对每个测试输入的 Git blob（CI 脚本取第二父，handler 源码取主父）；使用 actionlint 1.7.7，Node v24.24.0，Python 3.12.16。

- actionlint：实际退出码 0。
- `node --test p1/ci-tier-policy.test.cjs p1/main-regression-split.test.cjs p1/gap01-release-gate.test.cjs p1/release-provenance.test.cjs`：25/25，0 fail，包含完整旧断言和分层负控。真实新主线的 Rust handler 文件静态解析 IPC 236=172+64。
- `PYTHONDONTWRITEBYTECODE=1 python -m unittest discover -s p0 -p 'test_evening*.py' -v`：11/11；仅合成文件/Git 仓库、SDK 夹具、APK/日志，不代替物理测试。
- 实际读取的核心输入：workflow blob `0dfceee5f3740c0cc788e4810b52157c61ae8388`，main.rs blob `6618a018daeed364e5ace82601828db67105b5ea`、smoke `c6bc7e2f81cd77b7a6d4c351018ff7dd3e3417a3`、policy `71166c70f3506282c2ec407495e171271d48e168`；核对 14 个测试输入全部精确一致。

## 待验与后续

保持原主线已启动的 #29 独立记录；它不是新 workflow 的证据。这次不假设现网有 branch protection、缓存命中或已实证提速。等待负责人统一安排一轮新 PR 完整 CI，核对五路和聚合以及候选 SHA/tree，留出真实 Windows Release 可能仍较慢的空间。先不要重复手动触发或把 doc/preview 标为合并通过，也不改变此时 M5/M6/M7 优先的本机计划。本次不构建、安装、签名或发布日用版。
