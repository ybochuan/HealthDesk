# P4 E2b-1 / E3a3-1：设置中心原生配置和权限持久化

基线 88a99b6，独立候选。天气/AI 实际联网仍未开放；候选配置与 runtime grant/系统定位授权/花费确认独立，禁止伪成功。健康证据 E3b、D6、P5 不涉。默认无 P4 网络请求。正式 Key 仅用户在已授权候选配置明确输入时才可进入系统原生凭据库，测试只用合成数据。

1. **设备级天气/隐私**：单一受保护固定路径的 SQLite/原子文件，默认 weather/autoLocate/alerts false、refresh manual、无选定城市和收藏、全局 P4 pause false。配置 CAS/严格 schema、故障不当成功、不覆盖损坏未知文件、不跟随链接。保存只代表用户偏好，不表示源已开放、系统授权已取得、预警/计划任务已运行；实际 release、权限 gate 另列。白名单城市当前仅深圳/北京，手动配置；无定位原始数据或成员字段。持久 pause 只能收紧，不授予任何 purpose。读取不发请求、不续签会话。
2. **账户级 AI**：稳定 service UUID、CAS profile revision、精确配置目标、来源版本、协议/鉴权、显式模型 ID、region/workspace。账号 SQLCipher 元数据与 Key 分离，Key 操作单独按当前 profile/endpoint/secret revision 确认，Windows 原生系统库；真实 endpoint 变化不迁移旧 Key，不在日志、DTO、备份恢复、前端缓存返回 Key。删除/换档、锁/权限改及时阻断旧授权。保留已存在不明历史，拒绝不支持格式而非清库。无实际请求。
3. **候选能力与 UI 接线**：显式 p4-settings-candidate 编译门及 native capability，不使用 WebView 自报权限。只有有效签入的账户/成员可读保存，原生 revalidate；默认生产无可操作 P4 配置。设置中心新增天气与环境、AI 与模型两组及联网暂停治理，保持原 10 组 66 项无候选时不变；候选显示真实保存状态、无授权说明、离线未启用、错误明确，紧凑、中英文、浅深色、键盘、独立滚动。不提供假的连接测试/实际天气值、假健康报告；工作台入口如尚未真实接线则明确候选未启用且非活跃操作，后续独立验证才开放。
4. **验收**：严格 TDD，重启/并发/CAS/跨账号/锁定/撤权/备份负控，默认无网络；前端旧规范和新候选，窄窗键盘/中英深浅色测试、错误码校验，实际 Windows CI 正常和显式候选/native构建。仅推 feature 分支、更新 PROGRESS，无真实服务、日用覆盖或 main merge。
