# M6 06e · 合成手录执行表

从 47ec203（含 05b 分屏修复）独立开发。Android 16 / Kotlin / Compose / Room SQLCipher / MemberGate。

|次序|实现文件与行为|验证|
|---|---|---|
|1|独立 m6Lab debug，M6MeasureTest 先对四种类型逐项断言|缺少实现的 RED，验证互斥|
|2|ManualMeasurements、MemberStore 与现有会员租约，原文与偏移、场景、不可变修订|血压双值、脉搏、血糖、体温分别录改废恢复，回滚、隔离、重复与时区|
|3|MeasurementUi、MainActivity、HomeCards，复用 M2 组件|列表、日历、趋势、主页可选卡，双语，真实前台|
|4|独立审查、回归、证据和本地提交|默认及实验隔离，P5、R0、Android 实测|

运行 Gradle -Pm6Lab=true :app:assembleDebug :app:assembleDebugAndroidTest --offline --dependency-verification strict，指定 API36 合成 AVD。无实际采集、传输、M7 或 main 修改。
