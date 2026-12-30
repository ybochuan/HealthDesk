# HK5 第二批 · 单写者合成持久化复核

源提交 `6753e8ee7c27da2007af6643849773af585be839`，父 `339312ea772235aadbe7a52f9cf8012171e83294`。分支 `candidate/hk5-persistent-synthetic-20261230`。只新增 tests/hk5/persistent 下的 disk.py、test_disk.py 和本页。独立执行此目录的测试，首阶段发现范围保持原样。

## 权威状态与提交点

1. 每例仅在 TemporaryDirectory 下显式新建独立目录。外部测试固定每例临时 Ed25519 公钥，子进程只取公钥。复用 ../governance.py 的验签、时效、包族、签名原文身份、版本、撤回和精确包字节检查。对照 p1/core/src/medical_reference_update.rs 的 manifest/remember、perform_install 两次提交和显式回退。无网络或渠道，无 HK4 输入，154 篇均隔离。
2. SQLite ledger.db 的有序事件是唯一活动状态来源。每次 BEGIN IMMEDIATE 后核 integrity_check、域与公钥、事件摘要链和唯一尾摘要。按接收时刻复验签名，离线重放不因事后过期清除撤回。初始包固定为 HK1 synthetic v1。应用前检查外置唯一 head-摘要 目录是否与最近清单事件一致。缺失、重复、错域、损坏或清单旧副本均拒绝，不自动重建、猜包或回到基础版。
3. 为避免刚验签就退出而丢撤回，先将标记改名为 head- 并 fsync 父目录。无法预留则不接收新清单。明确拒绝的清单恢复原标记。更高序号先切换到新摘要标记并同步目录，再提交清单事件及尾摘要。标记只可阻止读取，不能授权安装。跨目录项与 SQLite 没有联合事务，任何中间不一致都封锁，需另行核实。完全相同清单允许重试，重试仍检查时效和累积撤回。
4. 第二次事务重放并检查高水位，精确包 BLOB 和激活事件同一行，尾摘要同事务提交，synchronous=FULL。读回逐个核对已提交 BLOB 与固定重建字节，按重放结果返回等值固定包或撤回禁读。无独立活动指针文件。显式回退只到未撤回的较早前版或基础包，写入回退事件，不降低高水位。全量历史仅适于小样本。

## 实测与失败记录

云 Linux，仓库根目录。首次 RED 缺 disk 模块，导入退出 1，未执行用例。初版 14/14 退出 0。扩测 test_before_fence 先因缺注入点退出 1（子进程 0 而非 73），加注入点后真实复现验签后、标记更新前退出仍可读，断言未抛异常，0/1 退出 1。改为预先暂停读取后通过。

| 命令 | 最终通过 | 退出码 |
| --- | --- | --- |
| `python -B -m unittest discover -s tests/hk5/persistent` | 19/19 | 0 |
| `python -B -m unittest discover -s tests/hk5` | 11/11 | 0 |
| `python -B -m unittest discover -s p1/core/medical-reference` | 17/17 | 0 |
| `python -B p1/core/medical-reference/build.py --check` | 1/1，33 指标、34 来源 | 0 |
| `cd p1/web && node --test hk2/catalog.test.mjs tests/medical-reference-view.test.mjs` | 8/8 | 0 |

V1 catalog.json SHA-256 为 `0717f2fa177689fb31b109765edd88311695e40567c69e43d0ee1537c4b2e8d3`，medical-reference.sqlite 为 `6c1aa909901f318d3d5214931f16252056007c05b2775766e01ef499f0ea4d08`，与 HK0 一致。

以已装 v2、序号 2 开始，子进程 os._exit(73) 五处均命中。退出后新开连接，正常可读或撤回状态另起 Python 进程断言序号、最高版本、累积撤回、活动版本及完整字节 SHA-256。

| 退出点 | 重开结果 |
| --- | --- |
| verified / before_head，撤回 2 | 两者均拒绝打开，未自动复原 |
| after_head，撤回 2 | 序号 3、最高 3、活动 2 禁读。旧清单拒绝，同清单重试后活动 3 |
| before_publish，无撤回 | 序号 3、最高 3、仍为完整 v2 |
| after_publish，无撤回 | 序号 3、最高 3、完整 v3 |

注入 ENOSPC 在清单提交前封锁，在发布提交前保留完整 v2 或按已提交撤回禁读。显式 3→2→1 后最高仍为 3。没有实际填满磁盘、断电或硬件持久性证明。单写者、受控临时目录，摘要链用于检错；整目录与标记一并恢复到旧快照、恶意改写、独立可信防回滚锚、并发和人工恢复流程未验证。没有 Cargo，未运行 Rust 读者或更新器。Windows、Android、真实发布与生产信任均未验收。
