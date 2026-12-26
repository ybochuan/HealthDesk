# Third-party notices / 第三方许可与来源

此文件是**源码仓库第三方许可索引及实际分发审查入口**，不是所有发布包的完整法务授权或签名证明。HealthDesk 自有源码 Apache-2.0 不覆盖第三方、品牌、数据及服务权利。所有原始版权、许可证及受约束的 NOTICE 必须保留。

## 当前仓库中可直接核对的许可文件

| 组件/资源 | 当前原始许可/NOTICE |
|---|---|
| Apache ECharts 历史设计资源 | [LICENSE](design/v1/vendor/ECharts-LICENSE.txt) · [NOTICE](design/v1/vendor/ECharts-NOTICE.txt)；其子组件另有许可，实际分发时核对对应版本及完整通知 |
| Lucide 历史设计资源 | [v1 LICENSE](design/v1/vendor/Lucide-LICENSE.txt) · [v2 LICENSE](design/v2/Lucide-LICENSE.txt) |
| Motion 历史设计资源 | [LICENSE](design/v1/vendor/Motion-LICENSE.md) |
| Kaushan Script | [SIL OFL 1.1](design/brand/source/OFL-KaushanScript.txt)；现有字标为轮廓路径，不推断图标/商标许可 |

这些是仓库已有原文，不能自动视为当前 npm/Rust 实际发行包所需的全部 NOTICE。源 JSON、PDF 示例及其他研究素材依原许可与来源；来源不明确者不得对外分发。

## 锁定依赖许可清单

- [原生 Windows 默认图／npm lock 541 个条目](docs/third-party-dependency-inventory.csv)：391 Cargo 解析项 + 150 npm lock 项，版本及声明许可、顶层通知文件名；含开发/构建/平台可选依赖，因此不是二进制 SBOM。
- [天气 Broker 的 Windows x64 Cargo 解析许可清单](docs/licensing/weather-broker-cargo-license-inventory.csv)：59 个解析依赖（含 test/build），离线 cargo metadata --locked --filter-platform x86_64-pc-windows-msvc，0 个 NOASSERTION；yasna 0.5.2 缓存包无顶层许可证文件，需追索对应版本原文，而不是推断无许可或自行替换许可证。
- 原生图中的 MPL-2.0 组件包括 cssparser、cssparser-macros、dtoa-short、option-ext、selectors。分发含 MPL 覆盖的可执行形式时，需要按该许可提供相应受覆盖源码的取得方式，保留通知；自有独立文件采用 Apache-2.0 不消除该义务。见 [Mozilla MPL FAQ](https://www.mozilla.org/en-US/MPL/2.0/FAQ/)。
- 对于 MIT OR Apache 等可选表达式，应记录实际采用分支与所需原文；AND 组合应满足各项适用条件。原声明不等于已取得最终二进制分发许可。

## 执行时依赖、数据及内容（独立权利）

| 范围 | 分发前要求 |
|---|---|
| WebView2 Standalone/四个MSVC CRT/DirectML | 固定版本、实际包SHA及原厂分发条款。来源/签名/逐件校验已测试，不等于再分发授权。 |
| ONNX Runtime/RapidOCR 及 OCR 四件固定资产 | 逐版本确认源、模型/字典许可与相应 NOTICE；模型SHA完整性不等于许可。 |
| SQLCipher/SQLite/OpenSSL、Rust/前端依赖 | 结合实际静态/动态链接、构建图、出包清单输出准确的软件成分表及原始许可包。 |
| 医学参考公开资料及结构化数据库 | [内容规则](p1/core/medical-reference/README.md) · [来源及审核](docs/16-medical-reference-sources.md)；公开可阅读不等于自由再分发原文/图表。 |
| 天气及 AI 服务 | 各供应商条款、用途、配额、署名、数据留存与受控转移独立；不包含服务密钥、数据批发或生产启用权。 |
| 品牌与真实健康资料 | 商标/品牌资产独立；真实健康档案及个人资料不进入开源许可。 |

最终对外分发前应通过 [开源许可与分发审查](docs/35-开源许可与分发审查.md)，生成与**实际最终二进制和安装器**一致的 THIRD-PARTY-NOTICES/许可原文包、SBOM 与引用来源。不得将本索引标记为完整商业发行许可。
