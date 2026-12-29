# H8/H9 · 单条体重原生验收接续（2026-12-29）

本轮目标是完成真实设备前的最后准备，不把测试计划、主机模拟或源码校验计作 Android 原生或双端通过。实际电脑离线；云端环境清点未发现 adb、emulator、sdkmanager、Gradle、Kotlin compiler 或 Android SDK，且无 /dev/kvm，不能代替 API36 现场运行。分别保留 H8 来源与 H9 普通数据合同的原生验证分母。

| 路线 | 本轮独立提交 | 已实证 | 尚未执行 |
| --- | --- | --- | --- |
| H8-A 主机执行取证 | [d05c2c9](https://github.com/ybochuan/HealthDesk/blob/d05c2c90ef45f194a985c5914f808ba59d6981b0/p0/h8a-host-execution-prep-20261229/README.md) | 17/17 主机测试；原 checker 23/23 回归；独占页型、构件、前后取证及准确方法身份检查 | 真正构建、SDK/ADB、4K及16K各8原生方法、真实权限 |
| H9-A 源行 native overlay | [0cddb47](https://github.com/ybochuan/HealthDesk/blob/0cddb470fe31062b1bbcee25e06e2ae6f98e60c4/docs/quality/od1-h9a-native-overlay-20261229/README.md) | 25 个真实源 blob、12/12 主机预检；原8方法及1个专用 guest 保护方法 | 9方法未编译/运行；每种页型独立，实际 MemberGate、T08、源事实身份及后续同步未验 |
| H9 单条手录源/目标展示交集 | [d83e3bb](https://github.com/ybochuan/HealthDesk/blob/d83e3bbe14a10156b9b2b452b5f0804c113e0ad7/docs/quality/od1-h9a-manual-weight-projection-20261229/README.md) | 22/22 新的 SQLite 源行+冻结 Python 展示 oracle 对照；原 H9 24/24、R0 完整回归原样通过；不能因为显示相同认定同事实 | Rust/Android 真正数据/时间/权限验证、源和目标确证、真实交换/回执 |

## 现场最短顺序

1. 用户计算机自然在线且确认隔离验收后，先当地 checkout 同步主线（保全任何未提交内容），核 API36 工具、官方4K/16K镜像和实际页型。优先从现有正式 SDK 镜像复用，不删除现有 AVD；若镜像版本或实际元数据与冻结值不同保留 RED，不擅自放宽检查。两页为不同专用合成 AVD，独立启动、记录真实 serial/boot，禁止使用日用/实体手机。为减少磁盘占用，H8 和 H9 严格串行复用同一对 HDH8Current4K/HDH8Current16K 新专用 AVD；H8 的 m5hc 包与 H9 的普通 preview 包、test APK、随机库根、构件和证据目录各自独立，绝不跨套件混记或沿用旧权限。
2. H8：按 75b3715 实际 overlay 的四文件精确字节和主线产品冻结构建隔离 m5HC app/test，真实签名和 DEX/ABI/manifest 核验，确保三项健康读取权限拒绝；按 d05c2c9 的分阶段工具逐项真实取证并执行指定8方法。任何失败保留真实输出，不自动执行工具返回的命令、不自动授权或假报。
3. H9：另起隔离产品 checkout，按 native overlay 的预检锁及唯一 test-only 文件，构建普通 preview app/test，实际签名、DEX 检查、source/依赖相等后，只执行9方法（8项原读取测试 + 1项隔离环境负控），逐页保存准确方法与构件证据。这个 overlay 不是正式清洁 CI/Release APK；不进日用版。
4. 仅当两个原生准备门通过后，完成 T08 真正非空普通档案保全、真实源/本机原权威身份、H9 B/C 原子接收与回执、M4 实际双端隔离连接。第一条合成体重端到端必须有独立发送/接收/确认许可、原批标识及实际原子回执。断连或回执丢失按原 scope 复核，不盲重发；没有真实确认不得标已同步。
5. 运动工作台由另一条候选分支处理；不与此 overlay 共享产品写状态。用户未批准合并此候选至 main，不覆盖日用，不开启厂商或真实 BLE/HC。

## 状态

本轮三个独立测试工具候选均为可复验准备，未制作实际新 APK、未运行两个页型、未联调手机和 Windows。真实合成方法 H8 每页仍为 **0/8**，H9 每页仍为 **0/9**，批准的真实硬件/权限/T08 后才扩域。若实际门出现缺证，仅继续独立的可逆准备，不跳过任何产品验收。
