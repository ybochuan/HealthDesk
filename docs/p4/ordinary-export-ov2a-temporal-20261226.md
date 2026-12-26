# OV2a · 睡眠、活动、作息原生投影（10/14 类）

基线 `2e29b09e8cd2900187a80571eeec37bfe6b34db5`。此独立候选仅补齐前三域，剩 episode/encounter/medication/reaction 四类仍拒绝。没有 Tauri IPC 注册、没有新permit或发布文件，原正式通用writer未改，WA27仍待全14类及原子OV3。

- `sleep.rs/activity.rs` 新增内部只读投影：先通过同一 native domain validate，按真实事件操作维护当前 row/revision、source import/link/attach、select、undo、void/reinstate 的 lineage。当前 row 本身取实际 native event payload，源类型由对应 lineage event 的 native presence，拒绝有效值不一致或失效引用，不读CSV/TCX原文件名、设备ID或原始文件。保持真实 frozen offset的持续分钟、源日期归属与稳定排序。
- `routine.rs` 只读派生取实际有效 plan operation+version、weekday/weekend规则、当前明确选定或唯一有效主睡眠、wake day。校验复合 rowRef（日历日、plan、sleep、选源操作/版本），容差计算采用原业务墙钟而非系统当前时区；夜间跨日真实时长由睡眠独立投影。
- `ordinary_export/temporal.rs` 对齐原生产 `visit.ts` 生成 CSV/TCX 标签，活动 distance/steps 空值省略、字符串真实0保留；sleep按wake day，activity按start day；routine沿用选中睡眠关联编号。原OV1日常/lab/follow、写出encoder、公式和scope复验保持。原来的未实现类型测试现改为仍未实施四域拒绝、已支持类型不存在记录则冲突，不把不再正确的“sleep无实现”期待当负控。
- 真实Vault fixture用已有原生业务命令生成睡眠CSV/link/select、额外import→undo、TCX attach/select/undo、新TCX导入、同有效日作息两版本与显式选睡。实际合成 Session 投影经现有 `visit.ts/messages` 生成4份中英实名匿名golden，各6条；未导出密码/token/profile，源标识完全 synthetic。该golden文件用于Rust和TS双向逐行对照。

## 实际证据
原生 fixture dump 1/1；RED 两候选用例2/2预期失败；GREEN及原OV1全定向12/12；修正仅尾部空白后再跑12/12；sleep手录1、CSV源2、activity手录1、TCX源2、routine1，7/7原领域用例。真实Linux Rust/SQLCipher；原 headless 不含Tauri/OCR宿主和唯一OCR专测（原锁依赖子集），不是Windows实机。Node golden对照3/3；官方error-codes --sync/--check 104/26不变，仅非错误标识524、出现1527、136文件。未执行真实供应商、用户数据、Windows/Tauri、完整远端CI；完整本地库/前端矩阵待其余四类合成整合后统一跑。

[原始命令摘要](evidence/ordinary-export-ov2a-evidence-20261226.txt) · [真实合成源与四份golden](evidence/ordinary-export-ov2-temporal-golden.json)。

后续 episode/encounter/medication/reaction：保留病程裁剪、父症状、指令 operation 绑定和各原文可选字段；全14类验证后再执行OV3原子IPC/许可/写出迁移，不能部分生产启用。
