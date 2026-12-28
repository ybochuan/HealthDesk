# U07 第二批 · 离线文件候选

父提交 5fa15ab0508d856acd02aee4941bc7af8b16c931。先以纯合成二进制负控和正控驱动 FIT 解析，再按同一选定文件入口验证 TCX 和 GPX。复用 BoundPort、Reader、Commit。文件解析从选定摘要和有界字节快照生成独立票据证据。旧合成 decoder 仅供历史测试。最后复跑冻结历史与 R0。

## 当前可调用范围

- `SelectedFile.kt` 只接收显式选定的内存字节，单文件 1..4,194,304 字节。先限长再复制，SHA-256 和解析都读取同一份私有副本。FILE/EXERCISE、原厂商或设备实例分区、区域、成员、账号、授权代次、适配器版本及一次性 ticket 仍由 U06 管理。Source.provider 为 FIT、TCX 或 GPX，来源实例须由 owner 独立登记。单活动由摘要及稳定定位符 session-0 标识，版本未知留空，不把 profile 当活动修订。无任意路径、URI 或自动扫描。
- 入口为 Reader.bound → BoundPort → selectedFile → ParsedFile 私有构造 → 原 Reader 校验与 Commit。真实格式名仅接受本次字节生成的精确票据和不可变页。旧 DecodedFixtureData 移入测试源集，仅 FIT-fixture 用于回归。未授权的 SportFormat.read() 仍为 UNAVAILABLE。未实现系统文件选择器和原生身份验证，不能将 JVM 可信回调当作用户授权证明。
- `Fit.kt` 为独立 Kotlin 实现。参考任务指定的 [FIT 协议](https://developer.garmin.com/fit/protocol/)，离线未下载 SDK、profile、样本或外部实现，未在线复查规范及授权。无新增依赖。只收协议 2.0、profile 21.00、12/14 字节头、.FIT 标识和精确长度。按 0xA001 反射多项式、初值 0 校验可选头 CRC 和覆盖头与数据的文件 CRC，14 字节头不豁免零占位符。普通定义和数据记录支持大小端，16 个本地槽允许重新定义。按全局消息号、字段号、宽度、类型白名单读取，最多 10000 个定义与数据消息。拒绝开发字段、压缩时间、重复字段、未知结构、尾随及截断。
- FIT 仅单场骑行，File ID 0 → Record 20 / Lap 19 → Session 18 → Activity 34。UTC 秒基准 1989-12-31，拒绝相对时间。按 UTC 保存绝对时刻，不推断当地时区。起止及 elapsed 毫秒须完全匹配，圈连续覆盖场次，计时器毫秒独立保留并与各圈及活动对账，不臆造暂停。距离保留厘米整数和精确米值，心率 bpm、踏频 rpm、功率 W 区分无字段、invalid 缺测与零。跳过坐标与序列号。保守拒绝额外消息、非白名单字段和多场文件，不能据此认定某款码表导出可用。

## XML 与只读字节测量

- `SportXml.kt` 使用 JDK 21 内置 StAX，限定 UTF-8、根元素、命名空间、属性、顺序与字段。禁 DTD、实体替换和外部实体，外部 DTD 访问列表为空，额外 resolver 一律抛错。拒绝 DTD 事件、未知命名空间、XInclude、schemaLocation、处理指令、外部链接和扩展。未启用 XInclude、schema 验证或网络加载。每份至多 24000 个元素、深度 12、单元素 4 属性、名称 128、允许属性值 96 字符、标量 64 字符，时间必须为严格 UTC Z，最多 4096 个点和 4096 个观测。直接在流中检查坐标词法及范围，结果无经纬度、设备标识或路径。外部引用负控用不可解析的合成 URN，没有发起真实外部请求或使用真实文件做探针。
- TCX v2 只收一个 Biking 活动、一个 Lap、一个 Track，Id、StartTime、首点一致，末点与 TotalTimeSeconds 精确相符。读 DistanceMeters、HeartRateBpm 和 Cadence。Calories、Intensity 和 TriggerMethod 仅校验，未作能量换算。GPX 1.1 仅一个 trk/trkseg 和明确的 cycling、running、walking 或 hiking 类型，至少一条带时间的 ele 海拔观测，首尾时刻仅表示观测窗，不据此推断有效时长。拒绝路书及只有坐标时间的轨迹。两者点时间严格递增，末点为半开窗边界，若带度量则整份拒绝，不静默丢掉末点。均不由位置计算里程。通用能力仍受 U07a 单场 7 天和区间、数值范围限制。
- `Telemetry.kt` 只解析合成测量值的有限标志组合。HRS 8/16 位，CSC 仅曲柄圈数与原始事件计数，RSC 速度与步频，FTMS 室内车瞬时速度和可选踏频，Cycling Power 非负瞬时功率。FTMS 0.01 km/h 换算 m/s 仅接受可精确十进制表达的输入，其余拒绝。无传输、控制点、真实蓝牙或 ANT+。行者列表 JSON 未实施，离线材料不能核实具体响应字段，继续 U07c 合成类型与分页校验。iGPSPORT API 仍关闭。

## 测试方法

BoundariesKt 新增 FitContract、XmlContract 和 TelemetryContract。FitContract 用 ByteBuffer 拼装二进制，独立表法生成 CRC，校验标准向量 123456789 → BB3D。正常大小端和两类头均通过，损坏头部后重算文件 CRC、错误声明长度重算双 CRC、错误字段类型、时间、圈数或计时器重算 CRC 仍拒绝。XML 为手写合成字符串，覆盖坐标变化不影响场次内容、路书、外部实体、深树、重复活动、错单位和缺失时间等。另测错票、混合页、旧自报 CRC、超限和换文件零写。

实际 RED 顺序为缺少 selectedFile，TCX 正样本返回 INVALID，缺少 measurement。三步分别实现后跑通。复查时用另一份有效文件及其真实摘要替换，发现返回阶段虽拒绝提交，解析前却未对照原摘要。增加失败断言，将 owner 唯一授权摘要固定在 ReadContext，复制前核对，随后对副本重新计算并在 BoundPort 交付前复验。

## 本次复跑证据

JDK 21.0.13，使用第一批已核摘要的 Gradle 8.11.1 内置 Kotlin 2.0.20。仓库根运行：

- `mobile/health-source/check.sh` 退出 0，U07a–f 和既有回归通过。FIT 组含负控 123 ms，XML 组含负控 131 ms。以 System.nanoTime 记录每份成功样本第一次 selectedFile 调用（含快照、摘要、解析与页构造，不含后续 Commit），按执行顺序为 FIT 204 B / 3702 µs、202 B / 843 µs，TCX 793 B / 37920 µs、793 B / 1626 µs，GPX 312 B / 1233 µs、310 B / 1397 µs。保留首次初始化开销。未测 4 MiB 最大合法文件吞吐量或真机性能。
- `mobile/health-source/check-history.sh` 退出 0，05e、M7、vendor 冻结组合 JUnit 76/76。
- `python3 -B p0/verify_mobile_contract.py` 退出 0，IANA 2026f、schema、10 投影、26 非法批次、18 raw、5 wire、7 序列 30 次尝试通过。

本次仅合成字节和 JVM。未运行真实设备导出互操作、SDK、OAuth、SQLCipher、Android、Windows、R02、生产授权或远端 CI。下一步先以独立合规编码器的合成样本交叉验证，再按型号和许可扩充字段，真实原生授权、持久化和跨端待审另验。
