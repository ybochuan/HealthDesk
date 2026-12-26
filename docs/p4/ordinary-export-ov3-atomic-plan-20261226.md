# OV3 普通导出原生接口原子迁移实施清单

> 已批准方案：`docs/p4/ordinary-export-provenance-wa27-20261226.md` 与 `ordinary-export-ov2-complete-projection-20261226.md`。基线 71b58966/8605012b。

- [ ] 旧生产 IPC 及旧低层 payload 入口盘点；复现真实合成 W12 marker 旧 writer 注入 RED。用户已获知该缺口是官方 writer 源归属，而非能够越权读未知数据或 DLP。
- [ ] 原生查询 `ordinary_export_catalog(token, request:{schemaVersion,locale,from,to})`：从当前 Vault 同源生成只读目录、typed ref/可选字段/原有排序、stamp；严格日期/语言/大小/代次检查。现有 `export_snapshot` 仍为其他只读业务。原生 `prepare_export(token, request:{stamp,selection})` 冻结构造，保存精确请求/120s/nonce/digest/current MemberAuthority；响应只含可读确认的 native 行、格式和数量。旧任意 rows/headers/scope 无兼容通路。
- [ ] 原生 `commit_export(token, request:{permit,digest})` 先校验当前 token、仅消费匹配 nonce、单调超时、来源版本、姓名与会话 stamp，全量二次投影，同一摘要与同 scope，再走现有随机路径、临时明文/fsync/撤权检查 writer；print 只完成 native 授权，不创建字节。 `cancel_export` 仅匹配当前 nonce；旧取消/commit 不得消耗新票；本次修改不开放任意路径。
- [ ] 原生旧合法普通导出、CSV公式、scope、重放、成员切换、私密撤销、恢复和真正在途中断回归使用新实际接口和真实记录，而非绕过新契约。读取当前已存在资料不续期；OS 瞬时撤权复用原有 AccessBarrier。
- [ ] Vue Visit 改用原生目录与 typed ref，保留 14 类筛选、日期、明确选字段/姓名、本地 A4 10 行上限与比较模型；确认框显示原生冻结预览（不是 renderer 自报的表格），准备响应迟到/范围改变、取消、锁定、错误态、键盘/焦点和窄窗可靠。打印仍由 DOM/OS，确认后以冻结 native 行展示；不宣称限制同用户恶改 DOM。
- [ ] 同一候选更新正式 main IPC 注册、Visit、测试和 smoke；旧 raw shape 拒绝，不注册并行旧 writer。真实 Linux 头部隔离 core/SQLCipher、前端完整单元和构建、独立 Chromium 实际组件、Windows smoke fixture 更新但未跑 Windows；不得宣称 WA27 已正式关闭或发布。

