# 2026-12-26 · Q-D 默认桌面原生权限/恢复与冲突补验（仅测试）

产品源码仍为候选 `76e60071b0e09e3821b847f82ad36aafb61d9826` / tree `66a007f463d0b3252d24136fc062fa301f554ba2`；补验从 clean `76f0c8da008e44435c61e74f6cbe913f480e4c6d` 单独 Windows worktree 开始，文档快进，未改 main 或任何产品 Rust/Vue。之前实际 Windows debug EXE SHA256 `963cbc6bc2d8b89ce6f8975d176357fb2b4e07a2ab95a3efdbbf3abaa91d54ce`，DirectML `9c9e6d822561c6c41b90e6994b3e8857cf1d66dbfb1e0c4c799c7c89b4e92da1`；两者复制至独立工作树临时输出子目录并逐个校验，不重编译或覆盖共享target。所有进程为随机 `HEALTHDESK_TEST_ID` 的合成测试根/独立WebView2，未打开真实健康档案或候选线上服务。本文不修改原 [48/144/33台账](q1-q8-evidence-map.json) 或最终评分。

## 1. 首次发现：旧默认验收脚本与现行 RootLease 合同冲突

既有 [p1/smoke.cjs](../../p1/smoke.cjs) default 首次实际运行 exit1，在16登录与注册、日常4版本、报告作废恢复、A→B空→A、备份/应用锁/重启、第三成员恢复、16总览与8恢复报告布局均实际完成后，停止于旧 `secondInstance()` 调用（原76f0c8d烟测377–407、410–465）：同一随机合成根启动第二桌面，CDP报 `Missing second desktop page []`。此轮不是default整体通过。

现行主程序 [main.rs](../../p1/core/src/main.rs):1869–1889 在账户/UI之前获取根独占 [RootLease](../../p1/core/src/session_runtime.rs):54–64。同根第二实例本就必须拒绝；旧脚本将其误认为应当可并发，属于退役测试假设，不能为了测试撤销根独占，也不能跳过真实记录竞写验证。

新增 [p1/qa-native-scope-recovery.cjs](../../p1/qa-native-scope-recovery.cjs) 实际用相同合成根第二进程测试：**进程退出101，stderr准确命中 `HealthDesk cannot open this data root exclusively`**，主合法进程随后正常执行全部成员测试。没有对真实根或其他进程发命令。

## 2. 独立原生 A/B/A、旧授权和备份错误/正确恢复（实际通过）

同一合成默认EXE，实际 WebView2/native IPC，命令及结果：

```powershell
$env:HD_PLAYWRIGHT = '<已有的本地 Playwright 模块目录>'
$env:HD_QA_EXE_SHA256 = '963CBC6BC2D8B89CE6F8975D176357FB2B4E07A2AB95A3EFDBBF3ABAA91D54CE'
node p1/qa-native-scope-recovery.cjs <本轮独立目录中复制并验哈希的调试 healthdesk.exe>
```

正式复验 exit0，`HD_SCOPE_RECOVERY_PASS`：
- 上述真第二进程拒绝；普通 A/B/A 两成员各一合成记录，B初始空。旧A、旧B token 的 refresh_session/add/commit_export 共9次原生 `session.locked`，旧A/B导出 permit 在新A会话以及新恢复成员共3次 `export.confirmationExpired`；合法B导出一次正控，仅含B原文，不含A。旧A操作不得消费当前B合法许可，原有B导出字节不变，旧grant不能在A发布文件；每次实际读回A或B确切原值，不只测UI。
- 由合法A生成真实加密成员备份。以随机合法ID分别尝试缺件（`storage.failed`）、仅测试根内新复制的坏备份（改一个加密文件头字节，`input.invalid`）、原包但正确格式的错口令（`input.invalid`）；三次明确拒绝、均无成员新增、源A/B档案及原包/坏副本SHA256四项逐次相等。随后正确口令恢复新成员，发布时四项原始SHA仍相等；恢复记录确切等于原A，旧导出许可无效，原B仍只有自己的记录。
- 原测试首轮整体退出0，但错口令试验所用名字过长先返回 `member.nameInvalid`，不能据此判定密码路径；正式复验缩短合法名字并逐项断言上面精确错误码后才计入。首轮失败前置条件和正式结果分别记录，未降低任何原生拒绝条件。
- 未实施耐久在途原子撤权调度注入、三处崩溃、盘满、完整特殊/私密/环境数据恢复矩阵或干净VM便携恢复；当前原生 Rust test 二进制目录未保留（共享缓存 `debug/deps` 不存在），未碰共享target，不冒称该源码Rust故障测试已在当前二进制重跑。

## 3. 修补测试而非产品：实际 stale revision 竞争

修正旧默认烟测：不再尝试绕开根独占开第二真实客户端。通过实际 UI 合法登录并进入合成成员时，仅在该随机测试页监听真实 Tauri `ipc.localhost/enter` 的 POST 响应获取当前合成session token；**不打印、不写文件、不拦改 native IPC、不依赖生产 Vue 内部结构**。保持原 v4 UI 草稿，独立真实 native `edit_daily` / `revise` 先提交合法 v5 竞胜记录；旧表单通过原产品保存按钮再次提交，必须由真正 IPC 返回 `record.revisionConflict`、显示当前双语错误目录文案、刷新成 v5/118·76 和 5.15，原生持久历史精确等于竞胜版本（无旧稿额外版本）。原应用刷新路径与取消按钮保持；实际复查继续修订v5表单：打开，读取原始118/76或5.15，取消，不新增版本。新测试选择 `conflict-native`。

```powershell
$env:HEALTHDESK_SMOKE_MODE = 'conflict-native'
node p1/smoke.cjs <同一独立 debug EXE>
node --experimental-strip-types --test p1/web/tests/desktop-smoke-mode.test.mjs
```

独立 `conflict-native` exit0 / HD_SMOKE_PASS（真实日常、报告各一组冲突及刷新，保留两项历史断言）。四条 dispatcher 单测4/4，含已知mode/alias、未知/typo、不启动app及真实进程重复清理。最后新增同步后独立 conflict-native 再次实际退出0：原生 `edit_daily` 返回成功数组及确切 action，等待可见modal退出、事件实际清空后仍严格断言零事件；无新任意 sleep。

保留前面独立调试失败：
1. 测试试图读取生产Vue内部组件树，未取得权威session；改为实际合成登录原生响应。
2. 原保留测量文本确为121.0而非121；改为精确fixture值，不做值归一。
3. 竞胜数据已真实显示118/76，但旧错误文案断言仍查早期「已载入最新版本」，当前为「记录已更新，请重新加载并核对后再试。 / This record has changed. Reload and review before trying again.」。更新为实际错误码+现行双语文案，而非放宽任意错误提示。
4. **P3 可用性待办**：系统已自动刷新至最新v5，当前文案却要求用户重新加载，与实际体验不完全一致；建议回报自动刷新成功才明确提示「已加载最新版本，请核对后重新提交」。本轮只修测试，不动产品文案；刷新失败分支仍须单列。

## 4. 就诊摘要匿名/命名授权与锁定（第二个独立专项）

完整default第二轮真实经过冲突双项、OCR低置信待核、CSV/XLSX八布局、复查/关联后 exit1 于旧 `visitFlow` 的 `h1.includes(owner.trim())` 断言。实际设计 [Visit.vue](../../p1/web/src/Visit.vue) 的 named 初始false、打印纸h1仅显式勾选才展示原成员 `name`；[Desk.vue](../../p1/web/src/Desk.vue) 家庭切换按钮使用展示姓名（可含标签及CSS大小写），不是权威姓名字段。旧测试对比显示按钮与打印正文，不能把不同呈现当产品泄露。

新增 `visit-privacy-native` 独立模式，exit0/HD_SMOKE_PASS：匿名纸面全不含当前合成成员名，勾选后 h1 的 span 精确包含原始姓名；撤选恢复匿名。实际 UI 命名准备确认的 `prepare_export` 请求中每行末尾精确当前合成姓名且原生发出许可；测试 plain 应用锁 event（实际 IPC lock）让纸张与确认弹窗撤下，旧token原生提交拒绝，正确解锁后的新token仍不能用旧permit；切B、回A的匿名默认及清除问题正文逐次断言。没有调用真实系统锁屏、没有实际系统打印机、不模拟成功 native 授权。保留真实按钮、实际IPC与前后 UI；另在全default的匿名CSV/JSON中追加原始姓名不存在断言。独立mode验证包含全套同逻辑 helper，无产品修改。

```powershell
$env:HEALTHDESK_SMOKE_MODE = 'visit-privacy-native'
node p1/smoke.cjs <本轮同一个独立 debug EXE>
```

## 5. 日历图例实际尺寸与可访问性（第三个独立专项）

完整default第四轮在上述摘要匿名/命名权限、打印/单A4、CSV/JSON及十条交换/备注opt-in均通过后，exit1 于旧 `.cal-key i` height<=11 的通用图例断言（calendarFlow）。该断言早于 Q1 视觉分类修补：现行 [HealthCalendar.vue](../../p1/web/src/HealthCalendar.vue) 图例中 reminder 8×8 border-box 旋转45°，投影高度8×sqrt(2)=11.3137。旧测试没有区分布局盒或旋转边界，故不能通过改变产品样式削弱分类。

改为精确的当前图标 CSS 基础几何及投影、14类别和可见名称/装饰图标 aria-hidden、图标与文本不重叠、单个标签无折行/裁切、各项在容器内（数学旋转外伸单列）、日历日期标签包含实际显示分类、图例与日期标记相同形状、三个非色 SVG 独立几何；日视图无月/周图例时不适用这段但检查整体无溢出。外层图例允许按正常窄屏规则换行。若尺寸或遮挡超合同即失败，不使用任意放大的上限。

独立 `calendar-legend-native` 首轮：三种 Lucide SVG 实为18×18而非预估12×12，只有该尺寸检查失败。已核源码 [app.css](../../p1/web/src/app.css):8 的 `.lucide` 全局宽高18 CSS 优先于 `HealthCalendar.vue` 传入12的 SVG width/height 属性。修补测试同时明确断言属性12、Lucide计算尺寸18以及所有无重叠/不裁切条件（不改产品CSS）。正式独立复验 **24组实际 Windows WebView2 视口/双语/主题/月周日场景 exit0 / HD_SMOKE_PASS**，筛选、日历键盘、归属日期、真实native作废应答及列表变化同步，断言通过。本机853×480样本：

```text
meals/oralHealth/lifestyle: computed 18×18 (component attr 12)
reminder: layout 8×8, projected 11.31×11.31
plan/activity: layout 7×7, projected 9.90×9.90
daily/lab/sleep/routine/episode/encounter/medication/reaction: 8×8
```

16组月/周图例无遮挡、越界、标签行内折行；其余8组日视图无图例、页面无溢出。当前数据只验证实际存在日期类别的 label/geometry，无需假称所有14类别同日同时有数据；Q1此前独立合成三类强制颜色视觉证据保持。**P3 可选优化：SVG 12 属性被全局18 CSS覆盖，明确尺寸优先级，不证明这是当前遮挡缺陷**。本轮不改功能样式。

```powershell
$env:HEALTHDESK_SMOKE_MODE = 'calendar-legend-native'
node p1/smoke.cjs <同一独立 debug EXE>
```

## 6. 完整默认烟测复跑

```powershell
$env:HEALTHDESK_SMOKE_MODE = ''
node p1/smoke.cjs <同一独立 debug EXE>
```

真实 Windows 本机五次完整default的记录（同一EXE，分别随机合成根；本轮信息来自实际退出码和日志）：

| 轮次 | 实际退出 | 截止点与处理（保留原失败） |
|---|---|---|
| 1 | 1 | 16登录/总览及8恢复报告后，旧同根第二实例假设 `Missing second desktop page []`。RootLease真实拒绝见独立确证，改 test fixture 而非产品。 |
| 2 | 1 | 两条真竞写、OCR、CSV/XLSX、复查及关联通过；旧摘要按钮姓名显示vs原姓名断言失败，后由独立匿名/命名实际许可测试证实正确范围。 |
| 3 | 1 | 16登录后早期日常旧测试的立即条数 `1 !== 0`，尚未证实具体 native 动作收敛；前轮同段曾通过。原脚本没有等待实际成功IPC及UI稳态，补测试同步与失败栈，确认native成功数组、确切action、可见modal退出、零event实际DOM收敛，不靠重跑或单纯加sleep。补后独立 conflict-native 退出0。 |
| 4 | 1 | 命名授权锁/切人、匿名CSV/JSON、打印回调单A4和十条cap/交换均过；末段旧日历图例≤11断言失败。按§5源CSS及实际24布局复核投影和遮挡，保留旧失败。 |
| 5 | **0** | **HD_SMOKE_PASS {"mode":"default","flow":"run"}**。完整入口最终真实退出0，全部旧功能路径和增强断言执行，无跳过冲突、打印隐私或图例。 |

最后实际完整通过的原生业务：16登录注册布局；日常/报告修订作废恢复、真实四版历史、备份锁定与重启、普通成员A→B空→A、第三成员恢复、16总览及8恢复报告布局；日常/报告两条实际 native stale revision 拒绝、v5刷新并重新打开正确版本后取消；低置信OCR未确认不入趋势；CSV映射/重复/单位/溯源及XLSX日期/公式排除、8导入布局；复查提醒/关联、源回查；就诊摘要8布局、匿名/显式命名选择、真实应用锁及切换后的旧许可拒绝、打印回调和Chromium单页A4、CSV/JSON匿名、10条上限及交换/备注单独授权；日历24布局、图例、键盘、源过滤、原生作废、复查/PDF原报告锚回流及按样本日总览截断。

原始日志留在本机独立候选测试目录 `p1/out/qb-default-isolated-89b2cdb80873439a830c5d9ffa4aa625/`（git忽略，不提交测试输出）：`default-smoke.log`、`default-smoke-after-conflict-repair.log`、`default-smoke-final-rerun.log`、`default-smoke-native-sync.log`、`default-smoke-after-calendar-contract.log`；各独立fixture中失败前置条件/正式复验也各有单独日志。未做物理打印机或系统打印对话框测试，打印为回调和Chromium PDF产物。

最后一次变更后：`node --check` 两个CJS、dispatcher 4/4、原台账48/144/33一致及 `git diff --check` 均过。本机shell未发现 npm launcher，所以未声称 `npm test` 启动成功；核实 package.json 当前 test 命令，直接在 p1/web 运行等价 `node --experimental-strip-types --test tests/*.test.mjs` 实际 399/399、0失败/跳过，exit0。产品构建已由同一精确EXE和前轮证据证明，本轮仅测试脚本/文档改动未重复 build 或共享Rust target写入。

## 7. 对照原证据仍未闭环

- 新证据对应 Q2-04.b/c、Q2-06.b、Q5-01.b、Q5-05.c、Q6-01.a、Q8-04.a/b 的具体普通数据和恢复/旧令牌/旧导出测试，Q8-02.b的真实原生桌面补验，Q3-06.b/Q4-04.c/Q4-06.c 的命名范围、真实撤销和 stale UI错误路径具体增量；旧表的高层聚类与基线分母不晋升，不计算新得分。
- 原生在途原子撤权、操作到期/replay全模态、具体进程崩溃边界、空间不足、safety=true、W12/A21/H41、双向真实手机、全量默认/候选feature及封包来源门禁仍各自独立。真Win+L/休眠/Shell、多DPI、多屏、无WebView2干净VM与签名/真实厂商/发行权均未被本轮批准。保持 main、日用版及真实数据不动。
