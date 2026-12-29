# H9-A · 单条手录体重源/桌面展示交集验证（独立合成候选）

基于 V2.1 e5eac8c071facbe85e1a98a7d0f0c65a64e65a7e、main f50aacf25121cc007ac95fa923b6a50aa2444809、实际 H9 首切片 6f4a0a2306521e2f672ab6f0882a88e61808dc32。此前只证明原生行形状。此批将该只读 SQLite 合成见证接到**既有冻结 R0 Python 展示投影 oracle 的实际函数**，只比较两个端都能表达的有限体重语义，不将旧 R0 变为新 OD1 wire，不建立另一个发送入口。

## 本轮新增证据
- 12 个锁定原文件/父候选文件实际 Git blob 核对；父候选自己的 12 个冻结文件仍由其原 verifier 逐一验证。未复制生产源到本目录，复验读取指定冻结源码快照。
- 每个正向访问以父候选实际 Room v6 DDL、原 Java DAO SELECT 以及独立内存 SQLite 合成行开始；保留原行，复用实际旧 oracle.project 与 IANA 2026f 得到日期、千克展示。返回值只允许 PROJECTION_ONLY 或 REVIEW，不含真实源账号、operation、digest、授权、真实回执或可发送字节。
- 原本机 WeightFields 接受首零和零，旧 ManualBatch 词法不允许首零但允许零；原 P1 HC 候选本机有效子集约束 >0 且 ≤1000kg。将其对本次合成体重比较设为保守 **设计子集**，并不升级为对原 M2 的实际数据写入规则；原始值留本机。g 一位小数和 kg 四位小数原精度按 native 输入形状，不能因显示同值吞掉原值。
- 时间：源已有 wall local 分钟及显式时区/offset/instantMinute，按冻结时区证实原值；夏令时折叠的两次原时刻分别保留，缺口/错 offset/不一致原 minute/无可信 zone 待审。不以 savedAt 替代观测时刻，不重写原词法或精度。
- 旧 outbox CANCELLED/未知、源不符合父候选形状，仍不能进入本次展示候选；不授权重发、重复入账或自动构造事实标识。相同展示结果不是同源、去重或回执证明。

## 实际测试
原型 RED：21项中18失败、3通过，exit1；最小实现21/21。独立新增缺失、禁用时区测试发现旧 oracle 接受没有 zone 但有 offset 的通用投影；本手机手录首子集必须具备真实 zone，因此第二轮22项中1失败（zone=None）；新增显式禁止后 **22/22**，exit0。
冻结旧 R0 Python oracle 实际原样完整复验 PASS：IANA2026f，10同存投影、26非法批、18 raw JSON +5 wire、7序列/30尝试；原 H9 24/24 SQLite 合成复验通过，都是既有回归，不重新计为本轮新增。日志在 evidence/，其中 RED 路径已脱敏，原日志 SHA256 分别 f60718df5cba8c6193fe9c21c8e7f94695e72fa5fdd4c2149d9ce78a98104827 与 bb4029c6ac79294fdbb75becb7340dd4a002275b05bffc5f6160526ea7312312；最终 green 原始日志 SHA256 f9782ca80aeb0ea2bf65c8974a70931edae1d5dbf257a008faaed25c0f45f86f。

## 复验
从授权私库按本目录及父 source-lock.tsv 定义，将固定 ref/path 放在 SNAPSHOT/ref/path。需要 Python、jsonschema、tzdata 2026.6/IANA2026f；测试只读源、只创建内存合成库，独立路径，不运行 ADB、不会连接真实设备或服务。

    python3 -B test_projection_probe.py --snapshot SNAPSHOT
    python3 -B SNAPSHOT/f50aacf25121cc007ac95fa923b6a50aa2444809/p0/verify_mobile_contract.py
    python3 -B SNAPSHOT/6f4a0a2306521e2f672ab6f0882a88e61808dc32/docs/quality/od1-h9a-native-read-proof-20261229/read_proof.py --snapshot SNAPSHOT

本批未编译或运行实际 Kotlin/Room、Rust 原生、SQLCipher、Android API36 4K/16K、Windows、真实端间连接、授权、ACK 或 T08。真实 Rust 冻结 projection.rs 与 Kotlin 输入原文只作为源码比对；实际执行的是 H9 Python SQLite 见证、旧 R0 Python oracle 和测试工具，不声称完成任何 V01–V05 native/F2 门。真正端到端闭环必须另证同库原子提交、原事实和回执、失权/断连/恢复、目标成员独立许可。未修改或合并产品、未触发 CI。
