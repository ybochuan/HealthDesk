# HealthDesk 健康知识库 · 参考性声明与来源不确定性备注
2026-12-30 19:33 CST · 用户确认：知识库仅为参考，无法确定日期和来源时加备注；有问题咨询专业人员或机构。

本决定细化 HK4 审阅和 HK6 双端阅读器的内容边界，不改冻结稿、已存报告参考区间/异常标记、应用数据或当前发布门禁。

## 统一中英文提示（桌面与手机共用语义，各自程序独立）

**中文：** 本知识库仅供健康科普与资料查阅参考，不作为权威医学结论、诊断或治疗依据，不能替代专业医疗意见。如对健康状况、检查结果或内容有疑问，请咨询合格的专业人员或医疗机构。

**English:** This library is for general health education and reference only. It is not an authoritative medical conclusion, a diagnosis, or a basis for treatment, and it does not replace professional medical advice. If you have questions about your health, test results, or the content, consult a qualified health professional or healthcare institution.

入口页展示简短提示，正文末尾或来源面板保留全文；默认非弹窗、不反复打扰。体检报告原参考区间继续仅按报告显示，不因知识条目形成自动判断；对个体紧急情况不以知识库替代专业帮助。知识库不输出个人化用药、诊断或临床阈值结论。

## 来源备注（简单、可见，不凭空补数据）

| 原始情况 | 中文显示 | English | 内部处理 |
|---|---|---|---|
| 原页未标日期 | 原网页未标注日期（核查于 YYYY-MM-DD） | No date shown on source page (checked YYYY-MM-DD) | 原日期字段 null，核查日单独保存；无真实核查日就显示“核查日期待核实” |
| 日期性质不明 | 原页日期 YYYY-MM-DD（日期性质未明确） | Date shown YYYY-MM-DD (date type unspecified) | 保留原精度；不推断是发布日期、更新日、复核日 |
| 来源无法确认 | 来源待核实（核查日期/已知线索） | Source not yet verified (check date/known information) | 保留原URL/题名/已知线索和失败原因，不假定权威身份；未确认不能被视为事实依据 |
| 地址变动 | 原链接及现官方链接（核查于 YYYY-MM-DD） | Previous link and current official link (checked YYYY-MM-DD) | 历史引用、原摘要保留，证据另行追加 |
| 来源存在明确复用限制 | 当前参考资料待替换或许可确认 | Reference pending replacement or permission | 冻结内部审核记录保留，不把受限来源内容入包或分发；用有适当权利的独立出处和原创科普替换 |

不在普通 UI 显示复杂版权分类。已确认来源仅展示机构、名称、原页链接、日期/版本与必要备注；后台仍保留原始归属、权利线索、审核证据。

## 内部参考库入库原则

- 单纯缺来源页日期、日期性质未标出或来源暂待核实的**元数据缺项不单独构成阻塞**：可注明后登记内部参考台账，保留为参考性质；来源不明不等于权威确认。只要信息真实性或医学依据尚未确认，不宜以确证的医学结论向读者呈现；高风险临床内容仍待核实，不自动判读。
- 备注/声明不等于逐篇临床审核或版权授权。明确受限来源须替换或独立确认许可，不依赖免责声明；所有真实审核状态仍由实证决定，不能把机器校验当通过。
- 既有 HK4 237篇稿、474段摘要、160原页和四类签审0，此文不批量提升为已通过或已上线。后续可以先建立内部参考库索引和备注字段，实际正文入库按范围、许可、内容安全及包验收决定。禁止把参考索引接入个体分析、共享健康记录、秘密记录或自动意见。
- HK6 实际落地与验证：在 Windows 和 Android 各自只读知识阅读器中核对中英提示一致、缺日期/来源待核实备注可见且不隐藏真实状态、变体布局和深浅主题，不因提示触发联网/自动诊断。合成候选先走既定包/读者门禁，不修改生产、真实数据或日用版。

本次仅独立设计与政策口径留档，新代码、读者提示实装、内容入包及实机验证尚未执行。
