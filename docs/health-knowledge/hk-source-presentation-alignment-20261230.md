# HealthDesk 知识库双端来源展示精简与字段对齐 · 静态承接清单

2026-12-30，按自用阅读界面不另行设置版权分类、统一展示来源归属和原文链接的偏好复核。**仅设计及静态源码证据，未实现本次 UI 改造、未运行 Windows/WebView2/Android/CI、未改变许可或医疗审核状态，不把未完成内容标为可发布。** 已经形成的 HK4 原稿仍属于编辑审阅目录。

## 1. 冻结输入与现状

核对 HK 候选原 `79ea0f13bcd1b924bb331a5e100b921c829187ae` 到工程 [c548ecf](https://github.com/ybochuan/HealthDesk/commit/c548ecfd1182feceb8a51d95746b7fb0658a3455) 与来源核查 [a6e9da1](https://github.com/ybochuan/HealthDesk/commit/a6e9da133df33d4e62db24d71ea93f5b38c67912)。远端 compare ahead2/behind0 只含 HK4 目录五文件更新，以下 HK1/HK2/HK3 产品候选源码未变。

| 层次 | 确切源码与 Git blob | 已有能力及缺口 |
|---|---|---|
| HK1 统一元数据 | `p1/core/medical-reference/catalog.json` f83bbc197c23899e39a7b74947315265439273b7；`knowledge.py` e092601179c7135c56e518047c07709e47cd48e4 L28, L68–94；`test_knowledge.py` d3dcc666fbc606cb3130dd87c7ed4b10a2e5263e | 34个原版来源保留 ID、中英题名、发布机构、版本字符串、URL、定位；独立 sources.evidence/distribution/stage 与 sections.status/confirmed_locator/clinical_reviewer。现有分发全部blocked，5段rights-hold内容不进入正文展示，88段pending仅工程阅读。`version` 多为“网页版；内容包1”，不能当作原文发表/更新日期。 |
| HK1 来源审查证据 | `docs/quality/medical-reference-source-audit-20261229.json` 19dbaa140138f6d903cee32f10e1f1ef549fe100 | 9个初核记录有 `checkedAtUtc`；余25个由HK1填充 `attempted`（其中23仅核题名、2不可得），原日期并非独立医学审阅日或网页更新时间，不能混淆。 |
| HK2 桌面候选投影 | `p1/web/hk2/project.py` 871b8ea140e617829a58a8f28dd572946787f535 L15–30；`catalog.ts` 7be79018cbfb6e5874a068ec61fb24c0c80f014b L1–10；`p1/web/src/medical-reference-view.ts` 553ffeaf3cbd333bc1f5a725fafd5ad1957cd306 L7,L18–19 | 读已有HK1 metadata与stage，忽略源evidence时间。保持holds不进入段落，并区分hold/pending/demo。 |
| HK2 桌面候选 UI | `p1/web/hk2/Reader.vue` 750ca11027c5ca8bbe2c43848b4c0cce701cf870 L102,L113–136,L155–168；`copy.ts` 3829688c9ccc61e5bfb72dfe33e0f5abb2fe327c | 已有离线标识，来源中英题名、publisher、version、locator、URL（只读文本）；重复逐来源分发状态和检索版权hold类别。已有来源选择及独立正文导航应复用。 |
| HK3 Android 候选数据 | `mobile/hk3/src/main/kotlin/org/healthdesk/hk3/Catalog.kt` c88b4120db9f0a0aa58b0558c060eba28da85bf4 L14–19,L54–73 | 同一HK1包、同一来源元数据，读取distribution并强制blocked，但没有投影evidence日期。章节查询明确只限pending/synthetic。 |
| HK3 Android 候选 UI | `ReaderActivity.kt` 612beab09b5c16da7e5e1f44cc9ca23de23cfe34 L159,L197–215；`Labels.kt` dde2416fbdcc2d8d3b7ccbae86e01cffc943a347 L8–9,L18–28 | 已有离线标识、来源详情展开、双语题名、publisher、version、locator、URL（只读文本）。没有版权分类筛选，但逐来源重复分发标签。正文待审核和不可读提示已存在。 |
| V1 既有读者 | `p1/web/src/MedicalReference.vue` b55c311ee816b0666af5edb49abf55f29b246958 L270；`medical-reference-view.ts` 同上 | 已有HTTPS安全URL校验与只读输入（聚焦选择）。不改旧V1协议或把链接转为自动联网操作。 |
| HK4 第七批 | `docs/health-knowledge/hk4/seventh.json` 34b0961781fa0d60bd41126a6e61bd13d8494e8a；[seventh-source-check-20261230.md](https://github.com/ybochuan/HealthDesk/blob/a6e9da133df33d4e62db24d71ea93f5b38c67912/docs/health-knowledge/hk4/seventh-source-check-20261230.md) | 原稿具有source title/publisher/pageDate/url，publisher.region与rightsLocator等审核线索。第七批11源已作官方元数据核查；尚未接入读者，154篇草稿不等于可发布内容，医学/编辑/双语/权利审核通过0。 |

## 2. 本轮只应精简展示层的目标

**一套双端来源摘要；默认阅读流程无新的版权筛选、额外授权按钮或其他必经操作。**

```text
来源标题（当前语言）
发布机构/归属 [地区仅在原来源明确时可选]
版本 / 原文日期（已有真实证据才显示；不明则显示待核/未知）
原文链接（沿用目前只读展示，必要时显示定位信息）
```

- HK2：保持已有“来源与版本”和来源筛选，移除仅用于用户界面版权hold分类的筛选选项和重复版权分类徽章；来源与正文都以普通阅读路径展示，不改变来源检索、正文缺失或合成样例的真实状态。HK3：复用已有“关联来源”展开及详情布局，不新增版权筛选；与HK2使用相同中英语义。
- 状态提示只在适当层次显示一次：当前独立候选仍为离线工程预览、正文未审；不可读条目明确显示“正文暂不可阅读，待复核”，不因此显示被隔离的原文；征求意见稿等影响来源真实性的必要事实继续提示。保留真实医学、数据及分发状态及其审核记录在后台，既不隐藏对安全判断必要的状态，也不把内部许可分类搬入日常分类导航。
- **时间口径**：`sourcePageDate`（仅明确原文日期时，另注明发表、更新、审阅或页面日期的真实类型，未知不得造值）与 `version` 分列；`checkedAt` / `attemptedAt` 只在确实有来源核查记录时作为核查日期显示，不替代原文日期或专业签核。HK1从已有evidence只读投影已记录日期，HK4未来仍先走审核接线批准。现阶段该字段只作设计，未改变DB或任何旧元数据。
- 保持当前URL只读展示行为，不新增外链跳转/联网/权限/自动读取。在已有可复用HTTPS校验合同下，当未来用户明确需要直接打开链接时，另行评审外链边界、URL安全和显式用户动作；本轮不开启。来源机构归属不是背书。
- **后台不变**：sources.distribution, stage, evidence, sections.status, confirmed_locator, clinical_reviewer, 冻结hash、撤回/回滚、releaseApproved及HK4四项签核不得删除或绕过。旧34来源及5段rights-hold保留；不得将HK4草稿、未知来源、未核临床内容改为approved或写入产品/公共/更新包。自用与简化显示不等于分发许可。

## 3. 承接顺序及未执行验收

1. 先从原HK1相同数据输入定义窄的只读来源显示投影，兼容现有 source 类型、只补必要可选字段；以真实source metadata和evidence核对双端结果，不重建重复来源、推断机构/日期或变更存储协议。当前不增加生产接口。
2. 在独立HK2/HK3候选分别调整来源摘要及列表显示，保留已有hold内容排除、审核/离线提示及撤回清空。精简现有HK2版权筛选和标签时，相应更新旧UI断言，不改底层安全判定。
3. 复跑既有HK1 schema/冻结包/拒绝分发批准/hold段排除；补充合成正负日期场景（明确的pageDate、仅version、仅checkedAt、仅attempted、全缺失；核查日期不得伪装原文日期）、统一题名/归属/定位/URL、未知值与离线提示。校验保持来源ID/段落关联与数量，不能把origin来源变成其他来源。
4. 既有 UI 门禁修订必须真实验收：`p1/web/hk2/browser.mjs` d218620833ebc2fc1ce2423b10b312a2409c4264 原有 `[data-status-filter]` hold 筛选与34源/草稿/页面布局断言；`mobile/hk3/src/androidTest/.../ReaderTest.kt` df6919690ac4c62dd8d71c50eb86b8afcd097770 原 `Distribution blocked` 实际显示测试。改为核对统一摘要、唯一必要状态提示及hold正文仍不显示；不得以移除UI标签等同删除原安全测试。保留原有离线零网络、权限、撤回、前后台清除、语言主题、无历史记录、折叠/分屏待验及无障碍检查。
5. 此文仅给出实现及验收清单，未运行上述新契约/测试或整合HK4；后续接线和正式发布仍需用户要求及既有证据门槛。

