# W-S3-B3 · 单成员显式 scope 备份受控工程候选

真实远端基线 `f66c167e38cdc6359afa9cb4ba59e23088c469b5` / tree `ffa64a3077879c5e74ffba82de12809bac743b16`，遵守 [B1 scope与完整恢复闭锁](w12-scope-s3b1-evidence.md) 与 [B2唯一加密元数据](w12-scope-v2-s3b2-evidence.md)。本批仅隔离的程序自有合成成员档、报告 PDF/私密 PNG/共享柜/W12 合成来源，**不是真实用户或真实供应商数据；不开放真实跨账号、公开IPCs/真实HealthOnly恢复/Family外层发布，不改 main/Windows 日用或公共协作文档**。

## 首轮最小实际范围
- 复用现有 `copy_verified_with_policy` 的固定 native 核心域重建及真值读回检查，抽出私有 `copy_rebuilt_known_core`（报告/原始PDF、日常/修订、随访、睡眠、运动、AI离线历史、尺寸、生活、用药、提醒、独立私密数据与原件、成员记录、共享柜引用及导入账本均原有实际通路）。旧 Full 仍由原 preflight、完整布局、天气权限与清单验证、源事务和返回语义包围，不接受新 header；不改旧 v1 格式。实际固定四天气表 copier 由 `PreparedFullCopy` 保护，拆出共用 `rebuild_full_weather`，仅已有合成 Full 权限测试调用；HealthOnly 分支根本不写这三类旧天气 content/link/audit 行。
- 新 `scope_v2/scope_copy.rs` 与 `Accounts::prepare_scope_fixture/confirm_scope_fixture` **仅 #[cfg(test)]**。非序列化、消耗式一次选择绑定实际 Accounts native MemberAuthority（auth account/member/lease+generation），明确 RequestedScope、随机备份ID、来源是否已有W12与冻结源完整 typed-cell digest/核心 schema+typed-domain evidence（源 weather 内容的内部 hash 仅留内存校验，不序列化/交付），再确认时取 native authority 复核当前身份和同一活源 read transaction、源状态、明确 scope。错误 scope、源变化、失效授权、错误v1/v2/live、未知结构拒绝。生产原 Full/HealthOnly/HealthOnlyRestore 接口未新增，真实源授权不因合成通过而开放。
- 真正重建新加密文件以前使用现有 vault writer/stage；完整复制留在源 pinned read txn 内。无W12仍写唯一v2显式header；Full沿用实际已有 Full 授权和四表复制；HealthOnly从源已有W12仅写固定空骨架，原天气摘要/ID/数量/关联/事件/原件不进入新包。使用 B2独立 CoreEvidence 的源→目标实际核心schema和全typed-domain摘要比较、header严格canonical/唯一digest与W12指针、全部已知核心 domain roundtrip 原件校验。完整新包关闭、sync、再次独立加密 readback，ephemeral StageProof绑定备份 ID/实际 source identity、scope、全文件hash/header digest/实际包含内容 digest；最终再次复核后走本机不覆盖的stage.finish。v2 header事务提交是包内完整标记；尚无新生产 durable 注册清单或接收者/撤权原子提交 fence，不将fixture proof当真正授予/恢复权。后续需补精确stage path绑定和实际故障矩阵，再进入 B3 后续单成员显式恢复/A-B family逐成员选择和新 manifest。
- 本批保留源实际完整 weather policy/原件，未授权 Full 仍通过旧真实动作门明确阻断；HealthOnly只跳过 Full 转移 permission 而独立校验 W12 历史结构，不把真正损坏当可安全来源。旧 v1 完整恢复、v2 scoped恢复请求和真实跨账号授权继续各自闭锁，不自动降级/向生产入口添加新字段。

## 首轮真实 TDD 与验证
- 云端独立源码完整内容树与精确远端f66c167e tree一致；本地镜像commit仅为云端git staging（不能称本地直接fetch真实commit），远端 candidate已由真正f66c167e基线所建。使用官方Rust1.101.0+独占B3 Cargo/target，复制B2已验证锁定的最小 core-only harness：实际 SQLCipher 源码无 fake-storage，仅临时副本剔除 Tauri、rapidocr-core、tauri-build、build.rs、2行OCR lib入口、1个OCR模型相关测试，原生对应其余锁定依赖版本/checksum不改，系统OpenSSL3.5.10。完整 GUI/OCR/Windows 不算已验。
- 真实 RED：只注册三条新实际行为测试及空test-only签名返回 `internal.unavailable`；先修了一条测试assert要求私密Store Debug的编译误用（不用输出敏感数据），随后实际执行 `cargo test --locked --offline --manifest-path <隔离>/p1/core/Cargo.toml --lib w12_s3b3_ -- --test-threads=1` **0/3、3 failed、3.60s exit101**，三条确因尚未实现新scope链返回 unavailable。日志 SHA256 `3228e16d915ec839f416c43c40efc1a34c51e3975ee4a1187bb8d4621fbd353b`。
- 实际 GREEN 首轮同命令 **3/3、0 failed/ignored、632 filtered、12.84s exit0**。实际无 W12 普通源 Full/HealthOnly两明确scope；W12实际合成原件+关联、日常/实际PDF原始字节、真实私密独立凭据与140218 bytes加密PNG+关联、共享柜正控；新包确有/不含相应天气值，原源档与原旧Full文件逐字节不变；新header旧/live读路径拒绝。范围错配、用户选择后实际源记录变化、真实 AccessBarrier.invalidate 后拒绝且没有目标文件。日志 SHA256 `5266c066dedac66f99a0a6ec2c23d470a2d40d37031dca099139bf5be8fdce9a`。
- 暂保全此3项合成实证，后续补stage路径/错误scope/改写内部header和加密 bytes、SQLite max_page_count实际DiskFull、独立进程三处中断与真实 in-flight guard，以及全量实际core与registry；未完成不写成通过。B3新路径目前仅单成员备份/独立读取的受控 fixture，**显式 HealthOnlyRestore、家庭外层 v2 每成员清单、新账号真实权限和registered stage持久恢复仍未开工**。

## 第二轮真实故障注入：单成员自有 staging 与 StageProof

首轮远端实现 `44f9c2769592fcb282a754f562f9d69818b17284` / tree `e93358b46560129067a68f6bb467a795aa502894` 的8项实际blob均读回。本轮继续同一个合成单成员路径；不将这些结果泛化至家庭外层/真实许可/正式双向恢复。

- **真实新问题（RED）**：复制一份完全相同的加密 bytes 到另一个目录中相同备份ID文件名，原 StageProof 只确认 file hash/metadata/源身份，竟接受未拥有路径。新增负控后同一个真 SQLCipher core-only 命令实测 **8 passed、1 failed、0 ignored、632 filtered、23.53s，exit101**，唯一失败 `w12_s3b3_proof_rejects_identical_ciphertext_outside_its_owned_paths`（断言 line 272）。SHA256 `61633b13a3223fd76d714b9122a3610095812cb941fa959193309591cdd0226f`。前置一条使用Family私有字段的编译误用先改成真实native catalog查询，不把该次编译失败计作行为RED。
- 最小修复：StageProof 在真实独立完成标记读取时同时冻结准确的自有 staging 路径与唯一通过 Vault 产生的目标发布路径；verify先拒绝其它路径，即使合法密文相同、备份ID相同。其余绑定保持完整 source account/member、scope、core schema/typed domain、实际包含域/hash/header与文件SHA；只允许 verifier 检查其自身 staging 或 exact destination。这不是跨机 recipient 权威。仍不注册生产 API 或文件路径入口。
- **最终 GREEN** 同命令9/9（3首轮＋6追加，包括受控 worker 静态入口；三次真实子进程由正测试分别拉起），0 failed/ignored、632 filtered、22.98s exit0，日志 SHA256 `27ff48898d292821e0b03e2df1f76bff086a4c634462de2da1c06dae6b85b9a5`。
- 实际错误 header digest 及在 Ready 边界翻转加密文件一字节均在发布前被重验拒绝。目标已存在：原未知但合成的预存文件逐字节不变、stage清除，绝不覆盖；旧 Full 备份和源账号成员档均逐字节不变。
- 真实 SQLite `PRAGMA max_page_count` 限制新stage连接当前页数：含83KiB原报告PDF的实际 core copier 返回现有 `storage.failed`，不能到达 Writing checkpoint，stage/目标都不存在；取消上限的同一真实源重新备份通过，源bytes不变。此为合成真实 SQLCipher 页容量限制产生的DiskFull路径，不等于用户物理磁盘耗尽。
- Writing（封包事务尚未commit）、Verified（真实密文关闭/sync/独立回验/生成proof）、Ready（proof已经复核但未publish）三处实际 `AccessBarrier.invalidate()` 在真实操作中返回 SESSION_LOCKED，精确目标与半成品均不存在，源bytes不变。仅此三处“发布前”撤权证据；**尚无生产持久注册/接收者/最终提交与撤权线性化点**，不得将发布后迟到撤权声称可回收合法备份。
- 三处同样边界实际独立进程（精确测试worker＋本人生成合成根） `process::exit(89)`，不执行Rust drop，获得原生退出码89与唯一所属 .copy，未产生目标发布；错误口令不能启动清理，重新真实正确登录原生 writer.recover 仅丢弃此 owned .copy，catalog仅保留原 v1 backup；原源档/旧Full bytes始终一致。实际OS关闭进程与释放文件锁已证，物理断电、家庭外层中断及registered member恢复的新v2证明仍是未验。
- 实际 `git diff --check` exit0，scope_copy.rs 和专属测试 rustfmt/check通过。当前公共错误码检查只报旧inventory等待总集成调整（非错误字面量 1426→1435，scanned files 132→134），未新增/修改错误码或降低规则；没有直接真实供应商、旧天气许可继承、正式跨账号或出域动作。
- 后续开启显式 HealthOnlyRestore 必须同时实现真实持久源认证、精确v1/v2 source→新的成员身份/目标stage proof，单独审计允许的提醒/天气重新禁用、锁闭私密与共享柜不回滚，不能直接拿本轮 test-only 备份 proof 或原 sourceMember 名自报为外部接收方许可；Family逐成员scope外层、receiver、最终提交栅栏独立。完整Tauri/OCR/Windows仍未验。

## 第三轮：独立许可撤销已实际验证，以及云恢复后专项完整复验

第一次完整core测试在观察到366条 `ok` 时云环境 transport disconnected，未取得641项测试最终退出码、非test编译或可保留完整原日志；本轮不把该中断性输出当作全量通过。云重启工作区完全清空后，已正常Git clone独立分支读回 `4be2360c45995c40fd0dafc8be38c0e62a564335` / tree `7d1bb2bec167f429180dd130dd78a2544b99faeb`。只增原 `p4_weather/history/closeout_tests.rs` 内48行 test；此前保全未执行 checkpoint `test/weather-w12-scope-rights-s3b3-20261226` `cc4f063a3242108c0487b5f6000d7ff1b3c44faf`（其中测试blob `524a376a0f14b19965e3afa7d0119e3be1de8d6d`）现在已有下面真实证据，checkpoint文档原“未验”按历史时点理解，不要将额外未验文档合入主候选。

- 复用已有 `Withdraw::now()` 的 thread-local **只撤销** 合成权利 hook，不添加任何许可、特征、真实supplier/producer。实际已存在 native W12 旧完整记录和健康核心、原先完整 Full v1 加密包；先在授权有效时准备 scope Full，撤回现有合成全部天气权限后，旧 Full 选择在真正确认阶段被拒（`internal.unavailable`），重新准备 Full 也被拒，无目标；不会自动退化 HealthOnly。仅另起明确独立 HealthOnly 选择后，原生受控备份可实际重建、回验新包含真实健康项/明确遗漏、固定空天气原件/链接/事件，原先 Full v1 与源档 bytes完整不变。**这是合成源真实动作门证据，不是真实供应商许可、接收者/家庭/生产API开放**。
- 官方 Rust1.101.0由同云工具链恢复后只读复用，B3独占新Cargo/target；按上节重建同样实际SQLCipher core-only 副本（原有完整产品lock558→剪裁181项，逐项 name/version/source/checksum 与原 lock 一致，没有依赖漂移）。首次冷下载/编译后真实附加目标测试 **1/1、0 failed、641 filtered、2.71s exit0**，编译2m20s，首次裁剪lock重新解析/下载命令未带--locked，不将其写成 locked offline；日志 SHA256 `781e38eb424e476ad1a23366f50538eb240049f5164b2ec0bac8e06450e34563`。
- 随即锁定离线 `cargo test --locked --offline --manifest-path <隔离>/p1/core/Cargo.toml --lib w12_s3b3_ -- --test-threads=1` **10/10、0 failed/ignored、632 filtered、27.30s exit0**，包含前两轮真实故障用例与追加权限撤销。日志 SHA256 `4a1f14e3cf52591885425f2295e9a5b4b121c35481a4e1332310ffaeba069c40`。本候选仅推进明确单成员合成 scope 备份和严格独立 readback；实际单成员显式恢复（HealthOnlyRestore）、新v2家庭清单及真实接收/合法发布 fence 仍闭锁。后续完整642用例与non-test lib结果另记录，不提前标全量通过。

## 移交原生 Codex · 用户暂停天气开发

在 `b1d0f233874c3d7d66500b7b12312906d50b8906` / tree `66222cc3e9250d02fe1c9180b264e12f7cede7b3` 实际专项10/10并逐项远端读回后，按用户最新指示暂停。第二次锁定离线完整core-only 642项回归正在运行时，已实际中断进程退出130；截断日志截至取消可见365个 `ok`、1个ignored、0个已见FAILED、**没有最终 test result；不得算成642全通过**，截断日志 SHA256 `17ce476f062fecb95598aba7870d6c56f2beab6ade4c824ba4e03fa215733a81`。该次non-test lib check未开始。保留第三轮1/1撤销专项和完整10/10专项的真实退出码/证据，不因用户暂停或云重建虚报全量。完整产品Tauri/OCR/Windows仍未验。

接续建议：原生Codex先读取 AGENTS/两份PROGRESS 与本证据及 B1、B2、S3-A路线，保留同一实际已验产品代码（不自动合main/覆盖日用/真实数据），本机隔离执行当前候选完整锁定 core/native/前端集成和原错误码inventory同步；确认全部真实输出。随后分阶段设计/测试明确 HealthOnlyRestore（不能自动Full降级或凭新header自报接收者）；家庭v2加密外层逐已选成员精确scope/覆盖/源与目标证明、柜只一次；真实接收方许可、一次性确认、持久registered StageProof及授权提交/撤回线性化、中断清理和防迟到响应。禁止真实供应商授权继承/真实数据试验；真实Windows/供应商许可/签名与共享天气服务其它独立候选均以对应边界为准。本次只保全B3受控合成备份+独立读取，无新增生产IPC、正式部分恢复、家庭发布或外部流量。
