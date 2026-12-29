# 旧 R3 本地回执核对 → H9 统一展示边界（独立合成准备）

基于当前 main f50aacf25121cc007ac95fa923b6a50aa2444809、V2.1 e5eac8c071facbe85e1a98a7d0f0c65a64e65a7e、既有 F0 四轴展示 b1e2d2cfe5b984df38d294d0e3c779424d4695a6 与 H9 体重展示交集 d83e3bbe14a10156b9b2b452b5f0804c113e0ad7。

当前桌面 LocalReceiptCheck.vue 本地核账采用原 bindingId/generation/sourceInstance/batchId/digest 输入，实际 localCounts 响应仅 batchId 及三个计数，文案已明确“本机已入账”并非手机 ACK。不更改原 R3 功能、入口或原句。H9 不能把既有本机核账接口冲洗为新协议的当前确认，也不能把合成 PROJECTION_ONLY 解释为源权限、实际已冻结或可发送。本批仅独立准备未来适配展示，旧 API 独立。

## 实际对照
- 9 个 Git blob 精确核验，其中实际当前 TypeScript local-receipt.ts 与既有 F0 projection.mjs 原样动态加载（Node24 原生 TS 类型剥离）；旧本地核对 2/2，F0 原 32/32。
- 新测试适配器 bridge-status.mjs 只给本机事实展示，旧函数按真实五字段分别解析原请求和当前表单且要求逐项相等、合法当前测试 scope/epoch/请求号。旧 counts 为本地历史检查，不是 H9 当前回执；同一个 batch 换 digest/绑定/代次/实例/请求即未确认；错回执或畸形计数保持未知。历史未改变不等于新授权。
- H9 source PROJECTION_ONLY 只为展示交集的合成证据。原值零可在本机显示，但不因此获得新同步 PREVIEW/SEND/RECONCILE 动作。H9 现无正式接收/确认，不因任何自报 COMMITTED/ACK 或旧计数得到当前已确认状态。当前统一发送按钮等原生证据另审。
- 旧 epoch/锁定/缺 scope/异常记录与未知域直接中性隐藏，不访问测试 legacy/source。不是实际普通私密域存在性、端间授权或真实 UI 渲染证明。

实际 RED：初始隐藏 stub 3/18 通过、15/18失败，补测试展示逻辑18/18；复核新增缺/空/非数字 scope epoch 负控后18/19，修复后 **19/19**，exit0。回归实际旧2/2、F0 32/32分开保留，不累计为19新增项。完整最终日志与原 RED 统计在 evidence，原始日志 SHA256 4b89c7f4f95e17b2051dec56c40b7ae29f6323abce8b09c0d093fb645e25c660 / 9dee5731f1b507fd3ab542f9ee0d26f9904a12113fdc5d718fdd51d4eee78612 / 8f92d7e1bc1eb0ba32b2c7ff79052801c6488a0f566e9d9f06af6abe61f32638。

## 复验
按 source-lock.tsv 从授权私库导出 SNAPSHOT/ref/path，不复制到产品工作区。Node v24.24.0。

```sh
H9_SNAPSHOT=/isolated/exact-sources node --test test-bridge-status.mjs
node --test SNAPSHOT/f50aacf25121cc007ac95fa923b6a50aa2444809/p1/web/tests/local-receipt.test.mjs
node SNAPSHOT/b1e2d2cfe5b984df38d294d0e3c779424d4695a6/docs/quality/ui-f0-presentation-20261229/check.mjs
```

不产生生产 IPC/API/队列、授权、数据或确认，不调整旧 R3 含义；未真实运行 Vue/WebView2、Windows、Android、端间或 T08。实际 H9 native receiver 另候选，必须独立获得原事实/本机事务和精确回执验证再接 UI。未修改 main，不触发 CI、发布或日用。
