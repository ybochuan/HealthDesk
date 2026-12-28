# D6 R2 实际来宾热更新验收记录（2026-12-28）

## 结论与边界

**0.1.2 → 0.1.3 实际 Windows Hyper-V 隔离来宾内热更新主流程已通过。** 实际下载的篡改包被拒绝；正确签名包完整下载、签名验证、再次确认发布、退出、安装、自动重启、显示新版本、再检查无更新均已观察。不是生产发布、不代表 C01–C14 全验收。来宾档案逐项对账、故障回滚与清理三项精确结果仍待补证。没有使用真实健康数据、没有覆盖宿主日用版；main 与冻结代码未改。

冻结候选 `4f93ae7571f1ae2f76b684a51c7b81011d5f9366`。Windows MSVC x64 Release 两独立构建使用同一候选依赖锁 `3572c90532f9b8ad23625f1f82f515c027ffc44447e47958af15a4c3dbb3f4d5`。先前同一冻结源码的本机前验：Web 420/420、封包 66/66、PowerShell 29/29、Windows Rust 信任探针 6/6、ORT 两项及 OCR 四个模型固定哈希通过。未重复使用昨日 0.1.0/0.1.1 包或旧介质。

## 制品完整性

| 版本 | 安装包字节 | 安装包 SHA256 | 签名 SHA256 | manifest SHA256 |
|---|---:|---|---|---|
| 0.1.2 | 343568534 | 88aea9b3662d19514f2d92b2f3e8f135fcb58eb6378acc820181eb71e7c9ec56 | 1dc99d6a51c7774e4b51649a755221f55906ec5a53de6b4310a28ddbb447835b | d31d00f14cab93fffa689657906aca2e40c0ce9a0f1d5304aef823f515963410 |
| 0.1.3 | 343589740 | 69e4999ab907ecc4bf71bb795aa26cd22ff0554b0e8e700e0401176b29f1295b | 44a9b5c421d64a77523b7f8e44c6405d1acbc6beb9e01e5f302585b226696557 | db8f3467596831d2fff62f0c30ff3b5fa5a6df73b206c721942044307b65a857 |

两包 ProductVersion、FileVersion 均与版本一致，平台及同源 manifest、签名文件内容一致，锁及独立公共测试签名身份固定。独立 Rust verifier 逐包实际验证签名，错误版本和变更首字节负控各拒绝，exit0。两包不同 SHA，均小于 512 MiB。WebView2 离线媒体签名 Valid、摘要与固定证据一致，仅测试候选使用。

新只读 ISO 卷 `HD_D6_R2`，688783360 bytes，SHA256 `8abee72018bbeabb16d1efabf7d06c510f3b6168ae2b56eeeaf7cdc474d117b7`。ISO 本机用归档读取器逐一流式计算实际18个文件摘要并与独立 stage 比对 18/18；无额外文件。重新生成 fixture 源数组与媒体，实际 C# 编译，独立纯自检 16/16。Fixture EXE SHA256 `59e7b0f70366db1ae37d384cdf02341f54275e019d8214f457d9c7e96b437594`；源码 `92e651a6460947610086dc32163741954d5b1f2045b2d65865c42264411cedd9`；测试源码 `389ee741741f498b7f6ec79cb31689bc180f05620e29d0cbe374010deeb52685`。未把私钥、口令或真实档案放入介质或仓库。

## 实际来宾观察记录（UTC+08）

| 时段 | 观察与结果 |
|---|---|
| 19:56–20:01 | 用户挂载正确新介质；来宾前一轮 console 显示 HOSTS RESTORED True、TEST TRUST REMAINING 0、TEST SERVER KEY DELETED，另查旧证书 False、443 listener 0、fixture process 0、hosts marker 0。新 fixture 12/12 媒体通过，但因旧回滚证据目录存在主动 STOP；未跳过保护。 |
| 20:04–20:06 | 在已确认的来宾资源管理器检查并重命名上一轮证据目录，保留 5 项原始文件（不删除）；再次通过用户显式启动和确认临时 exact-host、loopback-only fixture。 |
| 20:10–20:13 | 观察 READY mode=old；从新只读 DVD 安装 0.1.2，选择不卸载旧候选，独立候选目录，安装成功并启动。登录前更新面板显示 0.1.2。实际 HTTPS 同版本 manifest 200，UI 显示当前已是最新版本。 |
| 20:27–20:28 | 用户切 tamper；UI 发现 0.1.3，实际传输 327.7 MiB（途中 191.6 MiB 58%），服务 fixture tamper manifest 和 package 200。最终 UI 明确“更新包未通过校验，未安装。请重新检查并下载。”继续运行 0.1.2，未执行损坏包。 |
| 20:29–20:30 | 用户切 new，重新检查并下载；实际 240.3 MiB/327.7 MiB 73%，完整后 UI “0.1.3 已下载并通过签名校验，尚未安装”。明确确认安装，fixture new manifest 200、package 200、随后再次 manifest 200，原程序退出、NSIS 实际安装。 |
| 20:31–20:32 | 原生安装器退出后自动启动程序，登录页与更新面板同时显示“已启动新版本 0.1.3”及当前版本 0.1.3；真实再次检查显示“当前已是最新版本”（20:31:44）。 |
| 20:33–20:34 | 用户确认已手动输入 quit，直接观察黑色 fixture 窗口已退出，0.1.3 保持正常运行。因用户从 GUI 启动 fixture，退出后本轮最终 console 三项没有截取到；**不能据窗口消失宣称信任、hosts、测试key已逐项核验清理**。用户可正常关闭来宾，继续保持隔离、保留检查点，下次启动先查清理，不启网络。 |

证据为实际 VMConnect UI 与 fixture可见输出，不是模拟 UI，不保留真实健康档案截图。未声称下载时锁定/撤权/断开网络、204无更新、错误签名、下载取消、备份与恢复、完整旧实例迁移、无WebView2全新首装或真正发布链路已在本轮通过。独立 verifier 的错版本和篡改负控与实际来宾篡改拒绝分别报告。

## 宿主匿名证据文件 SHA256

- verified-pair-evidence.json: `977ff1f718a1752c3cbf3a57916bd589e94cf2a8c6a64c311c3fe6ad0d94167b`
- iso-evidence.json: `24b71b11eee113e0d343420b5d290afea390537dfbe0ea17c38f2d627d7567b4`
- guest-helper-pure-tests.log: `98a619832e746441fecd50ae501830b3c1e89a677fec6206a75865ce333a49e3`
- signature-verified-0.1.2.txt: `f38b504c9b1f1b9d1fd48042cb601dd3ec6f405e1be3a1ce4ff964487eaf259b`
- signature-verified-0.1.3.txt: `30f90482bdf6754c02ac49dc9aed7c227a8b31d6efc5a14589b65a440b0b25d`
- build-0.1.2.shortpath.log: `059cf35183f2ada45b558b3326817416f7a0e0418fbb50fb88a6d0b56fd651e8`
- build-0.1.3.shortpath-retry.log: `4333fd366a47e1e58d4766ef1d96fbdcd3c8a0cc20c8838025d6063e2bf73b42`

## 下次来宾验收

1. 先核查当前用户测试证书不在信任库、原 hosts 字节及测试标记恢复、CNG 一次性测试key已删除、443无测试监听和fixture进程，保留本轮回滚证据。
2. 登录隔离的既有合成账户，核对升级前后成员、加密档案/原件、备份恢复；没有事前/事后可比证据不得称档案保留已通过。
3. 另验204、版本回退/错签、取消、断开、锁定及更新回滚，结合原C01–C14逐项台账，不覆盖日用安装或生产签名。

## 合并前独立真实本机复验（20:42–21:02 CST）

源码冻结 `4f93ae7571f1ae2f76b684a51c7b81011d5f9366`；验收/台账后继只改变文档，故实际测试字节一致。独立默认 Rust lib 在 Windows MSVC 严格 `cargo test --offline --locked --manifest-path p1/core/Cargo.toml --lib -j 1` 冷编15m05s，执行92.27s，679列出=675 passed、0 failed、4原既定ignored，exit0；日志 SHA256 `b80e715dca8765910cf4a384225738b323df61b1f953abd6e8ac713cff3ac8bf`。不将 lib 结果冒充 bins/R3/P4 或完整远端 CI。

独立前端用原 `npm run build` (Vue typecheck + Vite) exit0，275个静态产物/6,618,335B 清单 SHA256 `1d00c7b322cf8df4e63b874d49e12d5fb488fc84e9341340cbe83310b72a06e8`。原 workflow 自动发现浏览器46套，零豁免、46/46首次运行通过，两档853/1440设计检查通过，实际20:50:42–20:57:09，日志总账 SHA256 `ad25b7356c8ce73103e381eb2335d389a403cb4b358da38904466272bb93908a`；Playwright 1.57.0/core 自官方npm取且SHA512核验，原CI指定系统Edge独立无头合成配置。Web420/420、Node74/74（含此前66及E2合成8），PS29/29和4脚本AST零错、P4天气21/21、错误码104/26域147文件、Q映射复核（未验分母不变）通过；未安装或构建日用包。

合并只含冻结D6候选修复、staging打包及相关测试和台账，候选`dev.healthdesk.updatercandidate`与默认日用隔离、正式签名端点仍禁用。用户已明确日用版暂不构建。CI并行/分层为另一个独立候选，未经真实远端运行不随本次合并；如主线自动CI运行，按实际结果另记。
