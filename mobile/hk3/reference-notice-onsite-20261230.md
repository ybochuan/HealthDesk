# HK6 Android 独立参考声明现场验收（2026-12-30 20:52 CST）

固定产品候选 dc68e3003fc78d931da0c055a71dd960f579e401（初始 A3 1160d04）。独立 HK3 工程、冻结公开工程知识包、无真实用户/医疗档案，不是正式读者发布或 HK4 草稿入库。

## 本机编译与构件

Windows、JDK 17.0.21.1、Gradle8.11.1、API36 rev2 / BuildTools36.0.0、Python3.14.11 / SQLite3.50.4。独立 D: 目录、复制原 HK3 锁定离线依赖缓存、独立 Android user dir；`python -B prepare.py` 后真实 `testDebugUnitTest assembleDebug assembleDebugAndroidTest`，严格 offline/dependency-verification、66执行、1m48s、exit0。JUnit XML 2 suites 5/5、失败0、跳过0；包含新增中英声明与备注测试2项。原 `verify_apk.py` 验证 app APK（冻结两个 HK1 资产、权限/SDK/Launcher/无外带 native libs）成功；两 APK apksigner 唯一同签名证书 SHA256 2a76d31085bb7c0c06d78b788f6da264367ad35da71ccda994b64be7037f948f。APK：
- org.healthdesk.hk3 v1/1-hk3-local, 20,492,469 bytes, SHA256 9a81a9d482efe460071dd0455130835cf47c3bee3a925ff14932cfd5af201cbd
- org.healthdesk.hk3.test, 2,250,133 bytes, SHA256 b0c5d28c606b9856677d4bdacdfb6728646b891522d18b031fcd73313a997457
- 两件 API36，测试 target/runner org.healthdesk.hk3.test/androidx.test.runner.AndroidJUnitRunner 核对。编译原始日志 SHA256 548f8d5648e82a39ea226ddb96598327ca79bc9887ca0b8d043c069fe6d9743e。冻结 V1 资产未变；没有 HK4 草稿、生产路由、真实权限或日用程序修改。

## 真实双页界面与可访问性

|独立合成 AVD|页大小 / 视觉|真实方法|时间|原始日志 SHA256|
|---|---|---:|---:|---|
|HDHK6Ord4_20261230|4096；320x640 px/160 dpi 小屏 compact/1.0|8/8|15.215s|e2f4a2836648069d39f50b52a51a8b8021b35624aff613c49a9d01ca6b8ea591|
|HDHK6Ord16_20261230|16384；2560x1600 px/320 dpi tablet wide/1.0，非兼容模式|8/8|24.012s|6c48b5a3f86d3e36c6773237b5d6c261b3790584c594032fb61303e0935cf03d|
|同16K独立重复|font 2.0，compact 回落，之后实际恢复1.0|2/2|5.793s|9d3c424e3127063ed5b880f5c6cdc0956df6c8b00efbcbb7023c2c9aa015ef8d|

两页验证 API36 x86_64 / User0，分别新的 boot（60a3fdcd-0abd-4594-b2c9-75523f742173 / 41f7895a-cd9d-45c9-a78e-106d2b726aba）和新安装，同一对 APK 逐次 hash。飞行模式1、Wi-Fi0；16KB 官方 noncompat 选项 before/after linker compat false/pm compat disabled true；不改变任何日用设备。8方法：CatalogTest exactDesktopFixture/corruptAndWrongVariant；ReaderTest adaptiveAndHeldContent/metricAndCitations/referenceNoticeAndSourceUncertainty/privacyAndStop/withdrawalAndExplicitFallback/keyboardAndBack。2.0字体额外 adaptiveAndHeldContent/referenceNoticeAndSourceUncertainty。每个实际方法起止状态 1→0 恰一次，各组原始 OK(8/8/2), final -1，adb exit0；Python 独立解析 8/8+8/8+2/2，实现真实 18 次成功（2 次重复字体组，不称18个独立功能）。两台隔离 AVD 已关闭但未删除。日志及 postcheck 保存在 D:/HD-HK6-Android-20261230，签名密钥/APK/AVD/真实资料不得上传。

本轮实现的短/完整中英文声明、两日期不明提醒与来源状态实际界面测试成功；当前原冻结包没有空源映射合法案例，空来源防御性提示仅宿主契约，未声称真实空映射源已执行。旧分屏独立测试、物理手机、Windows WebView2、正式生产接线/分发、HK4 237篇及四审尚未通过；用户要求参考性质与缺失备注已贯彻，不把自动化当医学审批。无 main 合并、CI、Codex 或日用版。
