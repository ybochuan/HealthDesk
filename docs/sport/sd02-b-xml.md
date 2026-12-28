# SD02-B · XML 提交、退出恢复和旧库对照

沿 [多来源合成验证](sd02-b.md) 的 82e9cee0980147cfee5f9e572e5a57d0c66b534d 开发。main 回读仍为 f50aacf25121cc007ac95fa923b6a50aa2444809。仅修改隔离测试与复验工具，未改 Cargo、DDL、原生活动写入器、旧 TCX、前端、设备或 IPC。所有成员和输入均为合成。正式版本号仍未分配，测试库沿用哨兵 0x53443241。

## 能力和限制

- Desk::preview 先验证会话及配额，再根据原始 bytes 选择受限解码器。XML 沿用上批固定 ASCII 子集，要求人工确认的固定偏移与时间戳一致。步行只接受合成的零坐标占位，不保存坐标。未新增真实文件选择入口。
- 新 session.rs 把规范事实中的起止时间、运动类型、原类型、可缺计时与距离映射到旧活动分钟投影。TCX 以整数厘米累计，GPX 的缺测计时和距离均保留为空。所有轨迹点计入配额，缺少海拔的点不补零。XML 只接受 1970 年及以后、可按原活动规则表示的日期。仅支持单场。旧手录和旧 TCX 支持范围不变。
- 原生提交重新计算文件 SHA、重新解析并校验观测数量与事实摘要。FIT、TCX、GPX 的记录分别定位到 session/0、activity/0、track/0，回执、请求摘要和来源表一致。旧 FIT 回执省略默认格式字段。跨格式附加要求同种运动且旧活动投影重叠，仍由原生检查修订及冲突。验证 FIT 与 Biking TCX 切换、撤销后只计一次。未开放任意旧活动附加。
- 来源读取分别验证圈和分段的顺序、间隙及边界，重建分块事实后核对摘要。run.tcx 的两个圈、三个分段、52 秒计时和 150.15 米距离，以及 walk.gpx 的两段、缺测和海拔，均在隔离加密重建和只读重开后逐字对照原黄金事实。九个独立的 SQL 改动覆盖计时、原运动、偏移、定位、格式、缺段、起点、区间类型及指标，均拒绝读取。
- 子进程在第一条 TCX 写入事务提交前或提交后立即退出，不执行 Rust 析构。父进程重开 SQLCipher，验证提交前没有活动、候选表和回执，提交后仅一个活动并能恢复回执与完整事实。这是持久性测试，未恢复旧授权，也未测试用户重新登录、系统断电或整个家庭恢复过程。

## 本轮复验

Linux 临时清单沿用上批方法，不加载 Tauri，OCR 切换动态加载。用同一 CARGO_TARGET_DIR 缓存，独立契约可使用单独缓存。

```bash
python3 docs/sport/inventory.py
python3 -B docs/sport/marker_test.py
python3 docs/sport/schema_test.py
python3 docs/sport/check_native.py
python3 docs/sport/check_native.py --library
python3 docs/sport/check_native.py --slice
python3 -B docs/sport/check_native.py --legacy
node p1/web/scripts/error-codes.mjs --check
(cd p1/web && node --test tests/{activity,activity-overview,tcx,calendar}.test.mjs && npm test)
```

先加 XML 提交、失败回滚及跨格式附加三项，原实现 20 通过、3 失败。实现后 23/23。再加 SQL 改动与进程退出两项，候选 25/25，加旧 Activity/TCX 3/3、旧格式 2/2，合计 30/30。独立契约 3/3，6404 个 marker 输入、4 组 DDL、源清单及错误码检查通过。前端全套 420/420 含专项 25/25。

默认库 3+2 通过。用同一默认测试二进制重跑[上一批的 28 项过滤器](sd02-b.md)，家庭、普通导出与恢复回归 28/28。错口令负控预期出现 SQLCipher HMAC 日志。

### 旧版 Linux 核心对照

--legacy 从 Git 固定提取 60c81e0c5292b1539a0c7206244ca6dab2437584 的 src、medical-reference、Cargo 清单和锁文件，在独立临时目录使用同一隔离构建方法与现有本地模型文件，另编译 legacy_probe.rs。驱动通过公开 Vault::unlock 走旧读写入口。候选写进程每次在独立临时目录新建合成成员，只通过进程管道交接随机合成标识、口令和操作号，无真实授权。

两个对照均通过。提交前退出的库在旧版成功解锁，活动为空。提交后退出的库返回 restore.schemaUnsupported，主库字节逐一比较无变化。此证据只覆盖原基线核心对隔离哨兵的处理，不能证明正式 marker 可用或真实 Windows 二进制行为。

## 仍需验证

正式 profile 版本与组合域、实际 Windows 旧发行版拒写、真实 Tauri 和 WebView 路径、成员授权生命周期、正式 .hdfamily 和共享药柜、普通导出版本绑定仍待验证。当前仅验证合成候选，不开日用业务入口，不推进 SD03 和 SD04 的生产接线。
