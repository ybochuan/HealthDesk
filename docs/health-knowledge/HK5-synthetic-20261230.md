# HK5 第一批 · 离线合成状态机复核点

冻结 checkout 为 `339312ea772235aadbe7a52f9cf8012171e83294`，直接父 `a6e9da133df33d4e62db24d71ea93f5b38c67912`，祖父 `c548ecfd1182feceb8a51d95746b7fb0658a3455`。分支 `candidate/hk5-update-governance-20261230`。仅新增本页及 [模型](../../tests/hk5/governance.py)、[测试](../../tests/hk5/test_governance.py)。

依据 [HK 规范](01-healthdesk-health-knowledge-library-v1.0.md)、[HK0–4 进度](PROGRESS.md) 和 [第七批边界](hk-source-presentation-alignment-20261230.md)。HK4 共 154 篇未审草稿，准入 0。无草稿输入、读者接线、联网、更新 URL、用户数据或生产密钥。HK2 的 p1/web/hk2/project.py 和 HK3 的 mobile/hk3/src/main/kotlin/org/healthdesk/hk3/Catalog.kt 保留各自固定包入口。两个 Store 只演示同语义、独立状态，不跨程序共享存储。

## 版本与信任

- 对照 [V1 运维](../17-medical-reference-update.md)、p1/core/medical-reference/release.py 的 envelope 与 p1/core/src/medical_reference_update.rs 的 parse、remember、rollback_inner。沿用标准 Base64 两字段信封、固定于各测试实例的临时 Ed25519 公钥、原始 payload 字节验签和 SHA-256 身份。沿用 64 KiB 信封、16 MiB 包、双语说明、300 秒未来容差、31 天期限、正 u32 版本及序号、最多 2048 项撤回。复用 build.unique_pairs 拒重复键。V1 format 1 / healthdesk-medref 及其账本、更新器和旧包均不改。
- 仅测试约定 format 2 / hk5-test，签入 healthdesk.hk.local、schema_version 2、minimum_reader 2、synthetic、包版本、包内 pack_sequence、长度和摘要。p1/core/medical-reference/knowledge.py 两包均为 v1，engineering 只校验拒收。仅从已锁定 synthetic 派生 v2/v3，仅改 SQLite manifest.version 和 sequence 为对应版本。外层 sequence 可独立递增以刷新同一包。先比精确重建字节，外来包不交 SQLite。工具链不同可能拒收。
- 旧序号、同序号异文、降版和同版本异摘要拒绝。验签及上述检查通过先累计撤回并保留高水位。损坏包、离线、中断、模拟 ENOSPC 均不切换包，已撤回活动版立即停读。只允许显式退至仍有效的较早前版或基础版，回退不降低高水位。单写者以不可变状态引用一次替换模拟原子切换。

| 输入 | SHA-256 |
| --- | --- |
| HK1 engineering | c4496e67c2348126ccda8020243a6a1cdbdb0ebc67b051b8f29a89d5d81de901 |
| HK1 synthetic | ae60a7555d7d57d6356e34487d8c289d655f9021dd839369e72c9bff9b25711a |
| synthetic v2 | cd1a2436a95c26cb2328ede35b6b0d740d175e9674956d2b3377d968cd9111c7 |
| synthetic v3 | a15454239d8aa38918e7f22db33ab09aa6b34a06470706fa18b3587c3de1eacc |

## 云 Linux 实测

Python 3.12.14，cryptography 50.0.0，SQLite 3.53.1，Node v24.22.3。测试先行，首次缺 governance 模块，导入退出 1，未执行用例。首次实现 7/8，退出 1，损坏包测试错误要求整份状态不变。按 V1 分离已验证清单与活动包，改验序号已记且原包仍可读，增加撤回后坏包、前版回退与固定输入复建。

| 仓库根目录命令 | 结果 | 退出码 |
| --- | --- | --- |
| `python -B -m unittest discover -s tests/hk5` | 11/11 | 0 |
| `python -B -m unittest discover -s p1/core/medical-reference` | 17/17 | 0 |
| `python -B p1/core/medical-reference/build.py --check` | 1/1，33 指标、34 来源 | 0 |
| `cd p1/web && node --test hk2/catalog.test.mjs tests/medical-reference-view.test.mjs` | 8/8 | 0 |

未找到 cargo，未跑 check_hk_reader.py 和 Rust 更新器。仅内存模型，未验证持久账本丢失或写满、实际断电重启、并发、磁盘损坏、真实离线恢复、发布端原子切换、Windows 或 Android 设备。来源差异与审阅、跨端原生契约、正式签名渠道和发行均另设门禁。本批止于复核。
