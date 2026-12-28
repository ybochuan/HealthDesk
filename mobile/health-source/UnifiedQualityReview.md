# 统一健康来源体系复审与质量修补（2026-12-28）

**基线**：U06/统一候选 `90a001ffd6a747bcfc35be8424ad0b666fca89c6`；U07第三批 `bdfe371217a4860f9985d5e898f0196354f92251`；本次修复从 `0a6138637f15bf6f76a06b6ef692248093dc1b1d` 继续。该基线完整包含 U06、U07 和先前 FTMS/行者 P1 修补，32/32 合成源码/夹具清单的 Git blob SHA 与远端核对一致。main 仍独立，不向生产接线。

## 核心设计质量与实际覆盖

| 维度 | 已有可靠能力（仅合成 JVM） | 剩余产品门禁 |
|---|---|---|
| 来源/注册 | Source(provider/region/instance/transport)、Capability(metric/changes/deletes)、Registry 单一来源指标 | 真实 provider 法律/地区/版本、权限、设备型号能力矩阵；真实运行态状态须结构化 |
| 成员权限 | 完整 Permit + owner fence、一次性票据、版本/issuer/操作/读窗绑定、晚回包拒绝 | 原生账号/设备句柄证明、真实授权代次、跨进程后清理和授权态 |
| 数据模型 | 六个独立指标；体重 kg/g、脉搏 bpm、体脂%、睡眠分段、闭日步数、运动原事实；真零/缺失区分 | 血压、血氧、血糖、体温等尚无统一业务类型；M7已有部分合成 GATT wire parser 但不能等同统一接入；lb 等源单位映射待验 |
| 同步状态 | 13个状态（含 COMMIT_UNKNOWN/REVIEW_REQUIRED），分页中间态/新鲜/旧快照区分，临时页不发布，超限重建 | 原生跨进程增量恢复、超时/取消、持久游标与重建策略；正式 adapter 不能使用旧 legacyFixture |
| 去重冲突 | origin+id、单来源 revision、明确墓碑、旧版重放拒绝、单来源显式选择；本次补闭日唯一性 | 持久账本必须对源身份稳定性、跨读取重放、会话重启做真实幂等；重叠睡眠可保存原事实，不能被下游直接相加 |
| 提交回执 | 合成 Storage 三态 + operationId、同批精确 reconcile，UNKNOWN 停止盲重试 | 原生 SQLCipher 同事务写入、持久操作日志/原生授权 CAS；不等于桌面 R3 回执 |
| 文件 | U07 FIT/TCX/GPX 限定子集、实际 bytes SHA，普通指标文件新增共同 proof | 标准文件实际 parser、授权选择入口、较长实物文件、时间基准、跨平台 XML/API |
| 设备/App | M5、M7、厂商适配的独立边界；华为/OPPO/荣耀、行者/iGPSPORT、HealthKit、SPP/WiFi/USB/NFC 等仍禁用 | 实际授权、适配器、Android 16 原生与真机；不得从接口/占位推断真实兼容 |
| 跨端 | R0 v1 保持不变，phone→Windows 独立已确认的候选路径 | M4 实机网络、R3实际重量接收、未来明确版本协商，体脂/运动等不偷渡旧协议 |
| 测试与发布 | 独立 RED/GREEN、旧 JVM 回归、固定 fixture hash、历史 76 项、R0 oracle | 默认 APK/Release feature gate、完整 Android/Windows、SQLCipher/真实设备与合法真实厂商响应 |

审查结论：统一接口与来源事务架构值得保留，不应为每个厂家重造账本。设计与合成行为已较成熟，但不能作为生产接入完成度评分；没有经过真实授权/原生/跨端证据的路线仍是预留或候选。

## 四项已复现并修正的 P1 缺口

1. **指标值域**（Source.kt / Reader.kt）。原 weight 0 kg、999999999 kg，pulse 0/999999999 bpm 均 STAGED；修补为权威单位/词法检查后独立 REVIEW_REQUIRED（不写、不推进）且 normalize 独立检查，防止绕过。体重现用 >0、≤1000 kg 的保守结构复核边界；脉搏整数 >0、≤300 bpm 与 U07 已有结构上限一致。不是医学正常范围或诊断阈值，超界不截断/校正/制造零；需要原生待核队列后才可保留异常候选供人工核对。原单位和合法精度保留，g 精确转 kg。禁止把 M7 的 lb 或其他未审核单位直接当 kg 或冒充 R0 v1；另作经验证的规范化映射。
2. **闭日步数唯一性**（Reader.kt）。原同 source/metric/授权窗，两个不同原始 ID 同日 1000/1200 均进入合成账本并可见；没有发生真实自动相加，但会给下游制造两份有效日总量。最终有效 proposed 集内按 (local date, frozen zone) 保证单一事实；同日不同 ID/不同 aggregate rule 冲突，不选择大值、不相加。跨页冲突零写/不推进，之前完整快照仍按旧规则；同 ID 更高版本仍允许，显式旧键墓碑和新键重发可在一个合法最终页完成且保留墓碑。旅行跨时区/多来源的本地日归属保持独立，需要明确来源选择；原生跨进程唯一索引另验。
3. **例外与授权失效**（Reader.kt）。原 provider 异常及 owner current 异常可抛出调用栈；源格式非法参数 INVALID、I/O/非致命 adapter 异常 RETRY，InterruptedException 保留中断标志，SecurityException DENIED；owner current 无法给出可信许可统一退役、无旧快照、无旧授权恢复。仅捕捉 Exception 而不吞 JVM Error；存储端异常仍按 UNKNOWN 精确核账，禁止降级为盲重试。原生协程取消/超时和持久事务须独验。
4. **普通文件摘要与事实归属**（Binding.kt / SelectedFile.kt）。之前只给运动 FILE 票据 selectedDigest，普通文件信任合成行自带 origin；现在所有绑定 FILE 必须单一规范 SHA-256，未绑定配置拒绝在 fetch 前；SelectedBytesProof 验同 ticket/page/digest。运动 ParsedFile 仍按原生实际有限解析；普通 ParsedRecordFile 只供受信解码回调，先限长 4 MiB 和计算实际SHA，有限≤100条、独立稳定 locator，无 Delete、无运动假冒；从真实摘要构造 origin，不接受解码器自报来源；解码输入 copy、前后哈希对照、冻结返回事实。同字节同 locator 同事实重放不增记录。缺证、换页、变更字节、超限或非法 locator 拒绝。此处没有通用格式解析器、文件权限或任意路径访问；合成 trusted decoder 不能替代真实授权/格式验证。旧 legacyFixture 仅内部合成测试，生产 Registry 不开放无证明读取。原 SportProof 泛化为 ReadProof，保持 API 运动 JSON 同票同页验证。

## 本次验证

工具链 JDK21、Kotlin compiler 2.0.21、原 Jackson 2.16.1（固定 SHA256 f5f8ef90609e64fec82eb908e497dc7d81b2eb983fe509b870292a193cde4dfb）；以现有脚本同等独立编译固定 base contract 和全部 main/test Kotlin，非声称 Gradle 2.0.20 原脚本执行。

- RED 四个定向真实断言都失败：weight 0 STAGED；同日跨 ID 被提交；意外异常外抛；普通 FILE 无 proof 仍 STAGED 且 digest=null。
- GREEN 四组：8 个指标 REVIEW_REQUIRED、7 个正例；同日同页/跨页/不同 rule 冲突、修订/墓碑重发和空末页状态对账；provider RETRY/INVALID、owner fail-closed、恢复读；FILE 体重+体脂正例、8 个负控（缺 proof、错字节、解码突变、重复 locator、换页、坏摘要、超字节、超行）零写，正例重放不重复。
- 原 U05–U07 及新组完整 `BoundariesKt` 34 条 PASS 日志、退出0（日志条目不是测试计数）；全 FTMS uint16 65,536 输入原回归通过，行者已知详情 + 9负控通过。
- Python 独立重建并核对 18/18 fixture SHA。历史固定上游 JUnit 76/76；R0 IANA 2026f、10 projections、26 invalid、18 raw+5 wire、7 sequences/30 attempts 通过。
- 加跨页测试时首轮误将空末页的单次状态写为 STAGED；实际已有语义为 UNCHANGED 且提交完整暂存、phase=DATA。修正测试预期而非改生产行为，以上为重新编译完整实跑、检查退出值与输出后的最终结果。

## 后续优先级（不在本次修改范围）

P1 原生 owner+加密账本+进程恢复；厂商/设备授权与真实来源证明，统一 adapter 的有界取消/超时、原生前台与 lease 提交锁；闭日唯一性持久索引与旧数据核对。P1 分指标映射补齐血压/体温/血氧/血糖及合法源单位、失效标记；运动 FIT/TCX/GPX 实际长记录/速度海拔字段、独立同步和 UI，不能伪造支持。P2 统一可供 UI 消费的结构化能力/不可用原因目录，支持真实矩阵与许可分开；明确睡眠跨记录冲突待核、同组多指标关联、数据质量队列。R0 v1 不调整，原生/桌面/供应商全部仍未真实验收。
