# Q4/Q6/Q7/Q8 第二批专项修补与本机复验

2026-12-26 · 候选分支 feat/qb-desktop-quality-20261226，源代码 171b32d（tree b2bc53e）；不合并 main，不覆盖日用版。仅合成档案和隔离测试根。与首批修补及 48 条高层验收区别记录。

| 领域 | 已落实 | 定向证据 |
|---|---|---|
| Q4 | 就诊明文导出确认复用可访问 P2Dialog，初始取消、键盘捕获、忙态及回焦；睡眠/活动作废按钮消失时回到新增；今日待办动态移除仅在原有焦点丢失时回焦 | q4-interaction Chromium 中英两组退出 0；旧 modal-keyboard 12 组；原生 sleep/activity 8 布局和作废恢复通过。其他相似表单尚不宣称实际覆盖。 |
| Q6 | 病程同自然日的回拨时刻按 UTC 排序，稳定 ID 判平，显示 UTC offset | RED/GREEN 定向 9/9、原生 episode（时间线/更正/作废/恢复/8布局/日历/重启）退出 0。 |
| Q7 | Auth 无后续原生尺寸写入时省去重复尾部读取；真实写入仍重读 | 原生读序列 4→3 RED/GREEN，window controller 定向 24/24；真实 150% 客户区 890×482、外框 1357×736、位置 602,316 恢复，原生阅读 1280×810，最大化还原、双栏独立滚动和键盘返回通过。 |
| Q8 | 默认与组合 debug 原生构建后校验实际 EXE 内嵌 4 个固定 OCR 文件及 DirectML；离线打包前验，隔离更新候选签名/打包前验；新增 Q4 浏览器常设路径 | 实际 Windows EXE 校验成功，SHA256 560394d49ce89dca7f75c3807231bf492b3f4f8f80e952a988f15e4b28b664d8。Windows CRLF checkout 下发现测试正则误判（原测试只认 LF），仅在测试读取时规范化换行，未更改校验逻辑；复验 7/7 及全部工程合同 27/27。候选来源产物目录隔离扩大改造另见 q8-package-provenance-plan.md。 |

## 整体证据
- 本机前端 399/399、vue-tsc、Vite、默认 Rust debug build 42.86s；原生 EXE 固定 OCR 字节 4/4，DirectML SHA256 9c9e6d822561c6c41b90e6994b3e8857cf1d66dbfb1e0c4c799c7c89b4e92da1。
- Chromium 完整整合覆盖 12 套：云端有确证退出 0 的 Q1、Q2、Q4、Q5、window-shell、access-lifecycle；本机独立复跑 medical-reference、modal-keyboard（12组）、medical-reference-focus、family-backup（2组）、settings-support（2组）、v2-interaction-polish（2组）共 6/6 退出 0。云端断线的未确认退出没有计为成功，E2 PowerShell 的七条在本机实际补齐，工程契约合计 27/27。未触发新的远端 CI。
- 首批 Q-B 实际补验：十页合成 OCR 90/90 候选，未漏项、错列、来源锚点错误或未标注错配，13 条待核；导入 19.624s，自动复核 4.206s。NSIS 13 个版本判定探针编译运行退出 0，本地独立 Microsoft WebView2 引导程序数字签名验证为 Valid 且 Microsoft 签名方。不是无 WebView2 干净 VM 首装或正式签名升级证明。Q-B 5 个新加入 CI 路径已在本机 Edge 执行退出 0。
- Q7 性能原始 [前后候选两轮](qa-q7-second-batch-perf-20261226.json)。每候选10次全新进程/独立 profile、30次检索与详情，CDP 50ms 轮询、160ms debounce、无 OS 缓存清空；旧/新 CPU 均值 17.48%/18.68%，新轮期间另有 Codex Bridge 会话启动，不能视作严格同负载。返回焦点 P50/P95 117.63/127.07 → 116.13/127.79ms，不构成明显改善；启动 1009.43/1068.96 → 606.08/1067.07ms，同样不宣称稳定改善；检索尾部 562.45 → 651.11ms，详情 59.20 → 73.88ms，需继续如实保留。无清理失败。接口少一次读取有确定性测试证据，真实性能门槛尚未证明。
- 追加本机 d5-week 实际 WebView2/native IPC 退出0：七天业务 C1-C4、撤销、零值/缺测、跨午夜饮食、家庭成员隔离恢复；不是168小时真实运行。
- 保留 48 高层用例未整体闭环，Q7 其他优化先测量再改造，禁止按样本片面评分。实际物理 Win+L、休眠/唤醒、真实 Shell 点击、不同显示器/其他 DPI、无 WebView2 独立 VM、正式签名与供应商授权都单列，不代以合成回归。
