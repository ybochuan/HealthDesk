# W-S1 · 天气设置中心迁移面板（独立合成候选）

日期：2026-12-26。起点 W-S0-C `47bee0a853de40c659a4610ed33b38bf1cd63d91`，基于 [统一应用级服务方案](../28-E2天气应用级服务账户与气象代理改造方案.md) 和 [10分标准复审](design-review-v1.md)。当前只完成可运行的**合成设置面板**及其模型/浏览器验证；未接生产 SettingsCenter 入口、Desk.vue、App.vue、现行 IPC、原生权限、网络、系统凭据或健康资料，未调整真实供应商许可、额度、引用数据及 AI。首次云端运行完成后执行器中断，未提交的原工作树和原日志/截图暂存丢失；已从保存的六个源/测试文件及修正记录重建到相同基线，重新进行全量/构建/真实浏览器测试。以下区分首次观察和恢复复验，实际截图为恢复后重新生成。现有逐用户天气 Host/Key 生产候选入口尚未迁移，不能用本页截图声称已经下线；正式整合须同一最小提交替换旧入口及完成真实原生门槛。

## 本轮实际实现

- `p1/web/src/P4WeatherServiceSettings.vue`：沿用现有设置中心表面、色彩变量、`sc-action` 和真实 Vue 结构；本地源/城市、收藏、开启、刷新、定位及预警只是偏好，不自动连接、定位、刷新、发送预警或切源。状态明确区分全局暂停、关闭、无城市、未保存、待许可、离线、全应用额度用尽、限频、熔断、来源错误、撤权和**合成可用**。只有公共城市和天气产品的用途说明，不展示/输入个人 Host/Key，不显示虚假个人剩余额度。
- `weather-service-settings.ts`：唯一允许 `synthetic-preview` 的严格小型 DTO，固定源/城市/刷新枚举、UTC时效、样例来源/许可修订；多字段注入或错误类型/旧选择事实 fail-closed。换源/城市后状态重置成未接通，不沿用旧来源，不生成授权；旧运行缓存仅作称为“样例，非实时”的事实，过期标未知，撤权/待许可时不展出旧运行缓存。合成检查只读相同状态，既不改 checkedAt 又不建立许可。不存在真实网络调用、应用费用、真实Key或健康身份路径。
- `weather-service-settings-copy.ts`：独立中英文文案，兼容主题、窗口缩放、键盘及强制颜色；不改共享消息表或错误码。检查反馈位于操作按钮附近，明确原因和不联网。
- 公共清理操作、已识别旧天气配置清理：单独的合成确认，取消优先聚焦，Esc 取消恢复操作者焦点，模型/会话代次变化立即使旧确认无效；未知旧配置无清理入口。不接 WinCred、不迁移用户私钥、不删除成员环境历史/健康档案/家庭备份/医学参考/AI配置。真实授权仍需 native 独立证据和迁移事务，不将 synthetic reducer 作为安全控制。

## 验证凭证（云端、合成数据）

| 项 | 实际结果 |
| --- | --- |
| 原候选前端基线 | npm test 376/376 |
| 模型 TDD | RED 0/6（明确尚未实现），GREEN 6/6；额外发现无权来源运行缓存显示负例，RED 6/7，修后 7/7 |
| 实际浏览器 | 首轮复现取消确认焦点未到位；第二轮复现模拟检查提示在长页底部；修复后与恢复复验的真实 Chromium 143.0.7499.0 均5/5，每组均覆盖源切换、隔离状态、回退、无权缓存、确认/焦点、状态检查、零IPC及零出站网络。 |
| 前端全量 | 首次新增合成状态 `revoked` 命中既有错误码比较门禁（首次实际观察；云重启后原日志已不可再读，见证据中的历史说明），只将独立UI状态改为 `permission-revoked`；**首次最终及恢复复验均 383/383**，既有门禁/错误码注册/wire 未改。 |
| Vue/Vite +错误码 | `npm run build` exit 0，6119 modules transformed，首次21.17s、恢复复验19.37s；现有大 chunk 警告仍在，普通构建不引用新组件（执行 TS 类型检查）；专属真实浏览器虚拟入口实际编译新 Vue 组件。错误码检查 104码/26域/65旧字面量全部迁移，exit 0。 |
| 网络/真实平台 | 测试路由拦截合成 HTML/CSS/JS，断言外部URL和IPC调用均为空；没有原生权限或实际供应商/物理Windows验收。 |
| 来源与权限 | 无真实 Host/Key、数据、购买、部署、商业许可判断；不会向运营预算消费。仅 W-S1 独立合成组件可用，所有实际 WA仍按C账本下一阶段验收。 |

首次错误的历史观察说明及恢复后实际复验日志/源与截图摘要见 [测试摘要](evidence/settings-s1-check-20261226.txt)。可复跑：

```sh
cd p1/web
npm ci
npm test
npm run build
node scripts/error-codes.mjs --check
HEALTHDESK_PLAYWRIGHT=<playwright-install> HEALTHDESK_CHROMIUM_PATH=<chromium-executable> \
  HEALTHDESK_WEATHER_SETTINGS_SCREENSHOTS=<optional-dir> node tests/weather-service-settings.browser.mjs
```

浏览器入口 `tests/fixtures/weather-service-settings-preview.ts`，使用**真实 SettingsCenter 的测试-only slot**，现有生产 setting registry 不改。复验 viewport 1280×820 zh-light、960×680 en-dark、360×640 en-light、390×740 zh-dark、800×640 en-dark forced-colors；无横向溢出并且存在键盘焦点。下图是 SettingsCenter 容器的实际截屏（不含编排夹具顶部控制带），不是设计稿生成图，也不代表物理Windows或日用版。

## 合成截图

| 场景 | 截屏 |
| --- | --- |
| 中文浅色总览 | [1280×770](evidence/settings-s1/weather-settings-zh-light-1280.png) |
| 中文额度用尽（示例时间，非真实配额） | [1280×770](evidence/settings-s1/weather-settings-zh-quota-1280.png) |
| 中文运行缓存与旧配置清理区域 | [1280×770](evidence/settings-s1/weather-settings-zh-migration-1280.png) |
| 英文深色 | [960×630](evidence/settings-s1/weather-settings-en-dark-960.png) |
| 英文窄窗浅色 | [360×546](evidence/settings-s1/weather-settings-en-light-360.png) |
| 中文窄窗深色 | [390×690](evidence/settings-s1/weather-settings-zh-dark-390.png) |
| 英文强制颜色（模拟高对比） | [800×590](evidence/settings-s1/weather-settings-en-dark-800-hc.png) |

## 下一整合门槛

1. 等待 W-S0 服务端与原生契约精确整合树，提供真实原生只读 capability/错误映射、目的授权/撤权/真实 source/time 信息；不要将本候选 `synthetic-preview` 模式偷改成实际可用。授权、旧配置精确 WinCred 清理及失效回执等交由原生 owner。
2. 独立总整合者在一次可检验提交里将已存在 SettingsCenter 天气 slot 替换为生产 adapter，清理旧 Host/Key 与直接调用 production 路径（不改变 E3 AI）、使用原生 CAS 保存偏好/真实目的许可、独立检查/写操作/系统锁相关测试，不能存在两条生产路径。
3. W12历史范围、许可/执行计划、全应用硬停付、实际系统定位、Windows权限/边界、无真实健康身份外送、实际部署须分别验收。正式供应商许可和新功能用户启用另行核实；本轮全部是合成预览。
