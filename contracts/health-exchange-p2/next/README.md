# P2b：体温、心率、血糖的原始事实合同（仅合成）

基于 P2a `60c8dfccacdfb176ec53efcef8bd06bdaf274962`。本批只新增 `contracts/health-exchange-p2/next/`；桌面和手机独立运行，仅对齐数据语义，不共用数据库。两端都是隔离测试目标，没有产品接入、网络发送、写库、单位换算、医学判读或 LOINC 映射。

## 已核对的源码与边界

- 桌面 main `60c81e0c5292b1539a0c7206244ca6dab2437584` 的 `p1/core/src/lib.rs`：普通 Entry 保存 kind、date/time（分钟）、zone、offset（分钟）、values 原字符串和 context，支持 temp、pulse、glucose 单值；前两者 context 为空，血糖为 fasting/after/unknown。普通 Entry 不能无损代表原单位、部位、样本系列或来源时钟，**本批不映射进 Entry**。
- M7 `2ee80914946f2d26746c0b0aae02f4e790fa50d9` 的 `SigMeasurement.kt`：合成 HTS 值有 °C/°F、可选 1–9 部位码、可空 LocalDateTime，后者没有 UTC/offset。HRS 为整数 bpm、可空 contact、能量原计数、RR ticks/1024，**没有设备时间**。该解码器没有 glucose/CGM。没有把设备时间/到达时间相混，也没有调用解码器、BLE 或 SDK。

|分类|可暂存的合成语义|明确不做|
|---|---|---|
|TEMP_POINT|保留带尾零的原文、°C 或 °F，HTS 部位原码或 null。设备本地时间若被声明为观测时刻，须有独立可信来源及 UTC/offset 一致证据；接收时刻单独标为 receipt_clock。|环境温度、猜测部位、把接收时间冒充测量时间、自动换算。|
|PULSE_POINT / PULSE_SERIES / SPORT_PULSE_SERIES|普通单点、带组 ID 的监测序列、带运动会话 ID 的样本组分别命名。HRS 点须标为接收时钟；RR 和能量保留原计数，contact 的 null 与 false 不混用。|BP 辅助脉搏、运动均值、RR 推导的心率不冒充独立点；接触明确为 false 时留待核对。|
|BLOOD_POINT / CGM_SERIES|指尖毛细血管血点测与组织间液 CGM 序列分开，保留 mg/dL 或 mmol/L、原精度；手录样本可显式填 unknown；fasting/after/unknown 必须是来源声明。|不把 CGM 点汇总为指尖读数，不估计餐时、不拆点、不平均；不声称支持实际血糖仪。|

同一序列最多 4096 个样本；每个样本有原始 ID、UTC、offset 秒、可空 zone、值/单位/质量。时间必须严格递增，ID 不能重复，半开授权窗内须可核验全部点。单位切换、缺测、质量矛盾转 REVIEW，不插值；4097 点（即使第 4097 点是唯一越窗项）、时间无法解码、畸形样本等不能完整核验时一律 DENIED。零值原文不是缺失；本候选仅保留待核资格，不据字面零作医学判断。Kotlin 暴露的样本和 RR 列表是不可修改副本；Rust 仅通过不可变借用评估。

输入合成权限与事实分开，先核对 source/instance/issuer/member/epoch/generation/metric、self+foreground 及读区间，再判本地形状。ID、client、正数版本要求明确；无可靠证明不标 ACCEPT。UTC 按冻结 R0 时间词法 `YYYY-MM-DDTHH:MM:SS.sssZ`，拒绝 24:00、闰秒、缺/多/少小数、空格 T；版本、offset、指标数值使用 ASCII 词法，原文本不改写。zone 仅在存在时核实与 offset 一致。不同机器时区库不保证全历史一致；当前向量不是全 IANA 穷举认证。

输出为 `状态|形状|合成留存资格|R0资格|生产发送`。DENIED 固定 `DENIED|REDACTED|false|false|false`，不回显任何测量、历史关系或来源类型。REVIEW/ACCEPT 只指授权合成事实的暂存资格，不触发持久化、交换或后续 UI。来源证据、测量方法和时钟均由合成夹具模拟；真实系统不得信任自报标签。身份版本只检查入参，未实现持久化版本比较、跨来源去重、撤权并发或提交游标；P1 的既有关系语义单独回归。**外部生产发送与 R0 v1 资格恒为 false。**

## 复跑

先准备 P1 锁定的 JDK21/Kotlin 2.0.21 jar、Rust 离线缓存及 Python 3。P2b Rust 使用与 P2a 相同的五个冻结依赖和 checksum；独立 Cargo 测试目标。Kotlin 复用 P2a 公开 Stamp、Quantity、Sample、Grant 等原始类型，独立检查更严格的时间词法。运行：
```sh
export KOTLIN_DEPS=/path/to/verified/jars
export CARGO_TARGET_DIR=/path/to/isolated/test-target
bash contracts/health-exchange-p2/next/check.sh
```
两端读取同一 TSV。Python 只把生成规则展开为 4096/4097 个**合成**样本，避免提交巨型字符串；不生成用户健康数据。

|阶段|Kotlin|Rust|
|---|---:|---:|
|初始固定 REVIEW 对照|64/97|64/97|
|首次补全三类|97/97|97/97|
|扩大 UTC/数字词法与大序列边界，修补前|109/115|110/115|
|修补后|115/115|115/115|
|要求显式 retain 列，旧四列对照|0/115|0/115|
|最终（含旧指标授权与未知授权拒绝、HTS 闰秒负控）|120/120|120/120|

另有原文、单位、HRS 接收时钟、null/零及样本不可变断言。120 是共享向量数，不是 120 个 Cargo test。重跑旧 P2a 两端各 78/78（其 9 个 blob 与冻结提交完全一致），P1 两端各 92/92，冻结 P1b Kotlin 17/17 + Rust 5/5。旧 R0 oracle：10 个投影、26 非法批、18 原始 JSON + 5 wire、7 序列/30 次尝试，全部通过。这不证明旧 P2a 没有未覆盖的边界，本批不修它。最终 P2b 运行日志 SHA256：`95c3439119377d606f99220271593f66ed1c41a6bca8b75c06fb856a61d857ec`。

未验：任何真实设备/厂商权限、M7 解码到本合同的真实绑定、Android/Windows 原生仓库、安装、采集、加密库、桌面 UI、线上或局域网同步。未部署、未构建日用版、未占用用户 VM/手机。


## 六类型组合候选的附加边界（不改变 P2b 原冻结分支）

组合候选中额外对齐 P2a 修订的 UTF-8 字节上限：series 字段 ≤2 MiB，单样本 ≤512 B，保留 ≤4096 点及严格 7 列。对于畸形或超限的已供应系列，解析返回显式不可审查标记（非真实缺测），随后 DENIED；不会仅审查前缀并保留记录。对 512/513 B（ASCII、中文） 及整字段 2 MiB / 2 MiB+1 的六个合成向量实测，旧 P2b 两端均 123/126（3 个超限错误留存），修后各 126/126；原始 120 个向量未改。
