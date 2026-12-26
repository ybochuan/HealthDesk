# HealthDesk

HealthDesk 是本地数据优先的个人与家庭健康记录、整理和参考查阅工具。当前以 Windows 桌面开发和小规模非商业测试为主，P5 手机端尚在后续研发规划中。联网、外部供应商、私密空间与账号权限按各自边界管理；不用于医学诊断、风险评分或替代专业医疗意见。

- [产品与交互设计](docs/01-产品与交互设计.md)
- [桌面最终工程验收与剩余门槛](docs/34-桌面最终工程收尾验收.md)
- [项目进度](PROGRESS.md) · [协作指南](AGENTS.md)
- [第三方许可与来源](THIRD-PARTY-NOTICES.md)

## 开发与测试

框架为 Tauri 2、Rust、Vue 与本机加密 SQLite。使用普通、离线锁定依赖和合成档案。具体工具链、原生及前端验证方式见 AGENTS.md 与项目验收资料。当前工程候选构建与正式分发/签名/真实供应商授权分别核验；不从源码仓库的存在推断安装器已获分发许可。

## Licensing / 开源许可

HealthDesk 自有软件源码（包括自有测试代码、构建脚本和自有技术文档）采用 [Apache License, Version 2.0（Apache-2.0）](LICENSE)。Copyright 2026 HealthDesk contributors。适用文件保留原有版权与来源信息。以官方英文 LICENSE 原文为准。

Apache-2.0 允许使用、修改和再分发原创代码（包括商用），须符合许可条件。项目目前自己的小规模非商业测试定位并不限制许可证授予的合法源码权利。它不表示当前程序、服务账户或安装器已达到公开/商业发行条件。

- 第三方依赖及已带明确许可的文件继续适用各自许可证，不由项目重新授权。
- HealthDesk 名称、标识和图形品牌不授予商标使用许可；Kaushan Script 字体遵守独立 SIL OFL 1.1，其他品牌资产以其明确权利为准。
- 医学参考数据库、外部报告、天气数据、其他服务结果及第三方模型/运行时等不随源码 Apache-2.0 自动授权；须遵循对应权利及用途限制。
- 用户及家庭真实健康档案、身份、备份、令牌、API 密钥与服务账户不是本项目的开源授权对象；不得提交或传播。
- [NOTICE](NOTICE) / [THIRD-PARTY-NOTICES](THIRD-PARTY-NOTICES.md) / [许可与分发审查](docs/35-开源许可与分发审查.md)。

Open-source software licensing is separate from HealthDesk's medical-content review, provider access rights, privacy obligations, trademark rights and the approval of Windows binary distribution.
