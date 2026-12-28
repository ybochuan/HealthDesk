# P5-06f C路 X1 / F0：B2纯合成字段与统计合同候选（2026-12-29）

**后续补充**：原44dc7c8冻结之后已补充[实际Rust纯解码器差分审计](rust-oracle/README.md)，仅收紧合成Kotlin数值负零词法；本卷原始执行日志/工具条件保持原义，未被追加证据替换。

**完成范围**：独立 test-only Kotlin 合成模型、冻结真实桌面TS统计oracle、合成验证及回归。不是生产B2实现，不是 Android/native 权限、加密、数据库、私密归档、真实数据或跨端私密同步。所有源文件均为用户仓库既有代码，测试输入全部人工合成；不接触现有任何私密空间、凭据、原件或健康数据。无生产 Gradle/module/manifest/schema/IPC/ordinary registry 修改。执行完本包停止等待 X2/06f1A 的独立安全授权、主线及T08正式门。

依据：[总纲 dbf92be](https://github.com/ybochuan/HealthDesk/blob/dbf92bee6eb8e7eea8519c3637f696a08f2797d6/docs/P5-unified-delivery-blueprint-v2-20261229.md) 及 [06f V2 7456061](https://github.com/ybochuan/HealthDesk/blob/7456061ab2e31614e299505aa6e5d7d45688c9d0/docs/P5-M6-06f-private-health-alignment-v2-20261229.md)。

## 冻结真实来源和工具

Desktop main 基线 `3a028883af3fdcb542fd90e47a155d7b21e8b132`；移动正式待合M567候选 `b34ecaff306678acbdfecf8f33edacfe5873b059`。逐文件确认下列9个桌面文件两树blob与本次读取文本相同。根仓实际源不复制进此交付；执行 `check.sh` 对 [source.sha256](source.sha256) 中9个实际文件重新SHA256验证。

| 真实文件 | 两树相同的Git blob |
|---|---|
| `p1/web/src/b2-schema.json` | `8b2d113767e6c98299a446d2665e3dfb71c7cd54` |
| `p1/web/src/b2-messages.ts` | `2f1688f3405f8543417001b699ca8c1f652aa04f` |
| `p1/web/src/b2.ts` | `c6a6a79c3c99e9f7a4883aee7a39d6c7727a452c` |
| `p1/web/tests/b2.test.mjs` | `d6328b285f41debcf609af4fe22c6eea594adba7` |
| `p1/core/src/private_space/sexual_health.rs` | `4177df961056f2f779de0c175a90d960bf16145d` |
| `p1/core/src/private_space/history.rs` | `88f7b55c7fb2624a410287b0467227637bd1d3a5` |
| `p1/core/src/private_space/b2_grants.rs` | `53790ae100f295d94a0b60bf25e8234205523c3f` |
| `p1/core/src/private_space/safety_grants.rs` | `a63b80ec8b0e6ce879898751a9ad865ff8d3544c` |
| `p1/web/src/B2Candidate.vue` | `ce7dd4aa02481c7b0c80fa25dc5aca2a041f075a` |

Kotlin/Jackson 纯测试工具严格取移动候选的真实锁与verification metadata；本次完整11个 jar下载并逐一匹配已存 SHA256，不创建新的生产锁。坐标见 [deps.tsv](deps.tsv)，校验见 [deps.sha256](deps.sha256)。

- `mobile/android/gradle/verification-metadata.xml` blob `1411e81e73806521eac80ff8fa50aea078fd52b7`
- `mobile/android/contract/gradle.lockfile` blob `836625a126406855ebfb099b434e41c1d727f3eb`
- `mobile/android/gradle/libs.versions.toml` blob `cc4ea4cf19e9832e49a592d6e776d26ba15f770b`

实际云端 Node v24.24.0，OpenJDK 21.0.13.1，Kotlin compiler embeddable 2.0.21，`-jvm-target 17`（工具运行在JDK21，不宣称真实Gradle/JDK17/Android编译），Jackson core/databind/annotations 2.18.6。使用明确命令、显式deps目录、严格SHA和独立临时产物，不联网查任何业务服务。**原44dc7c8执行时该云环境没有Rust/cargo工具链**；只静态核读真实 Rust `sexual_health.rs` 的 `Event::decode/valid_details` 与history/授权入口差异。实际执行的桌面 oracle 是冻结 **TS** `b2.ts::stats` 和已有 `tests/b2.test.mjs`，不是Rust decoder运行。

## 内容与具体子范围

- `vectors.mjs` 直接读取已冻结桌面b2-schema.json，显式生成“本地test-only event”字段门、合法值/反例、原统计值。以桌面Rust代码为设计依据，不把此Kotlin模型说成原Rust linter；验证合成输入固定as-of=2024-03-01，绝不从系统时间/真实成员数据猜值。
- `Candidate.kt` 独立 Kotlin 模型，读取相同字段表、使用严格UTF-8/JSON解析、有界深度及16KiB，明确section 1–6/9才是事实，7/8是统计/权限页面，拒作为存储事件。新输入显式section/版本，`legacy-fixture-read` 仅合成历史默认section=1兼容验证，新写拒缺section；此本地合同名不是生产wire、导入/迁移能力或权限。
- 每个29 details key对7种可存记录section运行203门控向量；29指标正值与错组、两项原mL来源限制、非测量profile及自定义单位等72条向量。四态Answer/六态TestState、精确decimal字符串、原文Unicode长度/空白/NUL/非法surrogate、未知与明确零、u16 count/u32 duration、日期/闰年/检测日/随访及16KiB边界等有具体但不穷尽的反例。只验证links文本的本地字段语法及长度：没有验证该文本的真实归属，**禁止据此传输链接、自动解析普通记录或历史数据**。
- `oracle.mjs` 调用冻结桌面TS原函数；显式按桌面B2Candidate的null→空展示转换构造合成Row；先核7组手写预期stats.values，再冻结真实TS输出（包括events及calendar）。Kotlin `statistics` 只接人工标定为已有效的fixture rows，从不读真实book、授权、历史或来源。覆盖仅section1计数/时长/分母，未知与0、测试日、section2不适、日期范围、检测/用药同日事件稳定顺序、JS 1.15→1.1及大整数时长合计。原标准单位是派生投影，不改details原值。
- [golden.sha256](golden.sha256) 固定全量生成vec/实际TS oracle输出。生成器的固定期望与源码边界不同于实际运行: **字段/状态验证是候选Kotlin对源规则导出的合成assert；统计是两端真实运行输出逐JSON对比**。依赖hash/源码hash/黄金hash任一错误即停止。RED no-op对照必须触发实际断言失败，而不是编译错误。

### 本次实际测试证据

1. 原桌面TS `node --experimental-strip-types --test p1/web/tests/b2.test.mjs` 3/3，既有原统计/字段双语检查；未运行完整前端套件（不在该隔离源码摘取范围）。
2. 先实现测试与 no-op scaffold，实际 Kotlin RED 正控/统计失败：validation 350/469（空实现主要通过拒绝项；非全部测试均红），stats 0/7，126断言失败、exit1。后替换为最小候选，通过第一轮及下面固定脚本复跑。不是把编译错误算RED。
3. GREEN validation **469/469**（date19, field-gate203, metric72, shape29, state23, strict-new7, unicode17, value95, version4），覆盖全部29字段的section membership矩阵，7/8非法record负控，**不是声称29字段的所有可能值/历史兼容已穷尽**；真实TS oracle stats 7/7；独立Kotlin 与其输出逐JSON一致 **7/7**；实际全部通过，exit0。
4. 后续无吞错宽化，将catch范围限定到真实解析/日期/非法输入异常；重跑 [check.sh](check.sh) 与 `--red` 模式均达到预期，源码/依赖/黄金hash全通过。最终本次日志SHA256（本地临时日志仅输出合成case计数和断言名）：
   - RED复跑 `b772f37abdf4b786f6b44fdf4225e475bb5f69517ee8635b50e1c687bdbda2b3`；固定逻辑断言日志 `RED no-op control correctly failed (1); not a product result`。
   - GREEN复跑 `34c3c10664f7618b0a464ae5f8e2dd1d5375c7caeb94190989b67b670082b350`；固定逻辑断言日志 `validation 469/469 ... coveredFieldKeys=29; stats 7/7`。
   - 测试输出中的统计/validation重复grep只是断言检查，不能把同段输出重复计分。
   - 同一命令后续因测试用时或临时路径不同日志hash正常不同；黄金内容与source/deps哈希必须一致。

## 复跑（合成，独立checkout）

从包含本目录及上述精确源的仓库根：

```bash
# 准备deps.tsv列出的11个已锁jar到一个隔离目录；例如Maven Central
# https://repo.maven.apache.org/maven2/<group以斜杠分隔>/<artifact>/<version>/<artifact>-<version>.jar
# 也可从已有Gradle验证缓存复制；不信仅文件名，runner核真实SHA256。
bash docs/quality/p5-06f-x1-contract/check.sh /path/to/locked-jars --red
bash docs/quality/p5-06f-x1-contract/check.sh /path/to/locked-jars
```

RED模式应由runner确认实际candidate program exit1及126预期失败后返回0；GREEN模式actual program exit0、469/469和7/7。Runner不下载依赖、不调用产品程序，不接受真实用户数据输入；只生成自身固定合成fixture，在临时目录编译、读固定实际源。

## 严格留待下一阶段

- 未执行真实Rust Event测试/底层Rust加密/history/native write/grants；Unicode trim、Rust JSON duplicate detail key/unknown字段与严格新候选差异还需双语言真实decoder冻结共同输入（此处对重复key/未来版本/新写缺section/复杂形状更保守拒绝）。日期与time只覆盖合成墙钟/日期、不证明真实源设备时区、跨端日期差、DST、历史修订/附件/链接/审阅的语义。
- 私密口令/独立密钥、真实当前owner、固定300/120s授权票、失权/窗口/折展、原生事务/SQLCipher、关联/对象/原件、active history与修订/void/restore/源证据/回执、统计授权、独立归档非空恢复/删除、普通无存在性与全部通道、跨语言真实唯一schema/格式/跨端移交均未实现/未验。
- 不创建APK/AAB，不跑Windows/真机/Android原生/CI，不开启生产界面、不导入真实资料。后续独立X2要先由根核对M567宿主、T08实际门与用户范围批准；未证一律关闭。不得将此469+7组合成子范围添加到既有T/M/H验收分母或称“06f完整已交付”。
