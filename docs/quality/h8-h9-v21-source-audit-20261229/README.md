# HealthDesk H8/H9 · V2.1 承接与冻结源交叉复核（2026-12-29）

## 本轮结果（静态证据，不是原生实跑）
按用户已确认的 V2.1 双客户端（独立采集端可选）继续 H8/H9。在 GitHub 逐项只读复核两份前序候选的锁表，而非重建第二套协议。当前 main `f50aacf25121cc007ac95fa923b6a50aa2444809` 相对产品 `cae76e58754a0efd96514ecf2ce5a293b0126c17` 唯一变化为 PROGRESS.md +7 行；产品 tree `dc84803c742e7cc7e3190a4a9eeb5de410a1087a`。V2.1 位于独立文档提交 `e5eac8c071facbe85e1a98a7d0f0c65a64e65a7e`，尚未合入 main，仍是此轮经用户确认的设计基线。

- H8-A source-map 34 行、H9-A source-lock 89 行；合计123个声明。去重后 **106 个独立 ref/path**（71个当前产品路径、35个其他精确提交路径）；全部实际 observed Git blob 与锁表一致。17个跨清单共同路径均一致（包括同产品不同文档提交）。产品路径由三个未截断的 Git 树读取，非产品路径逐个按锁定 commit 获取文件 SHA。不是106项测试。
- H9 声明：20个普通域、30个来源候选、40个未来测试全部 NOT_RUN；引用无悬空、来源无孤立域。所有 production_send/receive 均 false。首个可准备原生只读能力仅自录体重 ADD；私密06f未登记为普通类型。未执行原生运行、SDK、传输或归档。
- 本轮证据保留在 source-recheck.tsv 和 audit.json；verify.py 仅对保存的记录做结构一致性与保守边界复核，必要时用 GitHub 权威对象重新抓取，不用此文件替代远端核验。

## 双客户端优先，唯一原事实与交换
保留现有原生 HcLedger/WeightRepository、桌面 Vault/ingest_ledger 等权威端口。H8 从本机来源确认原事实；H9 使用一个 OD1 普通交换合同，**本机采集/保存不产生跨端回执或出站队列**。可选独立采集端不成为两个客户端启动、离线使用、备份或相互交换的前置条件，不读取宿主库，不沿用旧许可。来源许可、发送、接收及确认的实际授权各自独立；源游标与目标 staged/processed/committed 分离。

## V2.1 六项首交场景与实证缺口

| 场景 | 能复用的既有证据 | 仍需实际验收 |
|---|---|---|
| 只装一个客户端，离线手录或导入 | M1–M4 现有源已合；正式 Android run 52369714173 静态11/11 | 新同源构件真实运行与独立权限、桌面对应本机业务；不能用静态APK证明 |
| 仅批准读取和本机保存 | H8-A 23/23 JVM 及类型编译候选 | H8 8个合成原生方法在4K、16K各跑全；直接 SDK 与真实授权另门；保存不能产生出站任务 |
| 切换成员/撤权 | H8 原 fence 和纯 guard 原证据 | 实际新构件、前台权限与读后失权，原生证据不可泄漏；不得以合成租约代真实用户授权 |
| 目标提交后确认丢失 | D1–D3 合成合同、E原生SQLCipher切片5/5 | T08非空保全及同库事实/回执，原scope核账，真实两端端到端受权；UNKNOWN不换绑定盲发 |
| 同一事实多路径 | D3 94/94 双语精确同源合成向量与H8当前权威头 | H8/H9 原生原值、原身份、源时间/质量、真实别名证明；不以同值同日自动合并 |
| 可选独立采集端离线/撤权 | V2.1 部署裁决、H9所有来源关闭 | 主客户端独立使用，未部署独立端的相关实测标未验证；不得称三端通过 |

## 实施增量 · H8 原生验收证据准备

独立候选 [4ab5b29](https://github.com/ybochuan/HealthDesk/blob/4ab5b29ab39cdc9997a560d34972eec05e6870fe/p0/h8a-native-evidence-preflight-20261229/README.md) 已推送并核对。新的离线验收证据检查器重新读取真实 75b3715 固定 overlay manifest 和 4 个源文件哈希，要求分别对应 4KB/16KB 的 8 个精确方法开始及成功结束、最终 result stream、同批 APK/签名材料、独占 guest/页型及前后状态；拒计数伪绿、重复方法、错构件、错页型。实际独立重跑 Python 23/23，仅验证合成日志及捕获包一致性。原 Android 8+8 方法未运行；检查器不验证真实设备身份、真正签名、运行真实性或生产授权，不启动 Android/ADB。

## 实施增量 · H9 首个原生只读准备

独立候选 [6f4a0a2](https://github.com/ybochuan/HealthDesk/blob/6f4a0a2306521e2f672ab6f0882a88e61808dc32/docs/quality/od1-h9a-native-read-proof-20261229/README.md) 已实际推送并复核，使用真实 Room v6 5 表 DDL、原 Java DAO 7 条 SELECT 和12个冻结源码 blob，在内存 SQLite 3.55.0 上重跑24/24通过。当前 WeightVersion DTO 遗漏 operationId/digest/sourceInstance/schemaVersion；旧 blocked() 对 CANCELLED 可返回 false，不能据此授权新批发送。新准备保守阻断同原记录有旧 outbox 证据的首切片，保留完整原行而不重造事实。严格只读查询、合成数据，V01–V05 真实原生仍未验，无生产接线。

## 现场推进顺序
1. 当前产品/构件再次冻结，真实 H8 原生合成 overlay 只读；Android API36 新隔离4KB/16KB页各自8项逐方法核证，禁止引入生产采集权限。
2. H9 首个单 ADD 自录体重从真实 DAO 原列读取 record/revision/operation/原保存时间、原值/单位/scale，当前合法本人权限及独立原始源证明同时满足，原 WeightVersion DTO 不足以重建完整记录，不伪造缺失 digest 等证据。V01–V05 尚未跑。
3. H8 源 proof 与 H9 历史/组/现有 R0 旧路径的兼容回归独立评审。完整证据后才准备 H9 端到端隔离转交；既有 R0 不能作为新域降级。T08完整非空普通归档、恢复后原历史回执与当前权限分离是必要硬门。
4. 逐普通域、来源与品牌扩展；运动候选目前单独由 Codex 云端继续，SD02 Windows 实测硬门未过。真实 BLE、厂商授权和私密数据交换不打开。

精确来源：[V2.1](https://github.com/ybochuan/HealthDesk/blob/e5eac8c071facbe85e1a98a7d0f0c65a64e65a7e/docs/P5-unified-delivery-blueprint-v2.1.md)、[H8-A 原生准备](https://github.com/ybochuan/HealthDesk/blob/75b3715fab14253756cfa9ba0b0b59de33115fb0/p0/h8a-native-preparation-20261229/README.md)、[H9-A registry](https://github.com/ybochuan/HealthDesk/blob/669a756db0f679f91ca168243878f9f5fd1ba537/docs/quality/od1-h9a-typed-registry-prep-20261229/README.md)、[D3](https://github.com/ybochuan/HealthDesk/blob/ec10badc3c3365364ad4903b13ca97304094f5a9/docs/quality/od1-h9a-f0-20261229/canonical-f0/hc-weight-f0/README.md)、[T08 native slice](https://github.com/ybochuan/HealthDesk/blob/997409631f78805b9194f54e7530acae5cace1b0/docs/quality/route-e-f1-native-archive/README.md)。

## 离线复核

`python3 -B -m unittest -v test_verify && python3 -B verify.py`：本轮实际运行静态验证器自测 8/8（1 正向及 7 负控），exit 0；拒哈希不匹配、缺行、重复、主线漂移、伪报实跑、开生产发送、待验分母误报。此 8 项不是 HealthDesk 产品测试。

本批只读复核，不改产品、协议、默认功能、权限、资料、CI 或日用部署。
