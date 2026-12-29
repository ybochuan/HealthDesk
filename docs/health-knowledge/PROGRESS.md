# HK0–HK1 本地候选进度 · 2026-12-29

冻结方案和源码 631b329763b433a45a829c97a284ad6aedf2333f，工程提交 70f337a78f34c66968c12af3ad7de841a0a5e1d6。分支 candidate/hk01-631b329。只做离线工程验证，新增审核通过内容 0。无安装、推送或远程 CI。

## HK0 兼容快照

- [原目录](../../p1/core/medical-reference/catalog.json) 按 Git LF 计算 SHA-256 为 0717f2fa177689fb31b109765edd88311695e40567c69e43d0ee1537c4b2e8d3。内置 V1 SQLite 为 6c1aa909901f318d3d5214931f16252056007c05b2775766e01ef499f0ea4d08。目录、内置库、编译器、Rust 读者和 IPC 均未修改。33 个指标、34 个来源、9 个旧分类、93 段、10 条 informational。原字段与原单位按完整 payload 核对。
- [旧证据](../quality/medical-reference-source-audit-20261229.md) 只支持 9 项初核、8 条核心表项匹配。程序锁定目录与证据文件指纹，逐项校验来源和规则哈希。规则不自动比较。[糖尿病指南](https://rs.yiigle.com/cmaid/1525739) 复查仍限试读，两项待有权原文。未依据其他地区科普补值。
- [MedlinePlus 使用说明](https://medlineplus.gov/about/using/usingcontent/) 需按材料区分权利。urine-sg:1–3 与 temp:1–2 仅有指标级关联，保留原 V1 和工程对照，V2 不索引这两项正文。体温部位可进一步对照 [NHS](https://www.nhs.uk/symptoms/fever-in-adults/)，尚未完成逐句替代或授权。其余 88 段亦待核。93 段精确出处和临床审阅均未签认，全部来源禁止分发。
- 本轮另查 25 个目录链接，仅记录可见题名 23 个、未核实 2 个。题名不能证明正文、日期、临床适用性或复用许可。原链接和 ID 不改。见文末逐项台账。

## HK1 本地包约定

[生成与只读查询](../../p1/core/medical-reference/knowledge.py) 中 compile_pair 在全新临时目录生成旧三表投影并返回 V2 字节。V2 使用独立 application_id 0x48444B32、user_version 2、healthdesk.hk.local、最低读者 2、版本和序号 1。仅本地工程档。16 MiB 上限和旧目录 4096 条上限保留。只接受相同工具链从固定输入重编的逐字节相同包，比较在 SQLite 解析前完成。跨 SQLite 版本可能拒收。未实现外部分发包签名、撤回和防回退，不接更新器。

- categories 八域，entries 按 ID 保留 legacy 与修订指纹，sections 有位置、段落指纹、审核状态与可空的已确认定位、临床审核人。entry_sources 为候选关联，rules 单独保留原证据。sources 保留原出版者、版本、定位、证据与禁止分发状态。未确认来源等级和授权范围不推断。
- lookup 固定中英文标题、别名、部分拼音和可检索段落。NFKC 只用于发现，参数绑定 instr，按 ID 稳定分页，每页最多 50。无账户、路径或 SQL 查询参数，无查询历史、联网、日志或私密记录读写。锁屏与切人时清理客户端状态仍待双端验证。
- [双端共用样例](../../p1/core/medical-reference/hk-sample.json) 仅在 candidate(sample=True) 和 open_candidate(..., sample=True) 同时显式选择时可用。按 sexual / faq 搜索“样例”应仅返回 demo-privacy，关联 bp 和 nlm-results 仅测试外键。默认包不含此项。正文仅支持纯文本合成样例，尚无正式文章准入。
- topics() 从锁定附录提取 144 个指标方向、9 组医学常识、12 组性健康。均为 proposed，未进入检索包。复合方向仍需分解和核对单位、标本、方法及设备语义，方向 ID 不用作临床指标 ID。

## 本轮实测

在 p1/core/medical-reference 运行，Python 3.14.11、SQLite 3.50.4、Node 24.22.3。原 11 项首次发现 Windows 路径和 CRLF 两个测试问题，改用标准文件 URI 和 Git LF 指纹后重跑通过。新测试先确认缺模块、索引、审核字段、队列与样例失败，再逐步实现。

| 命令 | 结果 |
|---|---|
| python -B build.py --check | V1 逻辑一致 |
| python -B -m unittest discover | 17/17，含旧 11 和新增 6，覆盖误投、破损、超限、附加对象、篡改、审核冒充、注入文本、未知字段、外键、分页与只读 |
| python -B check_hk_reader.py | 6/6，临时 crate 离线单任务，直接复制原读者，核对 33 项摘要及详情并拒绝 V2。需 MSVC、Rust 和缓存依赖，使用 rusqlite bundled SQLite，未构建完整 SQLCipher/Tauri |
| node --test ../../web/tests/medical-reference-view.test.mjs | 6/6，旧前端契约 |

默认 V2 与合成 V2 均 376832 字节。SHA-256 分别为 c4496e67c2348126ccda8020243a6a1cdbdb0ebc67b051b8f29a89d5d81de901、ae60a7555d7d57d6356e34487d8c289d655f9021dd839369e72c9bff9b25711a。未提交数据库。

## 后续门槛

先核两条原表、五段权利和全部出处，补独立临床、双语、授权与撤回证据。进入 HK2/HK3 前核双端真实读取、过期查询隔离和隐私清理。正式更新另验签名、撤回、回退、断电及失败保全。未运行 Windows 或 Android 验收，未接真实健康数据。

## 新增链接核对台账

| 目录来源 | 页面题名或阻塞 |
|---|---|
| [aha-home-bp](https://www.heart.org/en/health-topics/high-blood-pressure/understanding-blood-pressure-readings/monitoring-your-blood-pressure-at-home) | Home Blood Pressure Monitoring ／ American Heart Association |
| [nlm-lipid](https://medlineplus.gov/lab-tests/cholesterol-levels/) | Cholesterol Levels: MedlinePlus Medical Test |
| [nlm-tg](https://medlineplus.gov/lab-tests/triglycerides-test/) | Triglycerides Test: MedlinePlus Medical Test |
| [nlm-plt](https://medlineplus.gov/lab-tests/platelet-tests/) | Platelet Tests: MedlinePlus Medical Test |
| [nlm-liver](https://medlineplus.gov/lab-tests/liver-function-tests/) | Liver Function Tests: MedlinePlus Medical Test |
| [nlm-alt](https://medlineplus.gov/lab-tests/alt-blood-test/) | ALT Blood Test: MedlinePlus Medical Test |
| [nlm-ast](https://medlineplus.gov/lab-tests/ast-test/) | AST Test: MedlinePlus Medical Test |
| [nlm-ggt](https://medlineplus.gov/lab-tests/gamma-glutamyl-transferase-ggt-test/) | Gamma-glutamyl Transferase (GGT) Test: MedlinePlus Medical Test |
| [nlm-creatinine](https://medlineplus.gov/lab-tests/creatinine-test/) | Creatinine Test: MedlinePlus Medical Test |
| [niddk-egfr](https://www.niddk.nih.gov/research-funding/research-programs/kidney-clinical-research-epidemiology/laboratory/glomerular-filtration-rate-equations/adults) | eGFR Equations for Adults - NIDDK |
| [niddk-uacr](https://www.niddk.nih.gov/health-information/professionals/clinical-tools-patient-management/kidney-disease/identify-manage-patients/evaluate-ckd/assess-urine-albumin) | Assess Urine Albumin - NIDDK |
| [nlm-uric](https://medlineplus.gov/lab-tests/uric-acid-test/) | Uric Acid Test: MedlinePlus Medical Test |
| [nlm-uprot](https://medlineplus.gov/lab-tests/protein-in-urine/) | Protein in Urine: MedlinePlus Medical Test |
| [nlm-ublood](https://medlineplus.gov/lab-tests/blood-in-urine/) | Blood in Urine: MedlinePlus Medical Test |
| [nhlbi-diary](https://www.nhlbi.nih.gov/resources/sleep-diary) | Sleep Diary ／ NHLBI, NIH |
| [aasm-tracker](https://pubmed.ncbi.nlm.nih.gov/29734997/) | Consumer Sleep Technology: An American Academy of Sleep Medicine Position Statement - PubMed |
| [who-activity](https://www.who.int/publications/i/item/9789240015128/) | WHO guidelines on physical activity and sedentary behaviour |
| [aha-pulse](https://www.heart.org/en/health-topics/high-blood-pressure/the-facts-about-high-blood-pressure/all-about-heart-rate-pulse) | All About Heart Rate ／ American Heart Association |
| [nhs-weight](https://www.england.nhs.uk/long-read/how-to-record-your-weight/) | 需网页验证，未读正文 |
| [nlm-hgb](https://medlineplus.gov/lab-tests/hemoglobin-test/) | Hemoglobin Test: MedlinePlus Medical Test |
| [nlm-rbc](https://medlineplus.gov/lab-tests/red-blood-cell-rbc-count/) | Red Blood Cell (RBC) Count: MedlinePlus Medical Test |
| [nlm-wbc](https://medlineplus.gov/lab-tests/white-blood-count-wbc/) | White Blood Count (WBC): MedlinePlus Medical Test |
| [nlm-hct](https://medlineplus.gov/lab-tests/hematocrit-test/) | Hematocrit Test: MedlinePlus Medical Test |
| [cn-physical-activity](https://html.rhhz.net/zhlxbx/20220102.htm) | 中国人群身体活动指南（2021） |
| [cn-sleep-literacy](https://www.nhc.gov.cn/xcs/c100123/202404/c30d31cb877749ce94ce23d2c55ad973/files/1733220375762_77083.pdf#page=33) | 工具无法读取 PDF |
