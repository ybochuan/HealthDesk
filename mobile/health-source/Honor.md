# 荣耀健康来源预留（2026-12-28）

基于 a448b27afd449755057f0c1502926462962b145c。仅统一底座候选，不接真实 SDK、云或设备，不增加依赖、权限、后台任务、网络或写入。

|路线|接口|状态|
|---|---|---|
|HONOR_HEALTH_SDK|SDK / 荣耀 Health Kit|PLANNED/UNAVAILABLE|
|HONOR_HEALTH_CLOUD|API / 官方云端|PLANNED/UNAVAILABLE|
|HONOR_WEAR_KIT|SDK / Wear Kit 设备相关能力|PLANNED/UNAVAILABLE|
|标准 BLE 或型号专用适配|既有 BLE 端口|待型号与协议证据，不注册真实能力|
|历史设备已绑定华为运动健康|既有 Huawei 路线|维持原绑定，待官方授权与真实数据验证|
|用户主动导出文件|既有 FILE 端口|待实际合法格式和来源验证|

厂商、地区、来源实例、传输、指标、授权代次分别核查。能在华为运动健康中绑定旧款荣耀秤，不代表 Health Kit、Wear Kit、Health Connect 或标准 BLE 自动兼容；不换绑、不重置、不申请权限、不自动回退。相同秤通过不同渠道产生记录时，保留原来源、型号和可验证身份，按现有明确来源选择规则处理，禁止依据数值或时间猜测去重。体重与体脂等指标分别核实授权、单位和实际返回能力，未知指标待核对，不虚构。体脂指标尚未在本次实现。

官方资料：
- [荣耀 Health Kit](https://developer.honor.com/cn/docs/11005/guides/introduction)
- [权限申请](https://developer.honor.com/cn/docs/11005/guides/permission-apply)
- [荣耀 Wear Kit](https://developer.honor.com/cn/docs/11006/guides/dev-overview)
- [华为旧荣耀体脂秤 App 迁移说明](https://consumer.huawei.com/cn/support/content/zh-cn01038792/)
- [华为运动健康支持的设备](https://consumer.huawei.com/cn/support/content/zh-cn15770535/)

验收：先确认秤背面型号、当前 App 中的设备型号和固件（不记录序列号、MAC、账号或健康明细），判断华为既有路径、荣耀官方路径或 BLE 适用性。先完成通用适配器原生授权及隔离验收，再逐条核对供应商许可与 Android 16 国行真实设备可用性。

证据：Kotlin 2.0.21 / JDK 21 / JVM 17；新增预留断言先 RED 后 GREEN。BoundariesKt 全部 U05 回归及新增两个不可用端口、零提交、Wear Kit 预留状态通过；原历史 JUnit 76/76、R0 合同校验通过。未运行 Android 模拟器、真机、真实 SDK 或 Windows。
