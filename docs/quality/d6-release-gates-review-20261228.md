# D6 新双版本封包前独立复审与定向修补（2026-12-28）

修复基线 `a3517d94bd3e9c74d83afcc851a3fc77e12c6147`。前次 6/6 Windows Rust trust probe、73/73 包装回归和旧来宾实测属于基线历史。本次不改变候选 HTTP/TLS 客户端、签名、安装回执、错误码语义、医学参考、默认 manifest 或旧构件。禁止将云端静态测试视为真实下载或升级成功。

## 独立复审及已补事项

- Dot 云端逐个重新计算 13 个精确 ref Git blob hash，一致；原 D6 静态门禁 7/7。新旧冻结 Cargo lock 的 580 个包身份/版本/来源/checksum 全部一致，唯一依赖边变化为 ureq 3.6.0 增加 rustls-platform-verifier。新锁 SHA256 `3572c90532f9b8ad23625f1f82f515c027ffc44447e47958af15a4c3dbb3f4d5`。
- 独立 Codex 云端审查在原冻结树实际发现 `npm test` 418/420，错误码登记 `inventory.filesScanned` 146 而认证扫描实际147；父提交通过。一次性副本 `node p1/web/scripts/error-codes.mjs --sync` 仅变更这一行，再实际复验 420/420。此候选采用该唯一注册表变更，不改错误码含义或扫描规则。独立审查还实跑 63/63 + 7/7 D6合同、12/12 更新前端、15/15 session runtime、6/6 浏览器合成 IPC（与其他测试有重叠，不相加）。本候选树尚无完整 Web/Windows CI 新证据。
- 封包入口 D6 参数组原允许不指定 CandidateLock。补强：必须明确传入锁；记录入口源锁 SHA-256，在最终输出发布前复核源锁与 staged Cargo.lock 均未变化。同时确保生成的候选 NSIS 安装器不超过产品 512 MiB 接收上限。新静态门禁先以原脚本实跑 7/8（明确新增测试失败），最小修补后实跑 **8/8**。真实 PowerShell AST/行为、Rust/MSVC 及签名封包尚未跑，不能当作真实脚本负控通过。
- 仍存在前一轮辅助介质记录的证据问题：精确 Git blob 原件 Fixture.cs SHA256 `17cfc3944a7b730aec9abe19645040139c21d3bd375eab2cccd27bf0dfac103f`，FixtureTests.cs `4ac99ff891d7d3cd0f6ef2f887b89558a0034b4905bfcb67be26036828a57f5b`，不同于原 GUEST-HELPER-SHA256.txt；逐项检查 LF/CRLF、有无 BOM 和尾换行常见变体均不匹配。原因未证实。历史介质/旧哈希原封保留，不重写旧验收；新 0.1.2/0.1.3 必须生成独立 fixture 与可追溯源、二进制、锁、签名、公钥及安装器 manifest 哈希清单后再进入 VM。

## Windows 恢复后的阻断门禁

1. 从本候选精确 SHA 新干净短根构建；实际完整 Web 复跑及 D6 前置合同、PowerShell AST/实际门禁、Windows trust probe、源及 lock SHA 和保留旧两个版本/ISO 的摘要均核对。先核磁盘至少 20 GiB、官方 CLI 2.12.0、MSVC、OCR/DirectML、NSIS 和微软离线 WebView2，保持隔离。
2. 使用既有 `Clear-D6OrtOverrides` 和 `Assert-D6OrtCache`，验证已审查 ORT cache 路径与锁内 onnxruntime.lib / DirectML.dll 的长度及 SHA256；记录实物断言，不能将非空检查视为完整核验。保持已验证来源，禁止用未审查 ORT 或跳过 OCR。新封包入口候选依赖锁必须为上述 SHA，并实际验证 `--locked`。
3. 顺序构建 **0.1.2 → 0.1.3**，独立输出目录，原生 EXE 版本资源、实际 OCR/CRT/DirectML、NSIS、微软介质、包/签名/manifest/锁及测试公钥逐项绑定。必须独立验签并执行错签、损坏包、错版本和超限等拒绝检查。测试签名使用既有授权隔离身份，只记录公钥指纹、不导出签名秘密。
4. 两个真实签名包均验收后再生成独立只读新来宾介质。隔离/干净状态、临时测试信任另按用户授权；正确 TLS 与签名后真实下载，签名/取消/会话锁/变更重查等既有负控。明确安装后验证真实版本、重启回执及合成 A/B/A 数据/原件/备份恢复。测试信任与临时资源精确清理复核。当前真实升级及 C01–C14 未关闭。

不合 main、不替换用户日用、不主动触发远端 CI。后续真实 Windows 和正式发行证据分开记录。
