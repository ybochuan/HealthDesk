# B1 F1 · 版本/计数裁决（追加说明，不改旧证据）

2026-12-29｜基于主线 `cae76e58754a0efd96514ecf2ce5a293b0126c17` 实际 CareTasks.kt d9ac92a、CareJournal.kt 92a3784、CareReminders.kt 714bdd3、CareStore.kt e5eb42f、桌面 medication.rs 0d4dcb4 与 alerts.rs 87c5cec。

旧方案 [普通七域同步深化 v1.1](https://github.com/ybochuan/HealthDesk/blob/234b591b08c1f432fedb05e515007f8604f6b848/docs/P5-M6-ordinary-domain-sync-alignment-20261229.md) 和 [F0 合同](https://github.com/ybochuan/HealthDesk/blob/4b06f9c0326f430f4538bd5d772259464d58dffd/docs/quality/m6-f0-contract/README.md) 使用“全journal expected”或 `journal:Int` 表述，相对于桌面per-record方向正确，但应进一步明确：

| 轴 | 当前实际权威 | 禁止混用 |
|---|---|---|
| Android业务Revision CAS: `CareEdit.expected` | **`CareJournal.book.revisions.size`**；实际 `CareBook.apply` 比较其私有 `journal.size`。所有 CareValue 的ADD/EDIT/VOID/RESTORE等业务版本共同计数；某个药物本地记录head另有 `CareEdit.parent`=该记录最后operation UUID。 | **绝不使用 `CareJournal.events.size`**、当前记录history.length、来源桌面per-record revision、授权代次或设置generation。 |
| 现有m6事件存储序列 | `CareJournal.events.size` = 所有Record/Settings/Receipt数量；CareStore append写入现有m6_care_event.seq=after.events.size。 | 物理事件顺序不等于业务CAS，设置/receipt也不是药物事实修订。 |
| 提醒配置/快照代次 | `CareJournal.generation` 起始1，Record/Settings递增，Receipt不递增；Settings.expectedGeneration核当前代次。 | 不当CareEdit.expected、服药状态或native Lease epoch。 |
| 前台ReminderReceipt CAS | 现有 `ReminderBook.revisions.size`；`ReminderEdit.expected` 独立核其收据reducer；同时核generation、scope和当时snapshot。 | 不当业务记录revision、已服药凭证；前台确认/ACK不是服药或库存动作。 |
| Android当前本地访问 | `MemberGate.experiment(epoch)` + native `LeaseArbiter` request身份/foreground/deviceReady；CareStore实际space与前后live检查。 | epoch/权限代次不能伪造成source版本、存储序号或receipt。 |
| 桌面Medication | `MedicationChange.expected` 原生每记录当前version；接收端生成自己的本地操作ID和CAS，源operation与revision另留。 | 不能把Android以上任何计数直接作为桌面expected；未来OD1显式映射仍待。 |
| 计划兼容容量 | 当前桌面Alerts.validate检查rules.len≤100（停用也计）；手机候选读取当前非void DosePlan定义（包含停用），另保留void历史。 | 不把enabled/当日计划数、全部历史event数或药物事实数当100额；不截断、不自动禁用或删历史、不现在开启同步。 |

**本轮真正新负控**：初始加入一个MedicationFact后，追加一个保持提醒总开关关闭的Settings事件。实际现有纯源得到 careRev=1 / allEvents=2 / generation=3；试以2作为下一条DosePlan的expected实际返回record.revisionConflict，以1通过。之后另有记录，给同一药物使用单条history.length=1或当前events.size=4实际拒；正确CareBook大小3和原head operation同时成立才可更正。通知仍关闭、无receipt。在新视图中显示这三轴，且不创建事实或真实命令。

先前F0的`targetCas(... journal, ...)`、旧同步规划中“全journal expected”在Android目的端**解释为业务 CareBook.revisions.size**，而非完整CareJournal.events；旧文档、测试与原证据原样保留，未来宿主实现按此使用真实本机当前CAS，不能让wire自报。这次订正不意味着真实同步或生产配置开放。
