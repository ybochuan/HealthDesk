# HealthDesk V01–V04 合成契约实施计划

> 按 superpowers:executing-plans 在指定独立分支逐项执行，每组先写断言、观察失败、实现并验证。

**目标**　只交付 V01 证据结构、V02a/b JVM 合成规则和 V03/V04 禁用端口。
**架构**　所有 Kotlin 文件放在 mobile/android/contract/src/test/kotlin/org/healthdesk/contract/vendor/。仅测试编译可见，复用 contract 主源码。不新增模块、构建逻辑或权限。
**工具**　Kotlin 2.0.21、JVM target 17、JUnit 4.13.2。
**依据**　[专项 v1.0](../../P5-M5-V01-V06-华为与OPPO健康同步实施方案.md) 第 2–5、8–9 节，基线 89c64bc05450ff93869d91dbf5f770ca18618b5f。

## 全局限制与评审重点

Android 16/API36，只有合成来源可成功。没有数据库、手机、真实账户、网络调用、HC 类型冒用、R0/R3 注册或桌面修改。重点反证地区串用、代录及旧代次、静默缩窗、删除后复活和失败页推进。先在 mobile/android 运行 sh gradlew --offline --dependency-verification strict --no-daemon --max-workers 1 :contract:test。若插件缓存不足，用校验过的锁定编译器编译完整 contract 主、测试源及原始资源，在 JUnitCore 执行所有 *Test 类，分开记录。

### 1　证据、权限和禁用端口
- [x] 在 AccessTest.kt 写入精确矩阵键、过期/缺项、跨地区、代录、失焦、过期租约、代次、范围交集及两厂商拒绝向量。初始只给声明和拒绝结果，运行全套，确认合成成功与缩窗提示断言失败。
- [x] Access.kt 定义 Matrix、Source、Grant、Live、Window、Ticket，plan(Grant,Live,Matrix) 返回 Decision。只允许合成精确键和本人 SYSTEM ReadScope，非空部分交集必须二次确认。
- [x] 复跑全套至上述断言通过，提交本组。

### 2　D1 与合成分页
- [x] PagesTest.kt 先写原值尾零、越界、跨夜睡眠、整日来源、身份漂移、低版/同版、墓碑、旧页、过期和交付前撤权向量，确认空实现无法交付。
- [x] Facts.kt 定义按来源和签发者隔离的记录及 Weight/Sleep/Steps 校验。Pages.kt 用内存 Fixture 接受 Ticket，按 expected 水位处理基线与变化，删除优先，失败不改变状态。空页不造删除。
- [x] 复跑全套，核对拒绝路径无供方读取或水位推进，提交本组。

### 3　交接
- [x] 运行 p0/verify_p5_plan.py 与 p0/verify_mobile_contract.py，核默认模块、锁、主源码及逆向负控。记录 PROGRESS.md、docs/P5-M5-vendor-contract-evidence.md 和构件 SHA，提交证据，导出补丁并还原比对。V02c–e、05e 真机与正式 V03/V04 留门禁。

[执行结果及未通过的原工程入口](../../P5-M5-vendor-contract-evidence.md)
