# D6 Windows 更新候选 · 统一平台证书验证修补（2026-12-28）

## 已有证据与范围

故障实机及精确临时来宾环境清理均冻结于独立分支 `27dc4a30192b51158870b48c771d8bc512f6d1ae`，详见 [实际来宾记录](d6-guest-r1-actual-20261228.md)。在 0.1.0 的真实更新入口：同版本 200 与无更新 204 正常，0.1.1 清单 200 可发现；应用主动下载立即失败、未发布安装字节。相同包 URL 在同一来宾正常 Windows HTTPS HEAD 返回 200、Content-Length 343610337，fixture 只有对照 HEAD 才记录 package 200。实机控制台记录的是通用连接结束而非详细 TLS 异常文本，不夸大根因证明范围。

精确官方依赖证据：冻结 overlay `reqwest 0.13.5` 的 `src/async_impl/client.rs` 默认用 `rustls_platform_verifier::Verifier::new`，而 `ureq 3.6.0` 的 `src/tls/mod.rs` 默认 `RootCerts::WebPki`，`src/tls/rustls.rs` 从静态 Mozilla 根生成信任库。独立诊断与真实配置 RED 印证该差异；不修改 TLS 验证要求、不尝试关闭、绕过证书或替换生产信任材料。

## 实现

新短名独立工作树 `D:\HD-D6-TLS`，分支 `fix/d6-updater-platform-trust-20261228`，原 D6 分支、主线、用户日用版、真实档案均不动。

- `p1/core/src/app_update_http.rs` 是**仅 Windows app-updater cfg** 的小型 package HTTP 配置；显式使用官方 Rustls + `RootCerts::PlatformVerifier` 与既有 manifest 平台验证策略一致。HTTPS-only、禁止重定向、原300秒全局超时、默认SNI、正常证书及主机名验证均维持。
- `app_update.rs::get_package` 只将既有 Agent 配置抽为这个实际被构建的 helper；原同源 URL 校验、明确签出/OS/session gate、identity 请求编码、HTTP200、包长度限制、取消、`update.verify` 签名以及二次检查版本/URL/签名和安装回执全部保持原样。清单 fetch client 不变。
- 仅 `p1/core/updater-candidate-deps.toml` 的 Windows staging overlay 添加 ureq=3.6.0 的 `platform-verifier` feature；日用 Cargo.toml/Cargo.lock、医学参考更新及 Web 前端字节不变。医疗参考 ureq 仍使用未显式改变的 WebPKI 默认；不因候选 feature 激活而改变默认。
- [新候选锁](d6-updater-candidate-platform-trust.Cargo.lock) SHA-256 `3572c90532f9b8ad23625f1f82f515c027ffc44447e47958af15a4c3dbb3f4d5`。按原包装实际 overlay 注入语义离线 Cargo metadata 解析，随后 --locked 严格重放；580/580 个 package identity、版本、来源、checksum 不变，唯一锁差为 ureq3.6.0 增加现有 rustls-platform-verifier 0.7.1 依赖边。根实际 resolved features 只 app-updater；正常日用 locked metadata 根 features 空且 ureq 未启 platform-verifier，候选 verifier 无 test-only dbg feature。
- 原 `d6-updater-candidate-8c1a23f.Cargo.lock` SHA-256 `94e90c347168b3ad0593e8de4ef8ecb7b8fba86b4303ab484370fac01855a96b` 保留。旧 0.1.0/0.1.1 两安装器 SHA 与前述证据完全一致，旧两个 ISO SHA 亦逐个回算未变。

## 实际 RED/GREEN · 本机离线定向验收

测试先于代码：新 Node 源码门禁首次实际执行 6 既有通过 + 1 指定失败（没有候选专属显式配置）。新独立小 Rust probe 先以原隐式 WebPKI 配置编译运行，真实 RED 3 通过/1 指定失败，exit101（2m08s 首次编译）；RED 保留原始日志。

`p1/d6-updater-trust-probe` 编译真实产品 helper 文件，不是实现副本。使用 Rust stable 1.100.1、MSVC x64、本地已验官方缓存、全程 Cargo jobs=1、--locked --offline；无需下载和宿主监听。修复后实际 GREEN 4/4；补真实 Agent 转换及官方仅测试 probe 的 cache-only 内存证书假根独立负控后，最终实际 **6/6、0 warning、exit0**。正确 SAN/有效期在完全内存合成专用根下通过，错误主机名、过期精确拒绝，未受信任临时叶被正常平台 verifier 拒绝；未将任何合成证书、根、私钥添加到 OS 信任或产品。该 probe 的 dbg feature 只用于官方库的 cache-only 内存测试 API，不进入候选 feature 图；正向 guest TLS 下载仍必须实测，不是本机测试成功即升级成功。

既有 packaging 合同全部局部执行：首次受限 temp 环境三项 symlink EPERM，源码不变而在可建立一次性临时链接环境重跑，完整 **73/73、0 fail、exit0**；另 D6 包装媒体/path/ORT/manifest/恢复门禁 **29/29、exit0**。未跑完整应用 Release、CI、真实新版升级或日用覆盖；不借用既有全绿状态。

可重复验证：在已安装 Windows x64 Rust/MSVC 上，设置独立 CARGO_TARGET_DIR、CARGO_BUILD_JOBS=1、核验已存在官方缓存，运行 `cargo test --locked --offline --target x86_64-pc-windows-msvc --jobs 1 --manifest-path p1/d6-updater-trust-probe/Cargo.toml -- --test-threads=1`。独立 probe lock SHA-256 `23c9d3e6916f94c5112b022913591fd751593a51d101d3224e07d5a82bfd6dcc`，与产品锁分离。

## 新双版本候选构建与新来宾验收

- 原 0.1.0/0.1.1 安装器、锁和 ISO 作为不可修改的证据保留；旧 0.1.0 的下载失败记录不得重写。新版本设 **0.1.2 → 0.1.3**，不以同版本不同字节覆盖既有签名包。用户曾授权仅隔离合成候选，00:54 已明确暂停，待下次本人明确继续，构建从新冻结修复 SHA，两个格外独立的输出目录及新短根 `D:\HD-D6-20261228`、jobs1。复用经核验的官方 Tauri CLI 2.12.0、NSIS、Microsoft介质、ORT/OCR输入及现有仅D6测试签名身份公钥指纹；禁止读取/输出任何生产密钥或密码，不触碰真实健康库。本轮正式签名/正式日用仍无授权。
- 旧版新鲜构建此前耗时 24m57s（0.1.1原生实际 Release），0.1.0 的7m18s是已完成依赖基础上的恢复增量，不能当作从零构建预测。新两套顺序预计约50–65分钟，启动前确认可用空间至少20GiB、避免抢占其他编译。每套重做精确真实锁、EXE Windows 版本资源、OCR与DirectML、真实NSIS/Tauri签名，独立验签/错版/篡改负控、manifest URL/版本、同测试公钥、固定微软介质；任一不通过停止。不得复用旧绝对路径目标对象。
- 两套结果都真实通过后，独立生成新只读 ISO（两个新版本、签名、确切 SHA、公开验签键、经过重新锁定版本/哈希的固定 guest fixture）。真来宾重新确认干净或专用 R2 检查点、无真实档案、断网/no host share。再次经用户在场明确授权专用临时 TLS 信任和合成账户操作后，才启回环 fixture。手动 seed 0.1.2 是测试的第一次安装，不冒称原生热更新。
- 真 upgrade验收：合法同源 TLS manifest、完整未篡改下载与真实 Tauri 验签；先做无信任/错SAN/过期、无更新/不可达、取消/过期下载、损坏/错签名、二次检查204/版本/URL/签名变化等负控；通过后明确安装0.1.3，核真实重启版本及程序更新 receipt、A/B/A合成记录、原件及备份恢复。最后精确清理 test fixture / hosts / TLS信任/密钥并复核零监听。真实C03/C12及剩余C01/C14仍不可提前标通过。
- 正式日用版本组合、正式发布/真实供应商、真实supply签名与全量功能闭包不是这个改动的成果，仍独立审核及授权。

截至本记录时间，**定向代码修复与离线测试通过，原产品完整Release和0.1.2/0.1.3新签名包尚未构建；真实升级等待下一轮**。

## 夜间暂停与独立审查

- 用户北京时间 00:54 明确暂停开发，00:55 确认仅提交推送独立分支。今晚不启动候选构建、签名封包、来宾或临时网络配置；待本人下次明确继续再进入新双版本实测。
- 独立只读审查未发现源码/依赖边界阻断，确认候选平台验证与日用/医学参考隔离，隔离测试 feature 不进入产品。审查认可本次源码修复，不代表真实下载或 D6 端到端通过。
- 停止前从磁盘重新计算的原始证据 SHA-256：0.1.0 安装包 374395cbcff3c8577d2fb858d49f2a461819985a4fa39b2c2e9ae2dfc26d2a47；0.1.1 安装包 039a6060349a2ac30b7ae8616dd0f41d66055700762d18567f2b16d2073d2485；原介质 ISO 97fa1cd94beebdec07adcc51008545dddb7ca38823891da3c2c6c45603b57186；原 TLS 辅助 ISO 254850fa54a1fd7a7249f09af4a55db442502b1f5b76a568016e2b39b43be25d。四项均与原记录一致，未覆盖旧候选或证据。
