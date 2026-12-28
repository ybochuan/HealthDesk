# HealthDesk CI：草稿快速反馈、合并与发布全门禁（候选）

基于 `f1f0c349f55300429174e9ac24482a07e69c92fe`。本稿只改 CI 策略和测试，不改产品代码、不改变分支保护、不签名/上传/发布或安装日用版。只在独立候选完成静态和合成测试，未运行 Windows Actions，不代表新版提速已证实。

## 触发与允许的结果

|场景|Linux 快速检查|Windows|能否产生可合并的 verify|
|---|---|---|---|
|草稿：仅修改既有 `README.md`、`README.en.md`|拓扑、IPC 默认隔离、Release 来源断言、变更空白检查|不分配|不能；结果名为 draft-preview|
|草稿：另涉及独立原型 `design/v2/style.css`、`design/v2/pages.css`|同上|完整 web-contract Lane，含原型 Edge 和 46 套起的浏览器发现/执行|不能|
|草稿：其它任一文件（含生产 CSS/Vue、权限/档案/同步/锁/CI）、未知或混合|同上（允许名单外不以 diff 空白检查作门禁）|全部五路|全部成功才有 verify|
|任何非草稿/准备合并 PR、merge queue、main push、v* 标签、手动、北京时间约 03:43 夜间定时|同上|全部五路|全部成功才有 verify|

不为普通功能分支 push 启动一套重复 CI。工作中可用草稿 PR，但不要求每次本地提交都推远端。取消仅适用于同一 PR 的旧 run；main、标签、手动、夜间的不同 run 不会因新提交被取消。GitHub 的定时启动可能延迟；合并到默认分支后才会生效。无标签/调度/实际发布被此次提交触发。

## 为什么不会把“少跑”误当“合并通过”

- 不再用 workflow 顶层 path 过滤，未识别路径（包括移动端、配置等）不再默默漏触发。五路是本仓库 Windows 主线的验证，不能代替 Android 专项或手机实测。
- 只有 GitHub 明确声明的 main 草稿、限定 action、PR 的实际合并提交双亲与 base/head 一致，才可缩减。技术实现从当前 PR 的可信基线提取分类器，在任何候选测试前判定；首次接入基线没有分类器，自动全跑。分别核对共同祖先→head 和 base→实际合并树。只接受精确名单、普通 100644 文件的 M（连 A 都不豁免）；新增、删除、改名、权限、符号链接、子模块、大小写/异常字节、未知状态、过大/残缺 diff、未知 SHA/无法确定父代都全跑。无 API 分页/300 文件截断。
- 固定 `verify` 名只用于五路全绿。草稿预览用不同名称，不会以一个 skipped 或绿色预览冒充对 main 的合并批准。Linux 聚合器再次检查事件、草稿状态、目标分支、所有计划结果；应跑 lane 必须 success，未计划的必须严格 skipped；missing/cancelled/failure/neutral/default 绝不视为 success。草稿转正式和 retarget 会重新触发。
- 整个 workflow 删除/跳过、取消或 GitHub 本身未启动时，没有合格证据。私库分支规则此前返回 403，**不是已部署不可绕过的保护**。合并前须核对对应测试合并 SHA/队列 SHA 的完整 verify；若有权限再用仓库规则要求 GitHub Actions 来源的 verify、分支保持最新并审查 workflow/策略变更；不要把 draft-preview/fast 添加为其替代。没有保护时人工守住，不能凭 main post-push 事后绿灯倒认合并。
- 源码、签名、归档、旧版本、恢复、权限、SQLCipher、锁文件、Release 链接/OCR/隔离启动相关断言未删除或下放到夜间。七段原回归脚本逐字节不变。Release 仍在独立临时目录用该提交重建，记录 Cargo 真实 profile/features、源 SHA/tree 与 EXE/DirectML DLL 摘要。v* 上的 verify 是发布**必要非充分**条件，不会签发安装包、产生凭据、代替 D6 实机/签名或授权发布。将来发布流水线必须核对同一个已批准的不可变 SHA 及实际待发包/清单/签名，不能复用另一次构建的绿灯。

## 时长和成本：实测与假设分开

复核旧 [#25](https://github.com/ybochuan/HealthDesk/actions/runs/52097502286)、[#24](https://github.com/ybochuan/HealthDesk/actions/runs/52086646178)、[#23](https://github.com/ybochuan/HealthDesk/actions/runs/52078139947) 单 Windows job 成功，独立日志时间跨度约 73、82、87 分钟。旧 Web 步骤约 11.9–14.8 分钟、候选隔离约 13.9–17.8、默认 Rust 21.6–23.0、P4 25.1–31.3。只说明旧作业里共享预热依赖时的耗时。草稿说明文档现设计只用 Linux；原型草稿只用一个 Windows lane；正式五路用时由最慢任务、并发额度和排队决定，不承诺实际低于一小时。原 Release 曾在 workflow 解析阶段失败，不能拿作实测基线。首轮先记录冷/温两组、各 lane 的排队/执行时间、总 Windows/Linux runner 分钟和费用，按证据再选择优化。

## 后续选择（未实施、未授权减正式门禁）

1. 若完整主线的瓶颈是 Web，先将已证实可移植的 Node 契约、Vue 单测/Vite 构建分离到 Linux，并用同一 SHA 比较通过数、产物清单等价；保留 Windows Edge、真正 Tauri WebView2 与 MSVC/OCR/SQLCipher 原生行为，不能以浏览器 mock 替代。现 Linux 只运行四份不依赖浏览器和外部下载的测试，Windows Web lane 保持原套件。
2. P4 当前最重，但重复冷编译容易更慢。先测包级/子步骤，再决定是否以隔离的 feature 组拆 job；组必须互斥覆盖全部既有断言，校验发现数＝实际执行数。不能开矩阵 fail-fast 后因为某路 skipped 误绿。并发少时不宜继续水平拆。
3. 保留当前只缓存 npm、Cargo 下载的做法，绝不在平台、工具链、锁、feature 之间混用 target、EXE、DLL、Release 清单、签名、OCR 模型。若以后加 sccache，只在可信同平台工具链的非发布编译试点，键含编译器/目标、依赖锁、features、编译 flag/脚本、runner ABI；PR 不向可信缓存写入，release 全部独立重建；不能缓存测试结论。先看命中率和实际账单，避免新增维护成本大于收益。
4. 激进档（需另行批准）：正式 PR 的普通说明文档也减重，最多允许为**穷尽列出的、无消费方的文档**逐文件加入，不是 docs/** 或 *.md。新增 A 是否允许需单独核对；AGENTS、规范、产品/指标台账、注册清单、可执行文档、脚本、锁、任何混合、重命名/删除一律全跑。必须有独立清单覆盖审计、可追踪的明确“文档门禁”而非 skipped success、可靠的保护/同 SHA 证据、夜间回归及回退。本候选没有把它用于正式 PR。

## 验证/回退

- 独立 Linux 临时目录：先见新策略缺失 0/5，加入分类器后 5/5；主拓扑的旧断言也如期 2 红（仍要求五路无条件与旧聚合），改为更严格区分草稿/正式。实际 Node 24 的 `node --test p1/ci-tier-policy.test.cjs p1/main-regression-split.test.cjs p1/gap01-release-gate.test.cjs p1/release-provenance.test.cjs` 合计 25/25，actionlint 1.7.7 exit 0。实建临时 Git 历史验证删除/改名/双亲/头不一致/混合等拒绝按轻项；逐个运行真实聚合脚本，对错误/取消/跳过/缺失、草稿结果冒充正式验负控。
- 尚无 GitHub 实跑、缓存命中、账单或受保护合并演练。建议一次真实五路里程碑运行，再挑隔离草稿→转 ready 检查两个不同 check 名、同 SHA 上的真实行为。若风险出现，保留 `f1f0c34` 五路完整候选作回退；不通过减少断言修复红灯。

参考：[GitHub 事件](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows)、[必需检查的 pending / skipped 与 merge group](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/troubleshooting-required-status-checks)。
