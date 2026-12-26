# W-S2 · 应用级天气服务实际入口迁移（闭锁候选）

日期：2026-12-26；前端候选基线 `5db3d8099ab38c18af92b6d8117c7b66d3d7ca88`。适用 [应用级服务账户与气象代理改造方案](../28-E2天气应用级服务账户与气象代理改造方案.md)、[设计复审](design-review-v1.md) 及 [W-S1集成](S1-INTEGRATION-20261226.md)。

## 实际代码

| 位置 | 变更 |
| --- | --- |
| `p1/web/src/Desk.vue` | 只替换两个现有组件 import（同 props、事件、导航、焦点）；真实 SettingsCenter 天气/隐私 slot 和天气工作台改走专用实际入口。 |
| `P4ApplicationWeatherDevicePanel.vue` | 保留本机开启、城市、收藏、刷新、自动定位、预警和全局暂停偏好 CAS；明确只是偏好，不自动执行。实际系统定位、旧直接产品查询和供应商凭据表单不挂载；保留既有 W12 历史入口。 |
| `P4ApplicationWeatherWorkbench.vue` | 历史浏览、收藏编辑/丢弃/保存 CAS、跨设置页面导航/焦点和代次防护保留。分类显示暂停、未开启、未选城市、未接通、窗口不支持或状态未知；不使用原有 live/air/location 探针作为可用证据。已有隔离 forecast-smoke 与 W12 合成保存候选专用夹具不代表生产供应商已开放。 |
| `P4WeatherServiceRoute.vue` | 真实路由只读本机服务能力，五来源选择是本地偏好而非许可，未知共享额度不显示数值、不付费/联机重试/自动换源。公共缓存能力未开放；成员历史保留。旧天气配置仅查看原生元数据及待清理状态，无 Host/Key、OS凭据内容、清理按钮或调用；AI 不改。 |
| `weather-service-route.ts` | 严格解析实际 native closed-only DTO；schema、键、mode、授权标识、数组和每项能力逐一校验。缺失、异常、意外正向/附加字段统一未知；不走旧探针。旧设备 DTO 的 live/air/location 位即使为真也不作为新服务授权。 |

真实本机发现命令为无参数 `p4_weather_service_capabilities`，当前唯一可识别 schemaVersion=1、mode=disabled、授权/运行/各项能力=false、policyRevision=null、三个允许列表为空，reason 仅 not-connected/window-unavailable。未接通不等同某供应商未获授权；供应商来源偏好通过原生 `p4_weather_providers_available`、`p4_weather_providers` CAS 保存，仅是本地配置。新路由不调用 service prepare/start/cancel，也不发真实网络。

旧配置只读命令 `p4_weather_legacy_status({token})` 与原生 W-S2 候选合同一致：schemaVersion=1，cleanupAvailable=false，和风与 WeatherAPI 两条唯一记录，state 为 unavailable/absent/configured/bound-metadata/cleanup-pending/unknown。旧凭据元数据不证明 OS 凭据实物；不显示 Host/Key/账户值。本前端基线未含独立原生 W-S2 候选 `8454bd66e055015d46077fcd7cbb48aa68d4ecc1`，实际 IPC 缺失时诚实显示未知；浏览器 mock 验证冻结 DTO，未验真 OS 凭据。API 接口错误不触发旧流程。任何清理需要后续原生显式二次授权；本候选无写路径，不删除旧配置或历史。

## 验证（真实 Vue 生产路径 + Chromium，全部合成）

- 复用现有 `p4-settings.browser.cjs`、`p4-weather-workbench.browser.cjs` 实际登录→Desk 入口，非脱离生产结构的设计图。另有 5 项 `weather-service-route.test.mjs` RED 缺实现 0/5 → GREEN 5/5，包括旧直连/Key 不挂载、异常能力 DTO、缺失命令、旧凭据注入、旧真值元数据降权。首次实际设置 7/7、全量388/388、构建通过；容器中断后未提交源与原日志/截图暂存丢失，从预先保全的 8 个完整 Git blobs 恢复精确 source-only tree `48483c9b85c134a383c18c108d84a1b622a8477c`。未把丢失截图冒充可交付；设置7组是历史实际观察，并未在恢复容器中重复执行。
- 恢复后全量 `npm test` 388/388、`npm run build` exit0 (20.36s)、错误码检查104码/26域 exit0；Vite现有大 chunk 警告仍在。没有以包体变化声称运行时性能提升。
- 恢复后 Chromium **天气工作台3/3**（标准隐藏、zh1440×900、en853×480）：失败关闭、保存与丢弃、过期 CAS/读取代次、设置返回焦点和零外部请求均通过；旧直连能力探针/产品/凭据路径零调用，发现命令无 token。
- 恢复后 Chromium **W12历史16/16**：1440×900、1280×720、853×480、360×740 × 中文/英文 × 浅/深色；现有历史行、详情与零值/缺值、检索及无结果、异常关闭、反向指引、切换/关闭迟到结果不展示；测试夹具只读，不请求外部网络。
- 首次实际设置7组包含普通构建隐藏、上述多主题/窗口和 AI 原有 Key 流程。合成负例覆盖未知/缺失服务、非法 true cleanup/额外 Key 字段、过期异步元数据、禁止旧路径及零外部请求。其原始日志/截图因容器重启已不在，恢复后的日志摘要见 [证据](evidence/settings-route-s2-check-20261226.txt)。

```sh
cd p1/web
npm ci
npm test
npm run build
node scripts/error-codes.mjs --check
export HEALTHDESK_PLAYWRIGHT=<playwright-install>
export HEALTHDESK_CHROMIUM_PATH=<chromium-executable>
node tests/p4-settings.browser.cjs
node tests/p4-weather-workbench.browser.cjs
node tests/p4-weather-history.browser.mjs
```

## 未开放、不替代原生防线

本提交只变更前端候选的真实挂载和测试，不改 Rust、AI、真实设置 schema、注册/权限、AGENTS 或主线。本候选不宣称真实联网、Windows物理验收、实际部署/配额、供应商许可、真实 W12 新快照准入、旧凭据实际清理通过。旧组件源保留以供原有隔离测试与迁移，不能因此称旧深层原生命令已停用。A/B/C最终同一集成提交必须原子关闭旧原生直连、旧 Host/Key 写/读与授权路径，并验证 Tauri ACL 与登录/锁定/撤权、缓存与历史独立性；真实联机、跨账号合法备份恢复、已保存天气字段许可逐个核准。当前用户仍可保存本机城市/收藏/偏好并阅读已存在成员历史，不能发新天气查询。后续原生能力缺失不应回退旧路由。

建议最终把本前端候选与独立原生闭锁/迁移候选一并整合再跑实际 Windows 隔离合成 UI、旧IPC拒绝、成员隔离，不安装到日用版、不提交真实凭据，不将感知偏好保存或发现状态当授权。所有未执行的真实 WA 项维持原台账状态。
