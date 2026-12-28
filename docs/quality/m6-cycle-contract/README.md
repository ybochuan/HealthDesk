# 06c1 经期普通成员专题：首批纯合成候选证据

2026-12-29。承接 `docs/P5-M6-ordinary-domain-delivery-plan-20261229.md`，本目录独立测试材料，不在任何 app sourceSet / Rust lib / IPC / 生产 schema 中。未开启经期功能、健康服务、通知、授权、备份、同步、药柜或私密域。

## 实查与验证

- 桌面 main f0fdf662cdf2a6f7d884f5fd4af4bf9efdcb3b88、Android 73f7559f20fea5a2fbc9ec20189d11f1312f6fd0 两树中的真正 `p1/web/src/cycle.ts` blob 同为 b5fe3b7279f734ac5f7b8e2ff97357c27411b279，`p1/core/src/member_records.rs` blob 同为 21ee0873e9435cf0df3ceab4ba257accfe207594。实际 TypeScript oracle **14/14**：固定 14 条合成投影，直接 import 原 cycle.ts，不重写桌面算法。
- Kotlin 2.0.21 纯候选相同投影 **14/14**，另外内存模型 **12/12**：创建与重复 operation、不相同 payload、fixture scope/ID、包含端点不重叠、持续中、旧 expected、不变编辑、作废恢复时重验重叠、非法状态、ASCII日期/当天上限、未知/未确认/空结束/原元数据、错误 reason/shape/未启链接、跨记录 operation。共 26/26。
- TDD：先固定测试、空/拒绝 stub，实际 Kotlin 0 pass / 26 fail、退出1；RED stderr SHA256 b098d3437f8cfd8d17936ddb4823912a64f0e3e04f35ae816b286260ad0fea4a。实现最小 fixture reducer 后 26 pass /0 fail，真实 Node oracle 14/14，`cmp` 精确相同（14行）输出 SHA256 2b65add69aa7ee1ee45613c304c927f8209f5582e3ca03f791a603cf69a67f48。最终又通过完整 check.sh。Node v24.24.0、JDK21.0.13 执行 Kotlin compiler 2.0.21 目标 JVM17；八个现有依赖 jar 全部通过 73f 下 verification-metadata.xml 的已有 SHA256；未下载或修改依赖。
- 含闰年、跨年、单日 inclusive、未确认中间项、缺记/不确定、作废、样本不足 null 与一位平均。经期纯 date-only，不造 timestamp，不给生育/避孕预测。不进共享日历/通知。

## 重放

在候选 checkout 根目录（仅需要真实 `p1/web/src/cycle.ts` 及本目录）准备已有 Kotlin 2.0.21 编译依赖的目录，运行：

```sh
M6_KOTLIN_DEPS=/path/to/approved-deps bash docs/quality/m6-cycle-contract/check.sh
```

脚本先校验源 blob 和 8 jar SHA256，再编临时 jar、比较退出状态和输出；无编译/安装安卓，不接触数据库。可显式指定真实 cycle.ts 路径（同一 blob），用于独立云工作树。本次实际在 Cloud Linux 临时目录抽出 exact blob 与测试执行；后续分支新文件内容逐 blob 核对。

## 不能外推的内容

Kotlin Ledger.scope 是测试值，不是 MemberGate 权限证明；元数据、每条 operation 和 head 均仅内存，snapshot 验查计数和当前记录，未测真实 SQLCipher/SQLite、真实原子性、原生并发、锁屏/切人/撤权、实际 Rust RecordBook mutation/错误映射、源合法提交后旧回调屏蔽、真正保存重启、UI、媒体、复查或跨端业务。仅投影双端（实际 TS vs Kotlin）具备真实执行比对；不是 Rust/Kotlin wire contract。暂不实现 link/unlink target 权威，不在历史视图开口。fixture 的 synthetic epoch/scope 无真实密钥或授权。未跑 Android/Windows、不改变依赖/CI，不算 M6 06c1 已交付；后续须在独立合成包内引入实际 MemberGate/Room，审查新 schema/非空备份和 T03/T06/T07/T08，仍仅本机，M4/07d/正式发布另验。
