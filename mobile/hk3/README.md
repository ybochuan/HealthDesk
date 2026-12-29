# HK3 离线阅读候选

这是独立的 Android 16 Debug 工程，包名 `org.healthdesk.hk3`。不在日用工程 settings 中注册，不接受外部传入的文件、网址、身份或授权。仅供隔离合成验收，不得分发。HK1 工程包仍含待审原始内容。两个权利待核指标只展示元数据，不展示或检索五段正文。原指标的规则值不进入 UI。

## 本地构建

使用 Android SDK 36、Build Tools 36.0.0、JDK 17、Gradle 8.11.1、Python 3.14.11 和 SQLite 3.50.4。先配置独立的 GRADLE_USER_HOME 和 ANDROID_USER_HOME，复用已核验的依赖缓存。在本目录运行以下命令。

```powershell
python -B prepare.py
gradle --offline --no-daemon --max-workers=2 --dependency-verification=strict testDebugUnitTest assembleDebug assembleDebugAndroidTest
python -B verify_apk.py
```

prepare.py 只将同一 Git 树中 mobile/android 的依赖校验清单复制到本工程忽略目录。settings 校验两份字节一致。版本目录与 app 依赖约束沿用同一冻结树，HK3 独立锁定。默认构建通过 preBuild 调用 prepare.py --assets，按 HK1 固定指纹重编。其他 SQLite 工具链可能产生不同字节，遇到此情况应核对工具链并保留校验。

verify_apk.py 检查实际 Debug APK 的两份资源、权限集合、SDK 版本、Launcher 和无外带原生库。SQLite 使用 Android 平台只读连接。包读入前有 16 MiB 上限及原始 SHA-256 固定值。仅经校验的公共 SQLite 写入应用私有临时文件，查询后关闭并尝试移除。搜索在内存中完成。没有搜索历史、收藏、成员资料和网页入口。应用不申请互联网、健康、设备或存储权限。系统键盘与第三方输入法自身的记录策略未作认证。

## 仅在新建的 API 36 合成模拟器运行

确保 AVD 名称、序列号与页大小吻合，飞行模式开启，Wi-Fi 关闭。只在专用 AVD 安装本次两个 APK。仪器测试会模拟本包撤回并移除测试写入的包状态，不应在已有个人数据的设备上运行。

```powershell
adb -s $serial emu avd name
adb -s $serial shell getconf PAGE_SIZE
adb -s $serial shell settings get global airplane_mode_on
adb -s $serial install -t build/outputs/apk/debug/HealthDeskHK3-debug.apk
adb -s $serial install -t build/outputs/apk/androidTest/debug/HealthDeskHK3-debug-androidTest.apk
$runner = 'org.healthdesk.hk3.test/androidx.test.runner.AndroidJUnitRunner'
$split = 'org.healthdesk.hk3.ReaderTest#adjacentWindow'
adb -s $serial shell am instrument -w -e notClass $split -e expectedMode $mode -e expectedFont $font $runner
adb -s $serial shell am instrument -w -e class $split -e adjacent hk3-avd -e splitMode $splitMode $runner
```

常规组 7 项。mode 按实际窗口选择 wide 或 compact，font 为 1.0 或 2.0。分屏组另在可分屏的专用模拟器执行，启动系统设置作为相邻窗，不更改其内容。上下分屏可能仍然足够宽，左右分屏通常为 compact，按实际配置指定 splitMode。测试同时校验系统多窗口状态和布局，不能将跳过项记为通过。

## 生命周期及版本

- 只有宽度足够且字号合适时才显示双栏。返回目录保留同次阅读的列表位置。离开前台停止时重建阅读状态，活动重建不恢复搜索、条目或滚动状态。阻止系统截图，排除最近任务，关闭应用备份、自动填充和内容捕获。
- 两份固定资产均为 schema 2、版本 1，synthetic 比 engineering 多一篇合成 FAQ。仅模拟样包撤回时可显式切到已核验的基础包。整版撤回后两个包都不可再选。测试只调用内部方法，包状态写入本地专用偏好，未实现生产撤回源、跨版本签名回退、断电恢复或防回滚。
- APK、调试签名、AVD、日志与缓存均不入库。实际验收见 [专项进度](../../docs/health-knowledge/PROGRESS.md)。
