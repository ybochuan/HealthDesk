# H9 · Windows 现场单接收门证据计划与复核（2026-12-29）

本工具仅属于 desktop-r3-receiver 一条验收 lane。冻结产品 f50aacf25121cc007ac95fa923b6a50aa2444809 / tree 209d72cc68d00e052e12066f14b8424d84240234、独立 test-only 接收候选 29c7bf6666397bd6f2b430a33d1c438602671ae0。继承原接收 16/16 主机证据，**不重计**。E/T08 9974096 的真实 SQLCipher 独立切片与完整档案 native 仍由原专线验，不在本工具恢复或执行档案。没有共享 APK/手机真机门或启动生产程序。

## 实际本机完成 vs 未验

- 新 Python host 测试 **21/21**，全部是明确合成的 reported evidence packet（合成 PE header，不执行、不适用真实构件）。额外对之前已授权获取的 17 个 main blob 真源字节实际运行 observer，source hash/原 Cargo.lock/manifest 一致；未编造 git HEAD/status。
- 负控包括非特定方法、0 tests、失败 summary、非零 exit、build-finished 重复/顺序错误、旧 fresh 构件、feature 扩大、错实际运行路径、错 PE 架构、错目标目录、错 branch/后期源码漂移、缺隔离 gate、错误 OCR hash、日志篡改、目录逃逸/链接、重复 JSON key、合成包冒充真实。详见 evidence.txt。
- 本云没有 Windows、Rust编译器/完整 Core native runtime，本轮 **0/1 新 Rust 方法实际编译/运行**。工具不执行任何命令，不启动 Windows、设备、网络、Cargo 或测试 EXE，不读取真实健康/私密/日用路径，不下载依赖、不覆盖日用、不自动信任任何结果，未触发 CI。source-lock 复制自接收候选并独立核其 SHA，仍是 17 原文件。
- checker 输出 SYNTHETIC_FIXTURE_ONLY 或 CONSISTENT_REPORTED_WINDOWS_PACKET_NOT_AUTHENTICATED；native_acceptance 永为 NOT_ESTABLISHED_BY_CHECKER。它验证记录内部一致性、保存的文件摘要及真实证据应有的字段**不是对真实设备或执行过程的认证**。合成包 mode 不可作为 native 模式读取；手工伪造一份自洽报告不是本地实际通过证据。任何 host 测试成功不代替 Windows native，root 统筹真实运行和批准。

## 使用方式（所有动作需操作者确认，只提供固定计划）

生成现场固定参数及未预填成功的 receipt skeleton，工具只 stdout 输出：

    python3 host_plan.py plan --run-id onsite-20261229-a --mode windows-native-reported
    python3 host_plan.py template --run-id onsite-20261229-a --mode windows-native-reported

保存新建 evidence/plan.json、receipt.json。run_id 仅可安全字母数字短横，固定 D:/HD-H9-Receiver-20261229/<run_id>，独立 checkout、target、temp、cargo-home、receiver-bundle，与日用/运动/旧候选路径绝不混用；已有 run/temp/target/证据不覆盖。仅在用户电脑已自然在线且获隔离授权后，现场先建立**全新干净 detached 原 product f50…** checkout，原 HEAD/tree 和 Git 状态按实存档，不清理原项目。Windows 路径、文件均按实际锁；如 Git 行尾不同导致 blob 不符，保持失败，重新独立按原 Git bytes 准备，不放宽锁。不要下载/联网。确保 MSVC x64、已审核离线 Rust/Cargo 实际二进制（不是 rustup 下载代理）、独立 offline cache 与固定 ORT/OCR 等既有依赖；若缺失任何关键依赖就停止。原 rapidocr-core build 可能尝试下载二进制，原 OCR fetch 脚本本身包含网络请求，绝不要自动执行；Cargo offline 不是外部 build script 的网络隔离替代，必须独占环境由操作者切断外网、复用已审核资源。

1. 将从固定 29c7bf6 取出的六个 docs/quality/od1-h9-desktop-receiver-prep-20261229 文件放入 receiver-bundle；先用 host helper 读取实际内容 SHA（不执行 bundle）：

    python host_plan.py verify-bundle --run-id onsite-20261229-a

另在 checkout 使用原四个模型名、从已核固定 source p1/fetch-ocr-models.ps1 取得的 SHA256 放入 p1/core/models。只复制已授权的独立现有模型；不得调用该下载脚本。检查：

    python host_plan.py observe-models --run-id onsite-20261229-a

2. 在 staging 前、后、测试后各一次：

    python host_plan.py observe-source --run-id onsite-20261229-a

该命令只允许真实 Windows 固定 D 路径，拒绝链接/reparse；只读预定17原文件及原 lock/manifest/test 的 SHA，不创建数据、不执行 git。返回源 hash 和 head/tree/branch/status 四个 null，操作者在该独立 checkout 分别用 git rev-parse HEAD、git rev-parse HEAD^{tree}、git rev-parse --abbrev-ref HEAD、git status --porcelain=v1 --untracked-files=all 实测填入。保存观察到的 source_before/source_staged/source_after；初次干净，之后仅原 tests.rs 单独变更，原 product 源锁17中仅 test blob 换为精准 staged blob 59e9b94，SHA256 6c333ffb，主线不受影响。所有缺失/失败如实保留，不将期望计划值填成观察结果。

3. 依生成 plan.stage_argv（固定调用接收候选 preflight，只追加该合成测试），捕获其原标准输出 preflight.log 和实际 exit。无脚本自动执行。按 plan.required_env 设置真实固定隔离 CARGO_HOME/TARGET_DIR、TEMP/TMP、offline、无 RUSTFLAGS/encoded rustflags、无其他构建/候选 feature；需要临时核准独立隔离 cache，不能写现有日用 cache、保留或清理用户数据。操作者实证 gates 全部成立才填 true：独立空 target/temp、离线 cache 检查、网络隔离、无真实 profile/device、无安装恢复、真实 MSVC x64 及非 rustup proxy。用实际 rustc -Vv 和 cargo -Vv 分别保存在 rustc.txt/cargo.txt，记录真实选中工具 exe SHA256（不上传私人用户路径），这两个 hash 的真实性需由操作者核实。

4. 仅在前述门成立并明确批准现场 native 后，依 plan.metadata_argv、plan.test_argv 原参数运行固定 offline/locked/default 无特性、显式 x86_64-pc-windows-msvc/lib/test 且只有指定 method、--exact、单线程，生成 metadata.json、cargo-stdout.log（保留 compiler-artifact/build-finished JSON 与 test stdout）、cargo-stderr.log（保留实际 Running unittests 行）。不得启动安装或日用程序、提权、自动恢复档案、连接设备。使用 PowerShell 7/UTF-8 保存原日志，禁用 cargo 颜色；分别将真正退出码记录为 metadata_exit、test_exit。若失败保留完整日志、原始退出码，不能删错误、补写伪成功、从旧 target 拿 EXE。如真实 Cargo 工具输出无法匹配验证语法，先保留并交给负责人复核，不为通过擅自放宽。记录实际 argv 和 env，不只照抄计划。

5. 只有单一真正链接的测试工件（Cargo stdout JSON 里 healthdesk lib/rlib、profile.test/debug_assertions、feature空、fresh=false，路径为计划独立 target/x86_64-pc-windows-msvc/debug/deps/healthdesk-*.exe）可被复制成 evidence/receiver-test.exe，绝不启动此复制件。原始 Cargo 执行行应对应同一工件；checker 要求 x64 PE32+ executable、非 DLL、实际 binary SHA，native reported 模式还拒明显过小构件。该结构检查不等于执行签名或主机真实性认证；原件仍保留，不覆盖及不重新构建取新 hash。将实际 compiler-artifact executable 路径记 artifact_path。

6. packet 固定只读取 plan.json、preflight.log、rustc.txt、cargo.txt、metadata.json、cargo-stdout.log、cargo-stderr.log、receiver-test.exe。用下列命令计算它们的实际 sha256+size，填 files，plan_sha256=files 中 plan.json 的 sha256：

    python host_plan.py hash-packet --packet D:/HD-H9-Receiver-20261229/onsite-20261229-a/evidence

确认 receipt.json 其他字段均是实际观察（bundle_sha256/pinned_ocr 来自实际读 helper，source snapshots 如上），核对：

    python host_plan.py verify --packet D:/HD-H9-Receiver-20261229/onsite-20261229-a/evidence --expect windows-native-reported

checker 需要精确一个 build-finished success、指定唯一 lib test 工件、同一 Running 路径、实际退出0及唯一一条期望方法通过、1 passed/0 failed/ignored/measured，不能用编译/0个测试/错方法通过替代。返回 desktop-r3-receiver lane 的命名、packet_index_sha256（真实 receipt.json bytes）、plan_sha256、artifact_sha256（独立 native Windows test binary），供 root 后续证据索引；皆只是已提交文件一致性，非 attestation。任何失败留原输入和证据，不覆盖旧证据或跨 lane 复用 index/构件。之后真实原生回归及真实 Accounts/当前权限/H8/H9-B/C、M4、T08仍按独立门，不因这份计划宣称已同步或全量验收通过。

## 本机复跑

    python3 test_host_plan.py

当前文件中未含任何真实 artifact、个人账号、凭据或用户路径。E/T08 9974096 独立运行/旧件和非空 archive 不是本 lane 的 1 个 receiver test；原计划与权限保留，不自动执行，不合并分母。
