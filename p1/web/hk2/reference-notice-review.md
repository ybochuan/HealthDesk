# HK6 Windows · 参考声明与来源备注（候选独立 Reader）
2026-12-30；精确父 7b156cc3adc5be3d4a3c549b28c0f87396d929ee；统一设计 5e9b370231dc7e0d27b024894f39fab852fd871b，文档 blob b6d9c3594110f394354a5ddc1fc461ee0ee9a9c9。

仅现有 HK2 独立 Reader、A2合成入口和相关文本/测试/样式。沿用 zh/en 语言、深浅色及大小字；常驻简短入口提示（A2既有双语入口）、正文末尾/来源面板全文，均非弹窗。源卡片收起也可见原始日期待核实及核查日期待核实；没有证据说原页未标日期。机构、题名、原URL、locator 与原 version 不变，version 单独标资料版本，绝不转成日期。现行 stage=initial/title-only 保留初核/仅核题名，unknown/未给/未知才显示来源待核实；无关联源亦显示明确备注。保留原始分发禁止、正文待权利核及工程预览提示；原始 source stage、包数据、发布门槛、A2默认OFF、生产路由等未修改。未引入任何 HK4 草稿、日期、正文、诊断或外部连接。

实际执行：指定Dot云 Node24.24.0，/tmp 和工作区只读；未写本地磁盘。以 Node -e + module.registerHooks 虚拟文件模块，stripTypeScriptTypes 处理冻结及候选 TS；原 V1 catalog.json blob f83bbc197c23899e39a7b74947315265439273b7，仅将其完整34条 source 对象原样投影入内存测试，不加载指标正文。冻结旧 copy.ts 3829688c9ccc61e5bfb72dfe33e0f5abb2fe327c；Reader.vue b43797f96e2f3adbb8823105f9d4a63327786de4；A2Preview.vue bcd45333ee2cad2e387c6e12a01b6b280cd4ac61；reader.css 7dff6523e1d337f6f1cd8de4bbe2a869e1ad9f1a。新增 text tests RED4/4断言失败 exit1；GREEN4/4 exit0。A2原冻结 a2-entry.mjs facf383a7d2b592e2ce6b0eb42ebf1db5ffad2bb、a2-entry.test.mjs 53eb5ca0feaad3ec2026901f7264c288d2919506、catalog.ts 7be79018cbfb6e5874a068ec61fb24c0c80f014b 原样内存执行10/10 exit0；A1冻结 test blob98f9f545da36e4d358bf7768156607b75e38f3d7 Node -e 14/14 exit0。有 Node stripTypeScriptTypes 实验特性警告。静态复核入口/全文/收起即见来源状态+日期/无来源提示/旧门禁存在，不等于DOM运行。

Vue/Vite/compiler-sfc缺失，完整 SFC/Vite/真实浏览器/Windows WebView2/主题及字号布局实测0；未跑全量前端/原生测试或网络观测，没有触发远端CI及日用版。此为独立候选，未获发布批准，不能升级HK4审核状态或正式上线。未来结构化真实日期/来源核查日必须有证据并单独保存后才能替换当前未知提示。

在有正常前端依赖的检出环境，从 p1/web/hk2 可使用 `node --test reference-notice.test.mjs a2-entry.test.mjs` 检查文本/合同；SFC与实机验收另行执行。


## 2026-12-30 20:48 CST · Windows 独立候选实际构建

本机独立 LF worktree 固定父9b85bb6，Node24.22.3、Python3.14.11/SQLite3.50.4、同锁 package.json/package-lock blob bae92d7/9393660，复制已安装依赖（无联网下载）；执行 `node --test hk2/reference-notice.test.mjs hk2/a2-entry.test.mjs ../../docs/health-knowledge/hk6-a1-anonymous-contract.test.cjs hk2/catalog.test.mjs tests/medical-reference-view.test.mjs` **36/36**, failure0/skip0，真实 Vite A2 build（1.75s，1568 modules）和独立 HK2 工程阅读器 build（1.58s，1564 modules）均 exit0。工程读取原冻结 HK1 SHA256 ae60a7555d7d57d6356e34487d8c289d655f9021dd839369e72c9bff9b25711a；未加载 HK4 237 篇草稿、未变更冻结包、门禁/发布状态不改。日志哈希 SHA256 host 9AB494190B0DFA0D1E2F594EBFE066658E03DEA2898DDE9ADD511426F5D2BC21；A2 Vite 0D98011C1888E745121BEB972F4A0F6E0645BC5A33CC2F9188D84795CC7EE604；HK2 build 30DE1EAFF00ED7D6C3AA871B0486E7D0916EEE1EFB89B1A3D716B1E11EE20B8E；HK2 index.html AAE9CE8C85CECBA6BE9962156B83486D6F36C58C4B2AC25F43D47A8036B24C75。浏览器本地文件打开未获允许，停止该动作，不以其他方式绕过。真实 Windows WebView2/交互/布局尚无新实测；用户可自愿在合适的隔离本地环境点验，不以构建代替。无 main/日用/CI/Codex 操作。
