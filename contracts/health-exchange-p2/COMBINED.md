# P2 六类型完整合成候选（非产品接入）

在 P2a 修复 `ffec11e275d659c59f28ef6a0bb48352cb51e461` 与 P2b `4c5e6fbae96226e56cbe704c525bd8edf0ff5f72` 上形成真正双父合并 `af5989dfb0dea343e9176cff0e5a1a170ead74d8`，不改两个原分支或 main。P2a 的原目录与修订文件完全保留，P2b 原始 11 个文件进入 next/。后一提交仅增加组合测试/说明，进一步收紧 P2b 系列字节边界；其历史 120 个向量仍原样。P1/P1b 与原 R0 契约/实现均未修改。

- P2a：血压原组（收/舒/可选 MAP 与辅助脉搏）、血氧点/序列、体脂百分比。
- P2b：原部位/原单位的体温、心率单点/连续监测/运动样本组、指尖血糖/间质液 CGM 序列。参见各自 README 的冻结源依据。
- 共同原则：合成可信授权先于形状判定，源/实例/发行者/成员/授权代次/范围与原时间证据独立保留；不可证明身份、方法及形状不获得合成 ACCEPT，拒绝固定不披露/不留存。序列逐点合法、半开范围、原 ID、严格递增、不填空/不采样重建；4096 点、512 B 单样本、2 MiB 样本字段（UTF-8）。本批不推定派生或连续样本为真实医学观测，不换原单位。只对 P2a 某些完全证明的方法提供既有标准提示，P2b 不虚构术语映射。
- 输出不同长度的测试 DTO 不是公共产品 wire schema。两者的最后两字段（R0 v1 资格、生产发送）固定 false；任何 ACCEPT 仍仅为合成暂存候选。

## 需要保留的显式保守差异

|证据|P2a|P2b|
|---|---|---|
|严格有效三位毫秒 UTC、其他准入均满足|可评估 ACCEPT|可评估 ACCEPT|
|UTC 含 4–9 位小数|若原证时间可精确证明授权窗，则 REVIEW（既有 raw evidence 暂存语义）|DENIED（新的三类型只接受能够证明三位毫秒词法的时刻进入授权检查）|
|无小数、少于三位、非法日期/时间、24:00、闰秒、空格、偏移形式|DENIED|DENIED|
|本地合法 UTC 且原时区/原偏移证据不一致，或数值/版本词法无法证明|REVIEW|REVIEW|
|系列超限、样本列不可解析或授权窗不可证明|DENIED，不留原样本|DENIED，不留原样本|

组合不为求形式统一而将 P2b 的微秒输入降为可留存，不改变 P2a 已冻结的 REVIEW 口径。两者正式准入相同，较新 P2b 更严。不允许由 REVIEW 推进到任何生产发送，也不将真实时刻擅自截断，未来原生采集映射应单独明确时间精度及审核策略。在真实转换/独立加密库/恢复/撤权及真正双端同版本交换之前，不能称所有六类产品已接通。

## 验证

只在 Dot Linux 云端独立副本上用冻结 Kotlin 2.0.21/JDK21 与 Rust 1.101.0 离线运行。P2a/P2b 内容逐 blob 校验两父提交；P1/P1b 19 个文件 hash 与远端基线一致；本次执行的旧 R0 oracle（含四个 fixture）五个 blob 与冻结 main `60c81e0c5292b1539a0c7206244ca6dab2437584` 一致。此前原组合实测 P2a 各107/107、P2b 各120/120、P1各92/92、P1b Kotlin17/17+Rust5/5、R0全绿。增加的六个 P2b 字节边界先各123/126，三项超限仍被错误留存；修复后各126/126，原始精度、缺失/零、时钟及不可变断言通过。

统一执行入口（R0 依赖已安装 jsonschema 和 tzdata2026.6；不安装网络依赖）：
```sh
export KOTLIN_DEPS=/path/to/P1-locked-jars
export FROZEN_BRIDGE_ROOT=/path/to/frozen-source-exports
# 完整仓库中 R0_ORACLE_ROOT 可以省略；独立副本须指定可信冻结仓库根目录。
export R0_ORACLE_ROOT=/path/to/frozen-R0-oracle-root
export CARGO_TARGET_DIR=/path/to/isolated-target
bash contracts/health-exchange-p2/check-combined.sh
```

本次共用向量按测试 runner 数量报告，不伪称为同数量 Cargo 原生单测。未测试真实设备、BLE/厂商 SDK 权限、Android/桌面实际数据库及 UI、断电恢复、跨端生产数据交换；未启动用户 VM、模拟器或手机，未构建日用版。

最终一键组合实测：P2a Kotlin/Rust 各107/107；P2b Kotlin/Rust 各126/126；P1 Kotlin/Rust 各92/92；P1b Kotlin17/17、Rust5/5；R0 oracle 10投影、26非法批、18 JSON+5 wire、7序列/30尝试通过。完整组合日志 SHA256 `fb812caf82d2277decf6b114ccb67d7fd6bf8334398e7a9fef135cf5fd82e364`，补边界前 RED 日志 `da6fef8c922cc546052675ecd568bcd174555c8614ce341588df434efcd37daf`。
