# H9 Windows 原生接收单门：严格离线准备 R2 建议（未批准／未执行）

日期 2026-12-29。独立纯文档候选，不改父验收计划 96d47d973d1945a748c939166bd66dabeb28811b、源码或门禁。原 Windows **0/1**；R2 **0/1**，未批准、未启动 VM、未复制资源、未构建、未运行，不能作为通过。Linux 原生辅助记录 d57d5cc57a4ee068a742c7eabaf890de77db2fb7 的 H9 1/1、原 R3 8/8 不能替代 Windows、真实 wire 或正式授权。

## 冻结对象

产品 f50aacf25121cc007ac95fa923b6a50aa2444809，tree 209d72cc68d00e052e12066f14b8424d84240234；接收候选 29c7bf6666397bd6f2b430a33d1c438602671ae0（原6文件bundle、17个源blob）。原测试源码 Git blob 2b3b8925c5f3bbd24902f2c233477329017f0878，精确追加后 blob 59e9b94c09c32a15fdd87f7b43e02707720fef88、SHA256 6c333ffbfccf5b1c5687cd09cbb09fd351ba7cd765a68fe3bd9b797f4748f7d9。原 Cargo.toml SHA256 9a5e614f54a59cf44e5d0e3ad37a14e49cac0120dfcb49626af8bae80dc21b80、原 Cargo.lock SHA256 98b75387a74939b202807043c811761dc473ff2483d21d58a17449ab7b61ac79。不改 manifest、lock、生产 feature、源码、测试方法或授权。

唯一方法：r3_delivery::tests::h9_single_manual_once_lost_final_reply_reopen_and_exact_receipt。真实 Rust lib/SQLCipher、MSVC x64 PE测试构件、仅合成Vault。禁止真实个人数据、账户、设备和实际网络业务；本机回执不等于活设备 ACK。原计划固定 D:/HD-H9-Receiver-20261229/<run_id>，真实离线隔离、CARGO_NET_OFFLINE=true 和完整证据结构，不能以其他环境伪装为相等。

## 宿主只读预检结果

现有 T02-B 独立构建曾使用的 Windows MSVC x64 工具，实际读版本及文件 SHA256：

| 工具 | 观察版本 | SHA256 |
|---|---|---|
|rustc.exe|1.100.1 (20ddd0171 2026-11-25), host x86_64-pc-windows-msvc, LLVM 23.1.5|f541bdcfb8aa8d620aaefd9d61ef2766261e8aac163f63e210935093d72f92d2|
|cargo.exe|1.100.1 (3acc79c0c 2026-11-05), host x86_64-pc-windows-msvc|2f6ad610878d6bfcb3440ec9164f4260a009527446dde776917dd5d15ce01786|
|cl.exe|MSVC14.51.36231/Hostx64/x64|b0a1818ebae6da7f18230a84e76ce839212584ac4c2ab55b97a0d5268085da57|
|link.exe|同工具集|a8c42e25c91ca2453e1110540ac08f0fc12d7539454a11b9af8baeecb469837d|
|rc.exe|Windows SDK10.0.26100.0/x64|65db0d7b4f10ba0f55973fd9356543a556da9ec1c777a0c05f05a0329c8a100a|

以上是现有宿主观察，不代表干净VM已装或完整官方来源已验。实际在项目 .p0 私有工具目录及已安装 MSVC、SDK 中；Perl工具路径参考已批准的T02-B环境。目标VM须独立确定获准官方安装来源、完整清单、工具版本/hash、合法使用且非rustup下载代理；不复制商业工具链、个人设置、凭据或宿主账户目录。

T02-B现有原锁 SHA 与 H9完全相同。只读 cargo-home-clean/registry/cache 共575个crate，125746836字节；实际计算 H9 frozen Cargo.lock 中557个registry包的每一压缩crate SHA256，**557/557一致、缺失0、变更0**。这不证明新 VM registry index、解包、构建已验。原 rusqlite0.37.0、libsqlite3-sys0.35.0、bundled-sqlcipher-vendored-openssl/serialize 特性保持，真实链接以后验构件为准。

四模型现有合成构建资源重新哈希：

|模型|SHA256|
|---|---|
|ch_PP-OCRv5_det_mobile.onnx|4d97c44a20d30a81aad087d6a396b08f786c4635742afc391f6621f5c6ae78ae|
|ch_PP-OCRv5_rec_mobile.onnx|5825fc7ebf84ae7a412be049820b4d86d77620f204a041697b0494669b1742c5|
|ch_ppocr_mobile_v2.0_cls_mobile.onnx|e47acedf663230f8863ff1ab0e64dd2d82b838fceb5957146dab185a89d6215c|
|ppocrv5_dict.txt|d1979e9f794c464c0d2e0b70a7fe14dd978e9dc644c0e71f14158cdf8342af1b|

旧 onsite-20261229-a 实测 HEAD/tree/detached符合冻结，唯一测试源已修改且 staged 哈希正确，原manifest/lock相符，但 checkout 是 D:/HealthDesk/.git 的 linked worktree，四模型缺失、独立缓存/target/完整证据缺失。绝不复制、重用或清理旧 worktree，不操作日用仓库。

## ORT冲突的明确原因

实际冻结 ort-sys 2.0.0-rc.15 crate SHA256 8d22b0417f1838db5a3ac0b3f98dfe39f6fb73624aa0a27c6bbb5040b9c7db2b，与正式锁相符；rapidocr-core0.3.1 的正式 download-binaries 特性不变。读取锁定依赖包 build/main.rs、build/vars.rs、build/download/mod.rs：CARGO_NET_OFFLINE、ORT_SKIP_DOWNLOAD、ORT_OFFLINE true/1 会使 should_skip 在检查缓存前设置 link_error_generic 并返回。因此即使存在完整缓存，也无法以旧计划强制 CARGO_NET_OFFLINE=true 走原 Pyke 分发缓存路径。这是该固定版本源码行为，不是假装本轮实测。

T02-B原运行使用 Cargo命令 --locked --offline、CARGO_NET_OFFLINE明确未设置、独立ORT_CACHE_DIR，但其测试不能借作H9通过。现有缓存相对位置 dfbin/x86_64-pc-windows-msvc/f99aaef23f12986abb05924c944d8433521263ad756b462df762a5a982c98405/；实际文件：

|文件|字节|SHA256|
|---|---:|---|
|onnxruntime.lib|359948106|62264c006c6071c95d0a2a08e50082015f8da1dfa2de08a8909086c6f76d0a47|
|DirectML.dll|18527776|9c9e6d822561c6c41b90e6994b3e8857cf1d66dbfb1e0c4c799c7c89b4e92da1|

这两个哈希和缓存目录名只证明当前文件内容，不证明官方归档真实性。须查原授权的官方分发来源、原归档hash或可信采集记录并确认许可，缺证停；禁止自行下载安装补齐。ORT_LIB_PATH/ORT_LIB_LOCATION 虽在 should_skip 前提供库，但切换为 UserProvided，少原 Pyke 分支的 DX/DirectML 链接依赖，不认作现成等价替代，不擅自加入LINK/RUSTFLAGS，不改成动态ORT或改feature。

## R2 拟议严格离线方案（须独立批准）

单独的新证据格式与新评审，不修改原96d47d9 checker，不用R2绕过旧环境相等规则；仍保留旧0/1。获批准、容量和条件均实证后才执行：

1. 专用干净 Windows 隔离VM，真实断开外网设备、无真实用户/profile、无共享写入、无设备/业务网络，实际系统级隔离前后记录；普通正在联网的宿主不得声明隔离。Cargo offline不是网络隔离。只在已获批离线介质预置软件材料后进行，禁止静默修改宿主防火墙或中断其他工作。
2. 新run-id在VM内 D:/HD-H9-Receiver-20261229/<new-run-id>，全新独立checkout/target/temp/cargo-home/ort-cache/evidence，初始target/temp为空。经授权固定原Git对象范围转移，真实Git commit/tree、detached及clean确认，不合成不同commit；新独立Git库的绝对git-dir/common-dir均在新checkout自身 .git内、无links/reparse/alternates，拒绝继承Git env、活动worktree指针或复制.git、hook、远程配置/个人凭据。无法获得独立原对象便停止。执行原bundle唯一追加源码，事后逐锁hash确认唯一差异。
3. 只授权冻结原锁557个压缩crate和必要registry index，目标CARGO_HOME重新解包、按lock checksum；不复制credentials/config/已有registry src/target。4模型和原ORT分发相对路径中的2文件均实际验证SHA+size+来源及前后清单，允许已审核输入采用只读资源、不与其他任务共享写入；任何缺失停止，缓存不能fallback下载。实际网络隔离与完整缓存均是硬门。先核 ONNX Runtime/DirectML/模型及微软工具链、第三方组件的使用和再分发许可；禁止把商业组件或未授权runtime提交私库/公网，也不把个人用途许可视为可再分发许可。
4. 新独立R2仅在真实断网与上述缓存完整的共同条件下，保留 Cargo --locked --offline --no-default-features --lib --target x86_64-pc-windows-msvc、原锁原manifest原feature精确方法，**明确 CARGO_NET_OFFLINE absent（非false），独立 ORT_CACHE_DIR 指向固定新run/cache；ORT_LIB_PATH/ORT_LIB_LOCATION/ORT_SKIP_DOWNLOAD/ORT_OFFLINE/ORT_PREFER_DYNAMIC_LINK 等覆盖变量均无值，无任意RUSTFLAGS/CARGO_ENCODED_RUSTFLAGS**。这样允许原Pyke既有缓存分支而无需联网；缓存缺失/链接失败如实保留，禁止改源码/依赖/链接策略补成通过。原 CARGO_NET_OFFLINE=true 门仍不改变。真正执行保留--message-format=json、唯一指定方法、-- --exact --nocapture --test-threads=1等原计划参数及独立实际metadata。
5. 原证据严格保留：真实stdout/stderr、compiler-artifact/build-finished、实际一次指定方法通过、退出0、1 passed/0 failed/ignored/measured、x64 PE及artifact SHA、工具链SHA、实际source前/staged/后状态、模型/原锁/独立目录、无真实profile/device/安装恢复。R2额外真实网络隔离、来源和cache前后清单/hash、环境变量明确absent；独立审核新parser fail-closed并保存原始日志，绝不能伪造为旧schema通过。任何不符、未知、无法取证即BLOCKED，不启动日用、不宣称真实双端。
6. 只读时宿主 C约91.5GiB、D约103.4GiB富余，不代表VM具同样容量。检查VM实际磁盘、内存、完整原对象、工具链/SDK、压缩包+解包、ORT约361MiB、模型和独立Tauri/Windows target空间，设置经审批容量安全余量及停止条件；不要与其他业务/知识库构建争用资源。容量不足保持待验，不删除其他数据或改宿主磁盘。只按授权执行一次独立实测及必要回归，不新CI。

## 状态边界

原 Windows正式门96d47d9仍0/1，R2 0/1样本未执行。当前仅准备证据与技术说明，未有用户对变体的新批准；下一次缺工具链/合规源/真实网络隔离/空间继续 BLOCKED，不改旧门槛。真实Android↔Windows wire、设备绑定、独立读取/保存/发送/接收/确认许可、真实ACK及正式发布均独立未验；不合main、不启动CI或发布日用。
