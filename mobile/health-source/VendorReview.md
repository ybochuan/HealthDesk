# 华为、OPPO、荣耀统一接入契约复审（2026-12-28）

基准 `9e5c2eacc0eb6d42a05fce35b61c07d443702702`；供应商专项测试契约 `3e09dc8f993c1dae0963a740899824766f3e3aca`。对照远端 9 个统一底座 Kotlin 文件及 Git blob SHA，复核现有 test-only vendor Access/Facts/Pages 契约。当前没有设备/SDK/云连接、账号/成员真实授权、原生存储、生产注册表或真实数据；以下只评价独立合成候选。

## 实际复审

|项目|结果|仍需关闭|
|---|---|---|
|默认禁用|Huawei、Oppo、Honor SDK/cloud 禁用，零写入；Wear Kit 仅预留|真实权限、厂商资格及国行可用性逐路证实|
|来源隔离|3 个厂商合成 source、不同实例，显式选择单路；同值同时间不自动合并，跨账号选择拒绝|下述实际原始返回/来源绑定|
|撤权|模拟 SDK/API 返回期间撤权，零提交、快照不可用，旧 grant 不可恢复|原生 owner、进程恢复、撤权与事务实际原子性|
|重复/删除|同键同版本同值不增加记录；同版本异值冲突；新版本墓碑后迟到不复活；无自动跨厂商合并|真实 SDK ID、设备、平台账号映射及持久账本；不能把合成删除规则套到厂商|
|体重|kg/g 十进制精确换算；原文、原单位、原来源保留；百分比不能进入体重或脉搏|合法真实设备映射、缺测/无效标记、原始 ID 核对|
|体脂|Metric 只有 WEIGHT/PULSE/SLEEP/DAILY_STEPS；body fat 与 R0 v1 传输尚无契约，不把 % 混入其他值|独立指标、授权、原值/单位、测量组、R0 版本及桌面待审另做|
|R0 日期范围|复现 4 个超出 UTC/本地 0001–9999 年的合成点被写入，第 5 个极端 Instant 抛异常|本次定向修补；真实 Android/跨端仍待验|

## 修补：时间边界（已实现）

在授权的半开窗内，先核 R0 可表达性再转换时区：UTC 0001-01-01T00:00:00Z 至 9999-12-31T23:59:59.999Z、当地年份 1..9999、整毫秒及整分钟偏移。越窗仍 INVALID；不可表达 REVIEW_REQUIRED，不写、不推进 checkpoint，不静默截断。极端 Instant 不进入 atZone。未修改合法日期、R0 schema、任何供应商接入或 Android/Windows 产品。

RED 实际测试：UTC +10000/0000、本地年溢出/下溢 4 个均 STAGED/各 1 次提交；极端 Instant 抛异常（未提交）。修补过程中额外发现越权窗口被提前归入 REVIEW_REQUIRED，增加断言、先 RED 后修复。最终 BoundariesKt 现有 U05 全部通过，新 5 个日期负控、越窗负控、2 个合法年界正控通过；3 品牌额外 5 组合成断言通过。历史 JUnit 76/76，R0 10 projection、26 invalid、18 raw+5 wire、7 sequences/30 attempts 通过。一次历史测试枚举命令出错执行 0 项，不计通过，改用 ZIP 精确枚举之后实跑 76 项。工具链 JDK21、Kotlin2.0.21、JVM17；未运行 Android SDK、真实设备、数据库或 Windows。

## 两个接线前置缺口（本复审当时未实现）

后续 [U06](U06.md) 已实现独立 JVM 合成范围的请求/响应/行级一致性与体脂率本地表达；真实适配器、原生存储和跨端协议仍未接线。

### A. 来源真实性与授权

已有统一 Permit 包含 provider/region/instance/transport/account/generation/metric/window，Reader 验当前 Permit；但 Change 只有 origin/id/client/version/body，Page 没有原始请求或来源证据。一条合成 foreign-fixture-issuer 经 Huawei Permit 的通用 API port 返回，结果 STAGED 且被赋予 Huawei binding。它证明内部合成 Reader 无法独立判别返回的原始归属，不代表当前可联网或存在可利用的真实厂商漏洞。三品牌均禁用。

建议复用供应商专项 Access/Facts/Pages 已有的 typed Route、source-bound Key、expected Cursor，而不是额外做三套账本。原生 owner 创建只读绑定的 adapter/request ticket，覆盖 provider、地区、版本、传输、实例、账号不透明分区、授权代次、完整成员租约、指标、操作、读窗和期限；返回必须由可信 SDK handle/官方 API 请求或确定 BLE handle/文件摘要核验，再携带 request identity/原 source key/原 metric，不能让外部返回自报 provider 就视为归属；页序和授权实时复验。无证明待人工复核或拒绝，撤权不再读、不交付；同一底座持久化操作ID、墓碑和检查点。SDK/云/HC/文件许可与真实能力分别判定，连接成功不等于可以读取、保存、导出或桌面同步。

验收最少：三品牌互换返回、同品牌不同实例/账号/地区、旧授权代次、错指标/操作、重放错游标/页绑定、撤权中断及原始响应无法证明均不写；正确合成绑定成功；真实厂商分别独验。不得使用逆向登录、未授权认证或直接启用真实读取。

### B. 体脂与多指标

新增明确的 BODY_FAT_PERCENT（拟定名）独立指标契约，输入原始十进制文本及单位 %，结构范围 0..100，超界待核对而非调值；缺失不生成零，原始 invalid/测量失败标记不冒作正常记录；% 不能与 SpO2 等其他指标混淆。体脂质量 kg、骨骼肌、含水量、内脏脂肪等级等分别按供应商官方语义建模；不擅自推导或计算人体指标。单次称重的稳定 measurement-group/source-record ID 仅做关联，不用相同时间、读数或 MAC 猜测跨品牌重复。若华为运动健康是旧荣耀秤的原始官方同步来源，先维持原绑定；Honor SDK/cloud、标准 BLE、文件出口作为独立授权候选，不自动换绑或合并。

R0 v1 目前体重、步数等已有枚举，不添加未经两端验证的字段或把体脂伪装成体重。先独立本地契约/原生账本、再讨论新版协议和桌面待审，保持旧版本可安全拒绝新指标。真机核对仅型号、当前 App/固件及公开能力，暂不读取私人健康值。

不合 main、不触发 CI、不调用 Codex；统一底座仍为 JVM-only，以上接线前置不应被误记为已经完成。
