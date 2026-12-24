# P4 独立进度

## 2026-12-24 · E1a 原生纯联网权限与任务内核（候选）

- S5 PR #9 已按用户批准合入 main `27a4335`，P4 自 `b18e4cc` 无冲突同步至 `3f9b4ef`，原 7 份 E0 文件保留。三路 6.2 Astra Ultra 分别实现权限、任务状态与错误契约；第四路独立安全复核。仅 P4 独立分支推进。
- 原生 `network_policy`：8 个明确用途、设备/账号/成员域，默认拒绝，私密无可表示权威；现有程序及参考库升级保持独立，P5 保留不可颁发；定位与预警是本机能力而非网络能力。签发及再核对绑定安装、scope、principal、member、代次、目标、service、各 revision、任务号、精确业务摘要及截止点；AI 一次性冻结请求确认（包括 loopback），probe 只允许合成类型。暂停/恢复及独立设备 invalidate 换代；过期、权限变化、安全时钟回拨拒绝；原始有效期不得续期。可信 native snapshot 的产生及实际账户/OS 生命周期挂接留 E1b。
- 任务状态机覆盖 E0 十状态 100 种转移组合，进程内唯一 issuer + 检查溢出，非可复制 Dispatch 与仅用于回调关联的 Attempt 分离。发送/重试前匹配实际 RequestStamp，交付前再核授权及当前 attempt；拒绝重放、错任务、错用途、旧 attempt、取消/撤权/过期迟到，终态不复活。连接10s、总120s 并受更短原始及当前授权期限限制；天气仅明确发送前瞬态失败最多重试2次，未知送达/AI/非瞬态失败不重试。实际业务字节摘要计算、受限 DNS/TLS/peer、超限、取消传输及真实发送唯一性仍属 E1c；此处没有网络传输。
- 错误注册 92 项/26 域（增加 ai.permissionDenied、ai.authorizationChanged、ai.timeout、ai.cancelled，正常中英文案、原 65 旧串全部零回退）。其余 11 个仍是 E0 计划，不冒充已支持的真实厂商错误。公开清单标题由注册表计数与日期生成；原错误语义保留。
- 验证：授权单测 TDD 第一轮 5 红/3 绿；独立 revoke 新测试先红后绿。任务转移 TDD 红→绿，首次根集成 21/22（单调时钟夹具次序错误，未削弱守卫），最终根用 Rust 1.100.1 对实际 `network_policy/mod.rs` 与实际生成 `error_codes.rs` 独立联编 `rustc --edition=2021 --test -D warnings`，25/25（11 grants + 14 jobs）通过；独立审查补进程内 issuer 唯一、请求冻结验证、独立撤权、单一单调时间与缩短期限。Web npm test 290/290、vue-tsc/Vite 构建成功（既有打包体积警告）、打包契约7/7、错误码 --sync/--check（73 个 Rust 文件）、P4 静态 8/13/10/15（4 adopted）/85/5 负控、git diff --check 通过。
- 25 项只证明纯内核：N01–04、N05–09、N16、N19–22、A13–14/A16/A18 的部分策略守卫由合成单测覆盖；85 条 E0 整体验收仍 notRun，N15/N17–21 实际存储、备份、默认 IPC/监听和真实权限尚未验证。完整 Windows cargo test/build 已单列 CI 待跑；本轮不改正式配置、不注册 Tauri 命令、不接真实密钥、不联网、不修改数据库/设置 UI、不覆盖日用版或触碰健康档案。
- Windows 全量复验 [51551303031](https://github.com/ybochuan/HealthDesk/actions/runs/51551303031) 17:26 实际日志：专项 network_policy 25/25；完整 cargo --lib 196/196、--bins 45/45（0 fail）；默认原生编译、Web 290/290 及生产构建、打包 7/7、错误码和 E0 静态契约均通过。CI 产品树与 f6035bc 一致，唯一附加 Windows workflow；E1a 候选阶段通过，真实权限/传输/厂商仍另验。\n- 下一步 E1b 原生账号/成员 authority、系统凭据安全存储、CAS 和撤权/恢复真实生命周期；E1c 受限传输与实际合成端到端检查。D6、P5 仍独立待办。

## E0 历史记录

2026-12-24（UTC+08） · E0 契约候选

- 用户授权四路 6.2 Astra Ultra 并行审查。网络权限、天气、模型 API、证据分析均已返回；采用统一 API、明确错误分层、城市级独立定位、账号与成员授权区分、可追溯确定性证据、设置仅管理配置 / 两项工作台独立业务页等裁决。
- 设计基线 a4ea01f6；现有 main 681f4098、S5 PR #9 原候选独立。当前分支仅 docs/p4 与实施计划，不修改根 PROGRESS.md、AGENTS.md、settings-registry.json 或产品源码。
- 实际静态验证：Node v24.24.0，node --check docs/p4/check-contract.mjs、node docs/p4/check-contract.mjs 退出 0：8 用途、13 预设、10 状态、15 拟登记错误语义、85 验收；5 个负向控件拒绝。83/85 或 85/85 实测之类说法不适用：所有验收状态 notRun，静态结构通过不等于产品/厂商/Windows 验收。
- 后续：E1a 原生纯策略；先写失败用例，再实现受限权限和状态机。E1b 凭据及账号/成员生命周期，E1c 受限传输。S5 合并后才修改设置入口；D6、P5、真实天气/模型联网验收独立，不改日用版。
