<div align="center">

# HealthDesk

**个人与家庭的健康管理平台**

[![CI](https://img.shields.io/github/actions/workflow/status/ybochuan/HealthDesk/main-regression.yml?branch=main&label=CI&color=0e7c86)](https://github.com/ybochuan/HealthDesk/actions)
[![License](https://img.shields.io/badge/license-Apache--2.0-0e7c86)](LICENSE)
[![Tauri](https://img.shields.io/badge/Tauri-2-147a8a)](https://tauri.app)
[![Rust](https://img.shields.io/badge/Rust-core-147a8a)](https://www.rust-lang.org)
[![Vue](https://img.shields.io/badge/Vue-3-147a8a)](https://vuejs.org)
[![Platform](https://img.shields.io/badge/platform-Windows-147a8a)](#当前状态)

[中文](README.md) | [English](README.en.md)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/v33-workspace-dark.png">
  <img src="docs/assets/v33-workspace-light.png" alt="HealthDesk 工作区（合成数据示例）" width="860">
</picture>

</div>

HealthDesk 是本地数据优先的个人与家庭健康记录、整理和参考查阅工具。健康档案保存在本机加密存储中，不依赖云账号；联网、外部供应商、私密空间与账号权限按各自边界管理。

## 特点

### 全家一份档案

每位家庭成员独立加密空间，日常测量、体检报告、病程就诊、用药记录按人整理，历年对照一目了然。左侧导航按成员切换，健康总览、健康记录、体检档案、健康日历、睡眠、作息、病程与症状、就诊记录、用药与反应、运动、就诊摘要分区清晰。

<div align="center">
<img src="docs/assets/readme/feature-family-nav.png" alt="成员导航与家庭档案（合成数据示例）" width="360">
</div>

### 数据只在自己手里

本地数据优先，每成员独立 SQLCipher 加密库，加密备份可迁移，不依赖云账号。账号仅在本机使用，数据保存在本机。

<div align="center">
<img src="docs/assets/v33-auth-light-dark.png" alt="登录窗深浅双主题（设计示意）" width="720">
</div>

<p align="center"><sub>登录窗设计示意，深浅双主题</sub></p>

### 报告不用手抄

体检报告导入后双栏核对，就诊摘要一键导出，看医生时带得走。今日安排汇总用药提醒、复查计划、作息提醒与体检档案待核对项，不漏事。

<div align="center">
<img src="docs/assets/readme/feature-today-checkup.png" alt="今日安排与体检档案待核对（合成数据示例）" width="480">
</div>

### 只记录不诊断

不做风险评分、不给用药建议，定位是记录、整理与查阅工具。常用指标以趋势呈现：血压、心率、血糖、体温、体重，只展示记录本身。

<div align="center">
<img src="docs/assets/readme/feature-metrics.png" alt="常用指标趋势卡（合成数据示例）" width="720">
</div>

<div align="center">
<img src="docs/assets/readme/feature-blood-pressure.png" alt="血压趋势总览（合成数据示例）" width="720">
</div>

## 功能一览

| 板块 | 细项 |
| --- | --- |
| 家庭成员与总览 | 账号与家庭成员管理；每成员独立档案；趋势总览、人体总览、活动概览；健康日历；快速搜索 |
| 日常记录 | 日常测量（血压、心率、血糖、体温、体重等）；睡眠记录；作息记录；运动记录与 TCX 导入；饮食记录；口腔记录 |
| 体检报告 | 体检档案；报告导入；双栏核对；待核对提醒；历年对照 |
| 病程与就诊 | 病程与症状；用药记录；不良反应；就诊记录；复查计划与待办；就诊摘要导出 |
| 家庭药箱与医学参考 | 账号级共享家庭药箱；离线医学参考查阅 |
| 备份与导出 | 成员加密备份与恢复；家庭加密备份与恢复；药箱加密备份与恢复；CSV 导出；JSON 导出 |

## 架构

```mermaid
flowchart TB
    subgraph Desktop["Windows 桌面（Tauri 2）"]
        UI["Vue 3 / TypeScript 前端<br/>p1/web"]
        Core["Rust 原生核心<br/>p1/core"]
        UI -->|"Tauri IPC 闭集<br/>命令白名单"| Core
    end
    Core --> Account["账号域<br/>SQLCipher"]
    Core --> Member["每成员独立域<br/>SQLCipher"]
    Core --> Cabinet["家庭药箱共享域<br/>账号级"]
    Core --> Private["私密空间域<br/>独立加密（候选，默认关闭）"]
    Core --> Ref["医学参考<br/>独立 SQLite"]
    Core --> Export["明文导出 CSV / JSON<br/>与加密备份分离"]
```

| 层 | 技术 | 说明 |
| --- | --- | --- |
| 桌面壳 | Tauri 2 | Windows 桌面应用，WebView2 承载前端 |
| 前端 | Vue 3 / TypeScript（`p1/web`） | 界面与交互，不直接访问数据文件 |
| 原生核心 | Rust（`p1/core`） | 业务逻辑、加密、备份恢复、导入导出 |
| 接口 | Tauri IPC 闭集 | 前后端命令白名单，未注册命令不可调用 |
| 存储 | SQLite / SQLCipher 多域 | 账号、每成员、家庭药箱、私密空间、医学参考数据域分离 |
| 凭据 | Windows 凭据保护 | 密钥材料由系统凭据机制保护 |
| 备份 | 加密备份 / 明文导出分离 | 加密备份可迁移恢复；CSV / JSON 为明文导出 |

数据域分离：账号、每成员、家庭药箱、私密空间与医学参考互不混存；候选能力（私密空间、天气 / AI、手机接入）默认关闭，相关命令编译隔离或运行时拒绝。

## 当前状态

> [!NOTE]
> HealthDesk 目前是 Windows 桌面工程候选，处于小规模非商业测试阶段，不是正式发行版。

- Windows 桌面工程候选，小规模非商业测试阶段，不是正式发行版；P5 手机端尚在后续研发规划中。
- 正式分发、签名与真实供应商授权等门槛尚未通过，不从源码仓库的存在推断安装器已获分发许可。
- 私密空间、天气 / 空气 / 定位、AI 分析、手机接入等候选能力默认关闭，未正式开放。
- 不用于医学诊断、风险评分或替代专业医疗意见。

> [!IMPORTANT]
> HealthDesk 只做记录与整理，不提供医学诊断、风险评分、用药或治疗建议，不能替代专业医疗意见。

## 文档

- [产品与交互设计](docs/01-产品与交互设计.md)
- [桌面最终工程验收与剩余门槛](docs/34-桌面最终工程收尾验收.md)
- [项目进度](PROGRESS.md) · [协作指南](AGENTS.md)
- [第三方许可与来源](THIRD-PARTY-NOTICES.md)

## 开发与测试

| 开发项 | 说明 |
| --- | --- |
| 目标平台 | Windows 桌面 |
| 工具链 | Rust、Node，具体版本与安装见 [AGENTS.md](AGENTS.md) |
| 前端 | Vue 3 / TypeScript，位于 `p1/web` |
| 原生核心 | Rust，位于 `p1/core` |
| 依赖 | 普通、离线、锁定版本依赖，不临时拉取未锁定依赖 |
| 数据 | 开发与测试只用合成档案，不使用真实健康档案 |
| 验证 | 前端、契约、浏览器与原生回归的运行方式见 [AGENTS.md](AGENTS.md) 与项目验收资料 |
| CI | GitHub Actions 主线回归（`main-regression`），覆盖前端、浏览器脚本与原生构建 |
| 边界 | 工程候选构建与正式分发 / 签名 / 真实供应商授权分别核验 |

具体命令以 [AGENTS.md](AGENTS.md) 为准，本页不另行维护命令清单，避免与仓库实际流程不一致。

## Licensing / 开源许可

HealthDesk 自有软件源码（包括自有测试代码、构建脚本和自有技术文档）采用 [Apache License, Version 2.0（Apache-2.0）](LICENSE)。Copyright 2026 HealthDesk contributors。适用文件保留原有版权与来源信息。以官方英文 LICENSE 原文为准。

Apache-2.0 允许使用、修改和再分发原创代码（包括商用），须符合许可条件。项目目前自己的小规模非商业测试定位并不限制许可证授予的合法源码权利。它不表示当前程序、服务账户或安装器已达到公开 / 商业发行条件。

- 第三方依赖及已带明确许可的文件继续适用各自许可证，不由项目重新授权。
- HealthDesk 名称、标识和图形品牌不授予商标使用许可；Kaushan Script 字体遵守独立 SIL OFL 1.1，其他品牌资产以其明确权利为准。
- 医学参考数据库、外部报告、天气数据、其他服务结果及第三方模型 / 运行时等不随源码 Apache-2.0 自动授权；须遵循对应权利及用途限制。
- 用户及家庭真实健康档案、身份、备份、令牌、API 密钥与服务账户不是本项目的开源授权对象；不得提交或传播。
- [NOTICE](NOTICE) / [THIRD-PARTY-NOTICES](THIRD-PARTY-NOTICES.md) / [许可与分发审查](docs/35-开源许可与分发审查.md)。

Open-source software licensing is separate from HealthDesk's medical-content review, provider access rights, privacy obligations, trademark rights and the approval of Windows binary distribution.
