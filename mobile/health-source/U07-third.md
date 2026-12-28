# U07 第三批 · 合成互操作与离线映射

基线 c59af3f8c5d373e5d11414738967521765d90e71。按独立 Python 编码器与 FIT、XML 时间与分段、行者严格 JSON 的顺序先失败再实现。只改移动 JVM 候选及证据。

## U07g · 可复现的格式交叉验证

`encode.py` 用 Python 标准库 struct、datetime、ElementTree、hashlib 独立生成 16 份 FIT 和 2 份 XML。CRC-16/ARC 采用四位余数法，独立于 Kotlin 解码器逐位法和旧编码器字节表，固定向量 123456789 → BB3D。每次 check.sh 都在临时目录生成，逐项比较 [SHA-256 清单](fixtures.sha256) 后才运行 JVM。单独复现可在本目录执行：

```sh
d=$(mktemp -d)
python3 -B encode.py "$d" | diff -u fixtures.sha256 -
(cd "$d" && sha256sum -c -) < fixtures.sha256
```

- [FIT 协议](https://developer.garmin.com/fit/protocol/)、[Activity 消息和计时](https://developer.garmin.com/fit/file-types/activity)、[21.60 发布说明](https://forums.garmin.com/developer/fit-sdk/b/news-announcements/posts/fit-sdk-21-60-00-release) 为公开设计依据。限定 protocol 1.0/2.0、profile 21.00/21.60，两者共用的小字段集继续按具体类型与宽度白名单核验。12 字节头无头 CRC，14 字节头允许规范零占位，非零必须匹配。两者文件 CRC 始终覆盖整个头及数据。仅增加 file_creator 49 的软件版本 uint16、硬件版本 uint8 结构跳过，不存设备信息。没有下载、集成或授予 Garmin SDK、profile 数据表或外部库代码许可。
- 6 个正控包括本地定义重用及重定义、大小端、旧版头、新 profile 及元数据、零头 CRC、终点和 4096 观测。每份含两圈、非等间隔记录、缺测心率、真实零功率和计时差。新增逐圈 timer 与总计对账，保留毫秒；间差不重建暂停。UTC 仅为绝对时间基准。10 个负控包括 4097 观测、未知版本/字段、计时不一致、压缩时间、开发字段、坏 CRC、尾随、填充到 4 MiB 的非法文件及再超 1 字节。4 MiB 为复制前上限，独立的 10000 消息、256 圈、4096 观测和 7 天限制仍在。未证明 4 MiB 合法文件吞吐或实际厂商文件兼容。多场、非骑行 FIT、未列出的消息和位宽仍拒绝。
- `Independent.kt` 通过 Reader.bound 和原摘要、ticket、Commit 入口验证，重复读取不二次提交。仅从合成数据验证两套独立实现之间的互操作，未取得 Garmin 工具或厂商真机认证。

## U07h · 文件时间与分段

- 移动候选 TCX v2 只收一个 Activity，支持 Running 与 Biking。结构可信的 Other 待核，未知类型、跑步或其他类型携带骑行踏频拒绝。最多 256 圈、全场 256 个 Track，每段至少两点，所有时间严格递增。Id 与首圈起点、Lap StartTime 与本圈首点一致。逐圈核对 TotalTimeSeconds 等于圈内各段跨度之和。保留原圈米数，多圈距离用十进制精确求和并标注 LOCAL；不从位置求距离。缺口保持分段，不把缺口当暂停或补点。
- GPX 1.1 单一 trk 内允许多个 trkseg。仍要求明确类型和至少一个带时间的海拔值，无距离推断、无计时推断。坐标仅校验后丢弃。XML 仍使用第二批 StAX 安全设置和字节、深度、元素、属性与点数限制。拒绝时区缺失、负零偏移、偏移变动和绝对值超过 14 小时的偏移。以 Z 或单个固定偏移表示，未推断地区。
- 场次和授权仍为半开窗。FILE 仅在终点严格早于授权截止时允许原样保留终点观测，统计时不延长场次。终点观测恰在授权截止为 REVIEW_REQUIRED，越窗拒绝。分段间重叠、同刻重复点、坏单位、重复活动、路书及仅坐标文档不写入。桌面旧 TCX 未动。

## U07i · 行者离线 JSON

- 依据[行者公开列表与详情](https://developer.imxingzhe.com/docs/openapi/activities/)的索引副本，未请求业务接口、使用示例凭据或复制真实轨迹。只读合成响应，未申请 OAuth，行者和 iGPSPORT 真实 API 继续禁用。iGPSPORT 仅可作为独立文件来源实例候选。
- 复用已固定 Gradle 8.11.1 发行包中的 Jackson Core 2.16.1。核对 JAR 内 META-INF/LICENSE（Apache-2.0）和 NOTICE，check.sh 在编译前校验 SHA-256 `f5f8ef90609e64fec82eb908e497dc7d81b2eb983fe509b870292a193cde4dfb`。仅用 streaming API，不加载对象类型或启动网络。未提交二进制；发布前需重新审版本、漏洞与分发声明。每页上限 65536 字节、深度 4、字符串 512、键名和数字长度 32、100 条。UTF-8 严格解码；拒绝重复键、未知字段、控制字符、错类型、指数形式、超限、尾随和单页重复身份。
- `XingzheJson.kt` 独立版本 xingzhe-list-v1 要求 count、previous、next、results，行需正整数 id、小写标准形 UUID、start_time/end_time 毫秒、distance 米和 sport（1 徒步、2 跑步、3 骑行）。只允许额外的有限 title/detail 描述字符串或 null，丢弃原文。详情 xingzhe-detail-v1 要求 code 为 0、data 中的 id 与可信适配方预期一致，uuid 可缺。允许 duration 秒，单独保存，不能大于时间窗跨度，不冒充有效运动时长。时间窗按官方开始时间大于起点，另要求整场在许可窗内。UTC 为 Unix 基准。零距离保留为待核，avg_speed、max_speed 和 calories 只保留原数字文本，缺失或 null 不造零。完整供应商详情的其他字段尚未审核，含额外字段的响应会拒绝。
- 原请求对象、版本、操作、账户/成员、来源、issuer、offset 和原始字节 SHA-256 一起核对。原始 ID 在 Change，UUID 与页摘要在 CloudEvidence。只检查 next、previous 是否存在，既不解析链接也不发请求。下一位置用本页 offset 加条数计算并绑定 count，原有 64 页、6400 键上限不变。同一分页快照只能有一个 issuer，每页和跨页原始 ID、UUID 均不可重复。拒绝错票、错窗、换源、换分区、混页、错摘要、错总数和页序。末页前不可见，仅末页提交。可信合成回调是测试前提，真实响应的账号与请求关联仍需原生核验。

## 实跑与后续

JDK 21.0.13，Gradle 8.11.1 内置 Kotlin 2.0.20，Python 3.12.14。RED 先复现 legacy FIT、分段跑步 TCX 返回 INVALID、JSON 接口未定义。首次 XML 扩展漏消费 Lap 结束标签导致旧 TCX 失败，修补后旧套件与新套件均通过。追加跨页检查时复现换数字 ID 复用 UUID 仍可暂存，现同快照跨页拒绝且零写。仅验证合成 JVM；未测真实账号、设备、回调、原生 SQLCipher、Android、Windows、R02、签名或完整 CI。后续先用经许可的独立标准工具互验，分型号建立覆盖清单，分平台审查读存导出权限和原生恢复，再评估跨端待审。GPS 关闭，不记录坐标，不推导路线。

|仓库根命令|本轮结果|
|---|---|
|`mobile/health-source/check.sh`|退出 0，18/18 哈希匹配、U07a–i 和既有回归通过。U07g 16 个 FIT 含负控及重放共 102 ms，U07h 分段 XML 含负控共 46 ms。新 TCX 1346 B、GPX 465 B、骑行变体 TCX 1345 B 的 selectedFile 首次调用分别为 3090、1160、1331 µs。仅本轮 JVM 样本。|
|`mobile/health-source/check-history.sh`|退出 0，JUnit 76/76。|
|`python3 -B p0/verify_mobile_contract.py`|退出 0，IANA 2026f、schema、10 投影、26 非法批次、18 raw、5 wire、7 序列 30 次尝试通过。|

> 后续独立复审修复了 FTMS 非整除速度和行者已知详情字段的兼容问题，证据及剩余边界见 [U07-review-fix.md](U07-review-fix.md)。本页原第三批证据保持原样。
