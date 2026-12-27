# P5 M5 · 华为运动健康与 OPPO 健康 App 接入专项（2026-12-28）

状态：用户明确追加两家软件同步；本件为独立后续设计与开发清单，实际厂商账户/数据及生产权限未开放。以 05e 云端续修候选 `b7f422619aef3fff37c2aed776514a12c32821ea` 为参考。保留 P5 v1.5 原任务分母与 M5 05e、M6、M7 的独立验收，不以本计划勾选任何完成项。适用 Android 16 API 36；HealthDesk 个人使用、私有仓库、离线优先。

## 1. 选路及已查官方依据

| 来源 | 首选 | 备选/限制 |
|---|---|---|
| 华为运动健康 | 华为 Health Service Kit Android SDK；按许可的实际读权限和应用注册要求开放 | 官方 REST API 在用户授权且批准后才作为可选通道；不能默认将用户健康数据传到 HealthDesk 云端。个人开发资质与受限类型有区别，具体申请、历史数据权限、地区、服务条款、数据留存与再同步许可必须逐项核对。SDK/REST均无批准则只接受官方导出 |
| OPPO 国际版 OHealth | 维持原 M5 Health Connect，逐类型确认实际写入与来源；不重复实现平台协议 | OPPO 官方 Watch X 全球页面明示 OHealth 支持 Health Connect，要求其版本至少4.20.23；依实际设备、App版本及地区确认可用数据和历史。不能由国际版推断国行版具有同样条件 |
| OPPO 国行健康 | 先实查官方开放合作通道及国行应用支持，优先官方 Health Connect 或正式读接口 | 欢太健康平台公开第三方合作及用户授权数据同步的途径，但个人开发者能否获准、开放数据类型、历史读权限未证实。ColorOS 健康查询能力的适用权限和范围须单独复核，不将有限系统查询当作完整历史 API。无批准时支持用户提供的官方导出；没有可靠来源显示“暂不支持” |

来源查阅日期 2026-12-28（以官方实际申请、SDK版本、权限说明与实机行为为准）：
- [华为 Health Service Kit 开放能力](https://developer.huawei.com/consumer/cn/hms/huaweihealth/)；[Android SDK / REST API 选型与申请](https://developer.huawei.com/consumer/cn/doc/HMScore-Guides/application_description-0000001418052318/)；[数据权限与开发者资质](https://developer.huawei.com/consumer/cn/doc/atomic-guides/health-data-overview-as/)。
- [OPPO Watch X / 国际版 OHealth 官方 Health Connect 说明](https://www.oppo.com/en/accessories/watch-x/)；[欢太健康平台](https://www.heythings-iot.com/health)；[ColorOS 健康查询公开资料](https://open.oppomobile.com/documentation/page/info?id=13624)。
- [Android Health Connect 增量机制](https://developer.android.com/health-and-fitness/health-connect/sync-data)。[Health Connect 数据类型](https://developer.android.com/health-and-fitness/health-connect/data-types)。

不使用 Root、注入、第三方 App 私有数据库、逆向未公开接口、绕开厂商审核、截取令牌、共享用户密码。只通过正式 SDK/API 或该用户授权的官方导出；必要的账号、资质、API/许可申请另行由本人授权。暂不创建生产厂商凭据，不借用测试身份作为正式来源。

## 2. 目标架构（只读采集）

沿用已存在的 `HcLedger`、source/checkpoint 与 MemberGate 设计，分离 provider capability/read page/aggregate/delete/revoke 与业务投影；通用接口不用厂商 SDK 类型污染领域模型。厂商直读 adapter 与 Health Connect adapter 共享可验证读取/撤权语义，但按不同 provider、账号/成员空间、类型、实例及来源身份隔离，禁止把 vendor ID 当作 HC ID。厂商原数据先在内存校验、授权范围及 source identity 提交前复核，然后写本机成员加密 SQLCipher 事务；游标、事实/核对项、墓碑同事务。保留原值、精度、时区、测量/采集时间与可靠修订，无法证明身份或单位即待核对。不同路径相同来源只有证明身份且明确选择时关联，不按时间数值猜配；步数不加总重叠整日或区段，不将未结束自然日冒作完整日。

UI：我的 → 设备与数据来源 → 华为运动健康 / OPPO 健康；显示已支持类型、地区/版本、只读权限、最后成功读取、时间范围、待核对、撤销授权、手动重试。无真实权限、无 SDK、服务不可用、来源不支持和无记录分别展示。只本人 self，代录零 provider 调用。默认关闭，前台显式读取；撤回/换成员/重启时旧任务和授权失效，保留已存历史但不自动补拉、同步或回写。跨端仅从已验收的冻结本地事实走当前 R0/R3 许可，不绕开现有设备授权。禁止默认网络监听、健康数据后台读取、厂商写权限、真实生产来源登记以及云端自动上传。

## 3. 独立追加工作清单（不改变原任务分母）

| 追加编号 | 内容 | 验收条件 |
|---|---|---|
| V01 | 华为/OPPO 资格、地区、权限、数据类型与许可能力矩阵；选定首轮正式接入路径 | 官方文档版本与申请结果、SDK/地区/App 版本、可读历史和用户授权撤销能力可核验；未获权限标待确认 |
| V02 | 通用合成 vendor provider 与来源/增量/墓碑适配契约 | 从05e已验证的原生基础独立接续，真实执行 JVM/合成事务、双源重复、删除迟到、撤权、缓存恢复、部分日期与冲突测试。没有真实数据或厂商依赖 |
| V03 | 华为 Android SDK 只读适配，先获准体重/睡眠/步数；权限范围与缺项按实际返回 | 测试 SDK/隔离候选、许可与版本锁定、正常授权/拒绝/撤销、独立分页范围、原值和来源证明，真机服务验证后才开放 |
| V04 | OPPO 国际版 OHealth → HC 来源区分与来源选择；国行官方合作/授权渠道核验 | 国际版以原 M5 原生路径实测真实 App 写入；国行没有正式接口/批准则保持未开放并提供官方文件导入入口，不替用户绕权 |
| V05 | 两家类型逐批扩展（心率/运动优先，血氧及其他指标依据权限/业务语义单审） | 对照厂商原始显示/官方导出；重复、缺测、版本、删除、授权、跨夜及时区、旧库与备份恢复；真实授权和真机未验不得标支持 |
| V06 | Windows 接收与两端来源对账；R0 生产来源登记和 M8 可发布范围 | 同一事实无重复、原值/单位/归属一致、跨端回执、撤权及冲突；未验范围不发送，并且不把后续规划写成已开放功能 |

依赖：现有 M5 05e 的真实 HC / SQLCipher 通过后才启用正式 vendor 读取；M7 BLE 工作独立，未验厂商接入不阻断现有合成开发。可先做 V01 与 V02 的无凭据合成设计，不引入 SDK 或权限到默认 APK。V03/V04 实际接入须以本人合法授权、官方申请批准、账号与设备真实可用为前提；不能获取条件时保持待验。开发独立分支，保留现有成果，不合 main 或日用，未验证不能标通过。

## 4. Find N6 国行专项实机优先级（2026-12-28）

首个 OPPO 实机验收目标优先选择国行 OPPO Find N6（实际 ColorOS/API、OPPO 健康版本和权限以设备读回为准）。官方 [Find N6 产品说明](https://www.oppo.com/cn/smartphones/series-find-n/find-n6/) 确认 Apple Watch 已经由 iPhone 配对激活、watchOS 11+、手表安装「OPPO 健康互联」并用户授权后可连接 OPPO 手机；[OPPO 健康互联官方隐私说明](https://connect.oppo.com/privacy/OPPOHealthConnectPrivacy.html) 明确健康数据与运动记录可以同步到 OPPO 健康应用。

因此 V04 新增独立验证链：Apple Watch → 国行 Find N6 的 OPPO 健康 → 正式授权读接口/官方导出 → HealthDesk 本机 → 现有 Windows 许可提交。前半段为厂商声明、尚无此项目实机证据；后半段尚未确认可用 API/批准，不能把 Apple Watch 支持等同于 HealthDesk 支持。不要求重置手表或迁移账号；已激活手表优先保持原资料。核对实际同步类型、时间范围、数据来源标识、更新/重复/断连、手表重启恢复及撤权。同一 Apple Watch 同时经 Apple Health 文件或 OPPO 来源进入时只在可靠身份及用户核对后关联，禁止按数值和时间合并。只用本人授权测试，默认先以合成或无敏感截图核对能力，不读取或上传真实健康记录。
