# HD-INT 桌面六类型承接门禁：只读、合成候选

基于六类型提交 `10150133290f2c69fe38ac3abed83a0539ee2b26`，审查桌面最新主线 `f0fdf662cdf2a6f7d884f5fd4af4bf9efdcb3b88`。实际使用的 7 个桌面源码/测试夹具 Git blob 在这两个提交完全一致；原桌面 Cargo.lock 的 Git blob `91277cf601e0b3e3492157a310604b8ac5ce92fc` 也完全一致。仅新增此目录；不改桌面/手机生产实现、R0、主线或原 P2 候选，不新增 IPC、数据库、授权、网络、生产收发与正式协议。

## 以当前实际桌面代码为准

|源码/位置|当前职责与不可越过的边界|
|---|---|
|`p1/core/src/ingest_contract/r0_shared.rs` 29–80, project_batch|R0 schema_version=1、未知字段/类型拒绝，解析既有 weight/sleep_session/daily_steps；手录专用 namespace `android.manual.weight` 在 device policy 下才允许，必须 device_bridge、external_id、revision、zone/offset；其余 fixture 仍仅为候选/合成通道。不要把血压、体温、运动 Session、CGM 等伪装成体重/步数。|
|`ingest_contract.rs` 104–138,141–232|实际 R0 parser、原始十进制字符串及 canonical digest、R2 .hdi 包整批校验；不会因某一条有效而部分接受错误包。|
|`accounts_device.rs` 131–155,509–570|native binding 授权白名单、证书身份、期限、成员 access_epoch、status 和代次；实际新源没有真实 grant。|
|`accounts_device_ingest.rs` 8–50,102–165,229–259|绑定只可在当前已开的成员 Vault 操作；账号 IMMEDIATE、成员 guard/epoch/grant 验证、成员 IMMEDIATE，确认前再查 live grant；本地历史回执只能由本地 holder 在其成员上下文查找，异常/缺失不证明未交付。|
|`r3_delivery.rs` 152–248,364–391,405–499,501–550|source/capture/mode/metric 以及已授权时间窗核验，使用 native 现有对账和确认 ticket；ticket 单次使用。先工作窗口及 guard/gate，再 validate_device 和 check_batch，之后读 receipt/加入 pending，确认在成员事务中调用 ledger commit_tx 并最终提交。现 R3 的 toUtc 毫秒上边界为 inclusive，转换成 R0 半开 end_exclusive=max+1 时必须做安全加法；新候选本身半开，不隐式双重加1。|
|`ingest_ledger.rs` 284–398,462–615,621ff|事实 namespace 按 native account/member/binding partition；回执另含 generation。原历史批与 digest、投影、位置复核；同身份同内容不重写、不同且严格增加 revision 才修订、冲突拒绝；事实、回执、头链与单次授权消费同事务完成。仅真实事务提交才形成已提交的匿名回执。|
|`ingest_ledger/projection.rs`|只核对既有三类冻结投影；不随时区库更新改写历史日期，只有旧体重的已有 kg 表示转换，不支持六种新类型。普通 Entry 也不能容纳连续样本来源与测量上下文。|

## 新增的执行门禁

1. `check.sh` 将 7 个 SHA256 锁定的真实主线源码/夹具复制到临时目录，构建独立纯测试目标；`harness/lib.rs` 装配实际 `ingest_contract.rs`（包含实际 R0 reader 和原测试）与实际 ledger projection 函数。后者只在测试适配器引用原函数，错误码仅映射用于成功/拒绝断言，不宣称测试了真实 ledger 故障语义。既有 R2/R0/M3 六个 Rust test 原样运行。
2. `handoff_tests.rs` 4 个新 Rust test，实际拒绝六类型、运动 Session、CGM 序列冒充 v1 payload 或既有投影；未知协议版本/新增成员、授权、源、序列字段/重复身份/非法修订拒绝，混合前有效后无效的批整拒；原手录体重原字面值、真实既有 digest 和 R2 与 device 路径区分保留，篡改冻结投影的日期、版本、值和耗时全部拒绝。fixture 文件路径仍通过。
3. `review_plan.rs` 7 个新 Rust test。它仅是未来在**已独立完成 P2 原事实 typed 校验、native 授权之后**的只读预览合成设计；输入 `local-preview-only` 是测试标签，绝非新协议。值只是不可变合成事实证据，不是生产数据转换/解析器。整个批 source（含账号/成员/binding/provider instance/issuer）+epoch/generation+前台本人许可+范围+稳定 client/revision/ID/样本序列检查通过后才调用只读 history；19 个权限/身份/未知协议/端点/乱序/重复 ID 负控分别确认 history 查询次数为0。另6个 ID/版本/超限/缺值负控也为0；读取不可用返回中性 REVIEW；不提供此前成员/未授权窗口的关系。最新事实 key 不含 generation、回执 key 包含 generation，隔离重绑定来源；严格同 client/kind、版本递增才预览修订。任一事实冲突只返回整批 REVIEW，不返回部分标签。已看见历史合成证据仅本地 Seen，不是 ACK；没有持久化、发送接口、生产网络或公开状态。这个规划仍是两程序独立、只对齐数据与未来权限协议，不共享主数据库。

此规划不替代 P2 的原 UTC/offset/zone、测量方法、质量与字节限制等完整校验。样本稳定 ID、原值、时刻、单位应永久保留在原始 typed 事实模型，预览只接收可信校验结果；目前使用简化的毫秒窗口与 opaque 合成证据比较练习，不声称依据新记录已经完成真实 data model、跨源去重、原生签名、不可逆 receipt 或恢复。

## 三阶段承接下一步（尚未开发）

- 采集端：第三方 SDK/BLE/导入独立适配、可信设备 handle/绑定，提交 typed 原事实与授权窗口（HRS 接收时钟不同于测量时钟；CGM/运动样本不得拆成普通点）。M5/M6/M7 继续独立验收。
- 手机端：自身加密持久化、版本、授权撤销、队列和原始证据管理；预览与正式发出严格分离。新版本交换合同须经桌面/手机 Rust/Kotlin 同向量验证并另获授权。
- 桌面端：先设计独立本地 typed 原事实、重复与修订、连续样本/Session、数据来源与显示投影、历史导入及恢复。R0 旧记录独立保留；未来新协议必须有新版本和 decoder，未知版本拒绝，不复用旧 namespace 或把序列改造成旧 Entry。真实收发前另验 native grant、范围、边界、原子 receipts/事实同事务、一键取消/过期/断连/恢复、旧构建拒绝新格式、回滚、备份隔离。未通过不开放生产发送。桌面将来显示运动 Session 仍需专门 UI/数据模型；本候选只明确 R0 不能承接和新六类型预览边界，不实现完整 sport-session 生命周期。

## 可复跑、证据与未验

Dot Linux fresh 容器，隔离官方 Rust1.101.0；`Cargo.lock` 的27个 registry 依赖身份/版本/SHA256 全与主线锁相同。构建测试执行不联网（事先获得锁定依赖缓存）。
```bash
# 完整候选仓库中可省略 FROZEN_DESKTOP_ROOT；独立源码导出则显式指定。
export FROZEN_DESKTOP_ROOT=/path/to/verified-desktop-source-root
export CARGO_TARGET_DIR=/path/to/isolated-test-target
bash contracts/health-exchange-p2/desktop-handoff/check.sh
```
真实首次 RED：11 PASS、4 FAIL（只读规划未实现，真实 parser tests 都绿）；完成后 final **17/17 Rust test**, 7/7 源 SHA256 一致（另比对远端、两输入分支 Git blob）。最终脚本日志 SHA256 `f3320bdc94e7beebef623809116013419c1308acd67c1ca4dd25d071a64db0b4`，初次 RED `9c538c873c532421b676b4d203cb26cd99b6ff1325de55d477f3317676dc096c`。本次未重跑六类型 P2 107/126 或 P1/P1b（其父提交已有独立实际测试证据，原文件不变）。没有执行 native Accounts/R3 transaction、ledger/SQLCipher/真实权限、Windows、手机、AVD、跨端数据；原生事务结论是静态源码核对而非本候选动态测试。

