# Release 隔离启动诊断 R3（部分验证，非发布验收）

父候选 68faaa2fe8b95d734e21bcd4c3e2b3bea9a9d44c，PR #23 45dccf89a99db6b24664862816da1299ca13f3a3。独立测试侧诊断，不是该 PR 的合并、生产安全开关变化或新运行时配置。当前 CDP transport-error 根因未证实，PR #23 保持 BLOCKED。参见主线现场证据文档以及 [hosted run 34](https://github.com/ybochuan/HealthDesk/actions/runs/52472956444)。

## 最小实现

- 保留原始 stderr 字节计数，流式仅比对固定的完整隔离启动声明（LF 或 CRLF），不留任何输入文本；未知、截断、额外内容均为 unknown，仅输出计数和固定枚举。匹配状态有界，超长未知输入无需继续扫描。
- 失败时补充观察阶段枚举：spawn error、child exit、隔离 token/account/profile、readiness transport/HTTP not-OK/未确认。不是根因推断。
- 原 80 秒、160 次、单探针 1 秒的判定与原 assert、负向无 token 拒绝、CDP、五候选及更新关闭、64 个未编入命令、pre/post provenance 保持。仅修改 smoke 测试脚本和新增独立测试文件；无生产源码、DevTools、CI workflow、权限、安全策略改动。未新建 PR，未运行远端 CI。

## 本机实际 Node 24.24.0 验证

| 项目 | 结果 |
|---|---|
| 新增三个测试 RED | 0/3，exit1，缺失两个待实现函数；非语法错误 |
| 新增测试 GREEN | 3/3，exit0 |
| 原诊断6 + 新3 | 9/9，exit0 |
| 原19 + 原诊断6 + 新3 联合 | 24/28，exit1；四项 symlink EPERM |
| 同宿主同 Node 同独立临时目录未改原19基线 | 15/19，exit1；同四项 symlink EPERM |

四项受限测试是 materialize-release-companion 中实际 symlink 创建：正规化正确链接、拒无精确锁定证据、拒不相关/空/缺失、原 provenance 拒链接再正规化同字节。权限错误不跳过、不替代、不降低，不声称联合全绿。首次联合回归还发现原静态 guard 逐字检查未匹配；恢复原 guard 字面和语义后才获得上述最终结果，原测试未修改。无新候选 Windows VM 启动/真实 CDP/IPC/post 结果。

可复现命令（在有正常文件 symlink 权限的独立合成环境，非真实档案）：

```sh
node --test p1/release-startup-diagnostic-r3.test.cjs p1/release-startup-diagnostic.test.cjs p1/gap01-release-gate.test.cjs p1/release-provenance.test.cjs p1/materialize-release-companion.test.cjs
```

原始日志保留于独立测试环境；下列 SHA256 用于复核，不提交含动态路径的日志：

- RED: 6df811392f871e9a95e4959045961f1b9f57b7be1ea9df36149d66b8ce89d431
- 诊断9/9: 90e4df409c5f973a3fa5b0d02c3a78476cda969a667214c8a66190491915e96d
- 最终联合: 0eb2a2c88db44a0ddb2e7c713f86d470b3aed5cfda338ed770e932b3d8a6d0c3
- 同宿主未改基线: 7e64134b96b73ed2b483764fe8cb3e37cbd66fbf061806150c0391f9210c6cb4

Windows VM 先前原诊断候选19/19不能替代本 R3 未执行的联合回归。下次隔离测试需严格保留正式门，根据脱敏阶段证据决定进一步最小诊断，不开放生产调试入口，未全量实证不合并。
