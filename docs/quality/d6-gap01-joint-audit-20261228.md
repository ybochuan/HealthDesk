# GAP-07 IPC 静态覆盖与 GAP-01/D6 联合门禁复核（2026-12-28）

## 边界和结论

- 只读基准 main `60c81e0c5292b1539a0c7206244ca6dab2437584`，树 `373c50f644a6d4eea107ea0f5d87e95a6b74e2d9`。
- GAP-01 批 2 候选 `8afb0d2a25700b7dac6ddf48527dc4a49c42c4e9`；D6 冻结候选 `4f93ae7571f1ae2f76b684a51c7b81011d5f9366`。均以 main 为祖先，变更路径唯一重合为 PROGRESS.md，尚未进行联合编译或合并。
- 本次仅增加审查证据，不修改业务、D6、workflow、签名、日用版本或主线，不触发 CI。静态覆盖不等于安全授权或 Windows 运行通过。

## GAP-07 静态清点

[236 条完整清册（CSV）](ipc-command-inventory-20261228.csv)：每行含命令、注册入口、编译条件、定义路径和行号、显式 token 参数、WebviewWindow 参数、前端引用位置、静态门控匹配状态。行号仅适用于上述 main。

|项|实查|
|---|---:|
|前端源码扫描（Vue/TS/JS，精确 blob）|198 文件|
|注册 IPC / 唯一命令名 / 找到定义|236 / 236 / 236|
|无条件注册 / cfg 编译注册|172 / 64|
|64 项注册/定义或 enclosing include cfg 匹配|64/64|
|存在显式 token 参数（语法统计，非授权证明）|191|
|可定位前端字面量 / 直接 invoke / 间接|225 / 217 / 8|
|未定位生产前端字面量|11|
|未识别的直接字面 invoke|0|

六个 updater 同名定义分属候选实现与默认 stub，互斥 cfg。private/safety/b2 include 的 cfg 一并核查；间接调用八项 edit_member、change_member_state、save_lifestyle、device_candidate_enabled、ingest_history、ingest_receipts、settings_ocr_status、settings_ocr_test，动态站点还需运行时核对。未见字面量不等于不可访问。

11 个未定位生产前端字面量分为：private15_test_{barrier,status,advance,hook}（4，测试钩子）、arm_alerts（保留注册，需核对旧流程与测试依赖）、p4_weather_service_{prepare,start,cancel}（3，服务准备/关闭围栏）、p4_weather_legacy_{prepare,confirm,cancel}（3，旧迁移受控路径）；不建议直接删除。核查后逐个登记保留理由与实际拒绝结果。

45 个无显式 token 参数并非 45 个漏洞：包含公开医学参考、window 主壳、锁屏/登录/注销、能力探针、更新授权流程和测试钩子，ingest_package_preview 使用请求头 token。Tauri main-chrome.json 的 main 窗口范围及无直接 updater 插件权限不能代替 Rust IPC 授权。任何状态检查均需真正运行验证。下一阶段按实际业务契约核查锁定、过期/错成员、撤权、非主窗口、缺能力与默认包不存在，且使用合成输入。默认编译 64 项不存在与候选包运行态拒绝分别记录，不以其中一种替另一种。

## D6 与 GAP-01 分离验证

|路线|静态核对|仍需实际证据|
|---|---|---|
|D6|独立 app-updater feature、dev.healthdesk.updatercandidate、--locked、候选 staging、不改默认封包；保持固定构建/签名/下载身份|Windows Release、真实签名测试包、隔离来宾升级及回滚|
|GAP-01 批2|独立 release-verify job 与目标目录、--release --locked --no-default-features、精确 release EXE 路径及 OCR 校验、隔离冒烟及64项围栏|Windows CI 的实际链接、制品摘要、隔离启动；优先补 cargo compiler-artifact profile/features 证据，不能只据路径名推断|
|合并|两条路径仅 PROGRESS.md 重叠|完成各自门禁后再对齐台账、独立集成回归；不自动合并|

D6 静态测试 `node --test p1/d6-updater-preflight.test.cjs p1/package-updater-candidate.test.cjs p1/check-ocr-release.test.cjs`：22/22（之前一次缺失两个夹具文件引发 ENOENT，不计通过；补齐精确文件后重新运行）。在 Linux 云端只运行 Node 测试，未执行 Windows PowerShell、Rust 链接或封包。

## 今晚优先预检（按顺序，不抢占 Android 原生任务）

1. Windows 自然在线并经用户准备好；核验独立 clean worktree、精确 D6 SHA、构建和缓存空间至少 20GiB；保留旧失败证据。禁止写入日用根与真实资料。
2. D6 候选锁文件 SHA256 必须为 `3572c90532f9b8ad23625f1f82f515c027ffc44447e47958af15a4c3dbb3f4d5`，不可只检查 staging 前后不变。既有 `Clear-D6OrtOverrides`、`Assert-D6OrtCache` 辅助需要按 D6 说明先执行和核对；封包入口并不自动执行它们。不满足即暂停构建。
3. 确认完整 Web 与 Rust/PowerShell 工具链、固定 MSVC/WebView 媒介、Tauri bundler 2.12.0、OCR/DirectML 真实 DLL 与签名，由候选专用目标根生成 0.1.2/0.1.3 测试包；实际 SHA256、长度≤512MiB、签名、同源更新路径及完整日志归档。
4. 来宾真实 TLS 临时信任仅用户在场明确同意后配置和清除，禁止宿主信任改动。验证新版本、拒绝错误签名/错误身份、断点和回滚；旧 guest/helper 摘要不一致证据仍保留；无真实升级记录不计通过。
5. GAP-01 独立默认 Release 链接和隔离冒烟另排时段，CI 只在批准的合并/里程碑安排。默认 Release 不使用 D6 候选、Debug EXE 或共享输出根。

## CI 拆分后续

本批只分出 Release 门禁，不进一步扩大 workflow。先取得真实时间与缓存命中率；下一批在不改变测试语义的情况下拆 Web/契约/浏览器、Rust 默认、候选矩阵、Release 门禁。固定 lockfile、工具链、target/feature/profile 缓存键；各 job 独立隔离根、对象与证据，避免交叉复用候选制品；之后比较端到端和总 runner 时长以及失败发现时点，全部必需门禁成功才视为主线通过。此为方案，不宣称性能提升。
