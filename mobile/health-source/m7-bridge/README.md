# M7 标准 BLE → 统一来源 → 独立交换合同专项承接（合成验收）

冻结三线分别为：

- M7 `c09f31fdcba16e0a6f4e9c61a1c0d2a5cfb80812`：四类 SIG decoder、合成回调和原 owner/lease；API36 真实启动硬门禁保持关闭。
- 统一来源 `7a7bc09a9b31ee5997414bc3c2fae41c40139647`：现有 Reader、BoundPort、BodyFatPoint、运动 ExerciseSession/Telemetry，当前改动以此为唯一父提交，不引入新指标或重复账本。
- 跨端独立资格 `10150133290f2c69fe38ac3abed83a0539ee2b26`：原 P1、P2a+P2b 六类 shared contract。本次直接编译冻结 Kotlin 合同和已有黄金夹具，非复制、改写或新增生产协议；Rust 合同不变。

**本次不是 BLE 开通、生产数据承接、真实设备兼容或双端交换。** M7 的 `Review` 带原 scope、合成 peer、测量、收到时刻与序号；不携带稳定源记录 ID、独立原 client 版本、可信测量 UTC/offset 或 IANA zone。合成 callback seq 仅用于一次回调重放；到达时刻不是 WSS/BLS 的设备测量时刻。不能从这些字段构造真实 `Change`、把 BLE 标为 `candidate.hc`、手录 `android.manual.weight` 或用测试 Grant 补齐。真实的源/成员/设备身份必须先从原生 owner 独立证明，现阶段不存在该路径。所有 P2 ACCEPT 仅是独立既有的完整**合成**证据，R0 与生产发送均为 false。

|数据|冻结采集事实与共享承接|此刻的可用范围与缺口|
|---|---|---|
|体重|WSS 0.005 kg / 0.01 lb；可选原设备 localTime、user、BMI、身高；统一 Point 当前支持 kg/g|独立正向规范投影只验完整授权夹具。lb 原文保留，当前无双方已批准换算，不偷转 kg。设备时间无 offset/zone，ID 不明不入账。|
|体脂|统一 BodyFatPoint 独立百分比字段及 measurementGroup；P2a 要先证明测量方法与来源|M7 不含 BCS decoder；WSS BMI/身高不能推算或冒充体脂。即使荣耀设备可接华为 APP，也不能推出 BLE 兼容。|
|血压|BLS 原 systolic/diastolic/mean/aux pulse/status、mmHg 或 kPa 同组；P2a 原组约束与独立方法/站点|统一六类候选暂无 BP 类型。没有原测量组、原身份、时区和方法证明不入账；aux pulse 不拆为独立脉搏，不换 kPa 单位。|
|血氧|P2a 已有百分比点/连续系列、来源和质量规则|没有 M7 PLX decoder 或统一入库类型；不以 BPM 代替、不从缺测推导百分比。|
|脉搏/运动 HR|M7 HRS 原整数 bpm、可空 contact、原 energy、RR ticks，时间缺失；P2b 要明确 receipt_clock/source_clock 与组类型。统一 HRS Telemetry 只支持无附加字段的 8/16 位子集|不能把 RR、能量、接触、BP 辅助脉搏或运动统计冒充独立点。接触明确失败或缺可信身份继续待核；不造 samples/UTC/测量组。|
|体温|M7 HTS 保留 °C/°F、可选 site、设备本地时刻；P2b 验实际 source_clock 的 offset 对账| 统一暂无独立体温类型。缺绝对测量时刻/原版本不补造；不擅自转换 °F；不动既有日常手录。|
|运动功率/踏频等|现有 SportDevice/Reading/ExerciseSession；Cycling Power 非负瞬时瓦特子集，FTMS/CSC 等只覆盖已验证限定报文|真实零功率保留，不作缺失；有符号负值在冻结子集拒绝、不截成零。无采集 identity/timing/session 证据不可自动组装场次。与 P2b 的 sport pulse 类型、P2 的医学点值相区别。|

## 实际缺口与最小修复

冻结统一 SportDevice.HRS.decode 能把 0 bpm 当有效瞬时观测，而 M7 SigDecoder 拒绝零，统一健康 PULSE 也不接受零，P2b 对有授权的零原值仅 REVIEW。另从合成已解码 HRS ExerciseSession 走 `SportDevice.accepts` 可绕过 decoder。修补只收紧直连 HRS 子集的共同 acceptsReading：在 decode 和 session 准入均拒绝非正的已报告心率；明确 null 仍为缺测。**这不是医学正常区间**，不改导入 FIT/TCX/GPX 历史记录，不影响运动零功率/速度/踏频，不篡改原值，不触及其他 provider。原 HRS 零值未形成真实数据，但未来若接通应拒绝其冒充有效事实。

## 复现与验收

`m7-bridge/FrozenM7Bridge.kt` 直接复用冻结 SigDecoder/SyntheticBle、实际统一源与 P1/P2 evaluator。正控明确借用完整且独立的合成授权时间及身份夹具，不声称物理报文产生这些字段；负控使用原始不足的 M7 证据，显示不能成为已确认/交换记录。脚本只在隔离 JVM 中编译运行，不修改仓库、不会访问设备或网络。十二个外部冻结源码/夹具均校验 Git blob SHA。编译 10 个固定 Kotlin/JVM 依赖与实际 Jackson 2.16.1 校验和；全部已有统一源合成夹具18条摘要核对，保留全 FTMS 0–65535 原回归。

```sh
export KOTLIN_DEPS=/path/to/verified-jars
# 如非完整 Git 检出，FROZEN_M7_HANDOFF_ROOT 可指向脚本明细所列同名精确 blob 导出。
bash mobile/health-source/m7-bridge/check.sh
```

实际 RED：新零 HRS 断言在 `SportInputsContract` 失败（旧实现接受），exit 1。GREEN：完整 BoundariesKt 34条 PASS 日志（非独立测试数），FTMS 54001+11535 全编码验证；新增实际冻源承接 **8/8**（WSS BMI、单个合成 Review/回调重放和撤权、kg/lb、HRS8/16位零值、HRS附属与时钟/身份/P2b拒绝、BLS组与P2a拒绝、HTS原华氏时钟/P2b、功率零与非负子集），完整脚本 exit 0。冻结历史 115 项及 API36 stub 3 项来自 c09f31f，其代码未改变，本轮未重跑它的完整 SDK/AVD；P2 全 107/126 跨语言回归来自 1015013，也非本轮重跑。无真实蓝牙、权限、数据、SDK/Android 构建或日用版变化。

## 可落地下一门禁

M5、M7（真实 BLE 仍阻塞）及厂商/文件适配只有拿到独立合法绑定与记录身份/时间证据后才交由统一 Reader，M6 只读取同成员已确认的本地事实，不能以候选回调直接生成照护引用。手机端与桌面端保持独立。血压/血氧/体温等业务本地 schema/UI 后续按已冻结 shared P2 类型独立实现，不复制协议或重新定义单位；任何新增映射须以可靠原 ID、原方法/时钟、撤权、审查状态、原始精度、幂等和重放验收。真实 BLE 可用性仍以 c09f31f 的独立安全来源评审为前置，不能借本批合成桥解锁。
