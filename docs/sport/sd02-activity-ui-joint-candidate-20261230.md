# SD02 普通运动界面联合候选
2026-12-30 · 仅普通运动显示和民用时间编辑修正

独立基线 main `82bbc8e7229e8d1dbb9c54568364e2d34082f494`，不修改 main。输入两个已经独立验证的候选：
- `4b33c5f628c59242d75e2948d07ee18408858632`：重复墙钟显式偏移、保留未改变的历史时间、详情显示 UTC 偏移。
- `7c9a682f1beb63cb14f230e2508da46867768768`：运动步数标题与统计口径、空值和零值区分。
两个候选的公共设计审查基线 c50af865，随后审查分支 a037b50。根确认本次26个输入路径在该审查基线与 main 完全相同（两条新增路径在两树均不存在），故将两组变更精确组合到 main 拷贝为独立候选，避免继承无关 T04 测试代码。两组8个变更路径不重叠，采用精确 Git blob，不修改任何实现代码或测试断言。未触及 A2、FIT 接线、业务存储、同步、真实健康记录、权限或日用版。

## 实际联合回归

独立 Dot 云临时合成目录，从冻结 Git blob 导出，逐项 Git SHA 核对26/26。Node v24.24.0，在 p1/web 运行：

```sh
node --test tests/activity-time.test.mjs tests/activity-overview.test.mjs tests/activity.test.mjs tests/sleep.test.mjs
node --test tests/activity-time.test.mjs tests/activity-overview.test.mjs tests/activity.test.mjs tests/sleep.test.mjs tests/tcx.test.mjs
```

首次联合 18/18 退出 0；补入旧 TCX 两个源码/测试文件后联合 27/27 退出 0，失败0、跳过0，包括时间6、概览8（含1项静态模板与双语契约）、活动3、睡眠1、TCX9。不是相加各原候选计数；这是对组合后的实际本地文件一次真实执行。未安装 Vue/Vite/@vue/compiler-sfc，故 SFC 编译、全量 npm、真实 Windows WebView2 操作以及其它原生运行均未验证。

## 晚间最小 UI 补验（不占 M8 的优先资源）

在有固定依赖的 Windows 正常开发隔离环境，先运行仓库原前端测试和 Vite 构建，再确认运动新增/编辑的时间选择、历史未改变时间不重算、唯一偏移不显示无关选择、重复民用时间需要明确选偏移、非法时间不能保存；详情正确呈现已存偏移。验证概览中英文、深浅主题、小窗口，未记录 —、0 步/0 km、运动步数标题与统计说明、历史手动和 TCX 原有统计。无证据不宣称 UI 实机通过。

## 精确变更文件
- `docs/sport/sd02-activity-wall-time-candidate-20261230.md`: `b35f7932a2dcfe9acbe5c8ea19c8158775a00404`
- `p1/web/src/ActivityPage.vue`: `b2aa7281529ca387fe6ac96b3d2fb3d08bde3905`
- `p1/web/src/activity-time.ts`: `5759a9015fc0e41a83ebadefb7f3ef41e5b5d615`
- `p1/web/tests/activity-time.test.mjs`: `8117417760f65e27c5643246cba567afff571329`
- `p1/web/src/ActivityOverview.vue`: `888c3f7615294c5db2c34a2581360d12d61a577d`
- `p1/web/src/activity-overview.ts`: `f255a4ddf8b94401fbab982b80e842345611a096`
- `p1/web/src/messages.ts`: `4fab2655ca32d1f04214ddd7c5576d95548d0b23`
- `p1/web/tests/activity-overview.test.mjs`: `ce82ade30497a04e2805b9232584f4ae416742b0`
本证据文档为第9路径。未执行远端 CI、不合并主线。


## 2026-12-30 20:36 CST 本机前端实测

在 Windows 独立 LF worktree 固定产品候选 fd02cbd，Node v24.22.3，与本机已有依赖的 package.json blob bae92d7d6d76e29a4b2b689db1978eafcd794b2a 和 package-lock blob 9393660584973e6fc946861f0bca15511184ee0d 完全一致；复制本机已有 node_modules 到独立工作区（原依赖不修改，无 reparse points，offline 禁下载）。单项 27/27 exit0，全量 node --experimental-strip-types --test tests/*.test.mjs **428/428**、0失败0跳过，真实 vue-tsc --noEmit exit0、Vite build exit0（15.12s），既有大 chunk 警告保留。对应实际日志 SHA256：sd02-local-full-test.log 583295396C772893545827020365082888E8E6ADAED47489C3F9C4DA785CACB7；sd02-local-vite.log 83EB8A4A942F3A9481EEFDCCD1A7CA5EE796322938EEAD7FCEB83C60F4E1B8D1；dist/index.html 169112D4B1C174A23319EE3499FF5B8B04F841C1CCC78443720D18D1582E45B2。原日志保存在独立工作区 p1/web，产物未安装/发布。源码无 tracked 变更；本机日用 main f0fdf66 不动。此结果完成 Windows 前端全量回归及编译，尚未真实 Tauri/WebView2 操作、Rust 后端、时区切换真实 UI 或运动供应商接入验证。不是 T04/A2 的受阻任务、未修改同步/持久层、未调用 Codex、未运行远端 CI。
