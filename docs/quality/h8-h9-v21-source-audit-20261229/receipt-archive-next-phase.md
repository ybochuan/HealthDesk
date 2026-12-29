# H9 接收回执与 T08 非空档案承接（2026-12-29）

当前产品基线 main f50aacf25121cc007ac95fa923b6a50aa2444809 / cae76e58754a0efd96514ecf2ce5a293b0126c17，V2.1 上位设计 e5eac8c071facbe85e1a98a7d0f0c65a64e65a7e。续 [原生双页准备](native-next-phase.md)，不另建普通协议或绕过 T08。先补受方原生测试、旧档格式拒新和显示边界；本用户电脑仍离线，云端无 Android SDK/KVM/Windows 原生宿主。

| 子任务 | 精确候选 | 本轮实际证据 | 仍待 |
|---|---|---|---|
| H9 桌面旧 R3 单条体重接收与回执 | [29c7bf6](https://github.com/ybochuan/HealthDesk/blob/29c7bf6666397bd6f2b430a33d1c438602671ae0/docs/quality/od1-h9-desktop-receiver-prep-20261229/README.md) | 17 个冻结源码、3 条原 DDL 和 2 条原 SELECT；16/16 主机预检/SQL见证。1 个真实 Core Rust 合成测试尚未编译或执行（0/1），覆盖提交后丢失回复、重开、原回执及跨代旧许可 | 完整 Rust Core、Windows 合成 run、实际当前授权、新 OD1 受方原子接线 |
| T08 Android 非空档案与旧读者 | [9915883](https://github.com/ybochuan/HealthDesk/blob/9915883c0de78417088b232faf4fd779875af02b/p0/t08-android-old-archive-gate-20261229/README.md) | 25 冻结源码，实际 libsodium1.0.18 + 原冻结 HDMB reader 新10/10、旧2/2；5份完整认证但语义不兼容的合成档均拒，native 0/3每页未编译/运行 | 真正 Android Room/SQLCipher/Keystore、同包同签升级与真实非空保全、批准普通新格式 |
| 旧本机核账与 H9 当前展示 | [4c9cc9d](https://github.com/ybochuan/HealthDesk/blob/4c9cc9dfdf3f609743f0a68a6577f0fe3c7203be/docs/quality/h9-ui-receipt-boundary-20261229/README.md) | 19/19 新 Node 合成边界测试；实际旧本地回执 2/2、F0 32/32 回归分开保留 | 真正 UI/WebView2、H9 native DTO、权限与真实回执 |

### 共同边界
- 接收、预览、受方耐久提交及当前确认许可不同；旧回执是历史核对证据，不能换 binding/generation 或 batch 盲重发。旧 R0/R3 保持冻结，不让新 OD1 类型降级复用。
- 合成源原值/时间/目标展示一致，仅为兼容比对。没有真实原事实身份、当前授权、同库 durable receipt 或恢复 lineage 以前，不生成实际新 outbox、收据或“已同步”。
- 旧归档 reader 的空档契约和历史 Full/HealthOnly 不重解释。新普通-only 的许可、原数据保存、恢复后的原回执映射及新的独立身份，必须真实验证；私密域与其存在性不从普通接口探查。
- 桌面运动分支正在进行睡眠/天气等普通资料同库恢复，保持独立，后续在真实共同模型和原子写入口上合并协调，本阶段不重复建库或接口，不读取真实用户内容。主线、CI、默认功能和日用不改。

### 推进条件
真实环境下一阶段按 [双页验收顺序](native-next-phase.md) 先实跑 H8 8/页与 H9 9/页，再运行桌面单接收测试、T08 合成非空旧档拒新的验证（单独 HDT08Archive4K/16K 安全凭据专用 guest、各0/3，不复用 H8/H9 的 Keystore 环境；先查现有影像并保护旧 AVD，不自动新建或删除）。完整 T08 旧格式、同签升级、原 scope/新 owner 独立恢复、精确原收据和真实双端认证门均满足后，才可以提交单域真实同步功能供审批。各类主机、静态、原生分母不相加。
