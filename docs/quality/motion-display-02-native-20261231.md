# 手机运动工作台 · 展示 02 周概览原生验收

2026-12-31 启动，结束时间见候选进度。仅普通 Debug 固定合成展示。冻结提交 `a5d4a6f2886454b7252ce60d022b091cf92f1685`，独立 detached worktree。未叠加展示 01、联合 ZIP、正式 UI v2、M6 六域补丁或 03–05。

## 输入和构件

|文件|字节|SHA256|
|---|---:|---|
|HealthDesk-motion-display-02.patch|11557|a3b21ba115ef2292b066705ecfddf2f812f9b129c68b5fecb6b98a484230f127|
|HealthDesk-motion-display-02-QA.md|3829|ef655e37116e9d3833568462b8fd5a0670c005a840c4d75a4e8282c8d39bce9e|
|app-debug.apk|34510361|2a1caa23576534b2d2be51da044142a28afd1f01b8f69f62867be2c1979368be|
|app-debug-androidTest.apk|2528959|87f65beb5ffe102a21ed884e3befeaae53d09e1e412e0592dce0c84ead026b18|

本机原件长度及 Get-FileHash 均匹配。git worktree add --detach、git apply --check --whitespace=error、git apply、git apply --reverse --check、git diff --check 均退出 0。反向仅检查。原补丁五文件原样保留，未修补或放宽测试。合并清单中 MotionWeekPreviewActivity 未导出，无过滤器，无正式导航。保留原权限及系统保护。此宿主随采用该清单的 Debug 打包，本轮只验普通包。

## 实际执行

- D 盘本机 JDK 17.0.21.1+2、Gradle 8.11.1、SDK 36、Build Tools 36.0.0。只复制 modules-2 离线缓存到独立 .p0/gradle，沿用工程锁。mobile/android 下运行 `gradle.bat --offline --no-daemon --max-workers=4 :app:assembleDebug :app:assembleDebugAndroidTest`，退出 0，65 项执行。双 APK 分别执行 `zipalign -c -P 16 4 <apk>` 均为 0，仅证明 ZIP 对齐。
- 两次 `avdmanager create avd -n HDMotion02Synth<K> -k "system-images;android-36;<tag>;x86_64" -d pixel_6` 均为 0。cmdline-tools 12.0 有 package.xml 的 abis/translatedAbis 解析警告。按 4、16 顺序冷启动，-no-window -no-snapshot，核名后读取 getprop ro.build.version.sdk、getconf PAGE_SIZE、指纹和 ABI。两台均为 Android 16 API 36 x86_64，BE2A.250530.026.F3/13894323。未更改页兼容开关，bionic.linker.16kb.app_compat.enabled 回读为空，不能证明禁兼容或原生业务库加载通过。
- 为限制设备目标，采用指定序列号的 adb 替代 QA 的 connectedDebugAndroidTest。确认包不存在后逐件 `adb -s <serial> install -t <apk>`，均退出 0 且 Success。仅执行 `adb -s <serial> shell am instrument -w -r -e class org.healthdesk.preview.MotionWeekPreviewTest org.healthdesk.preview.test/androidx.test.runner.AndroidJUnitRunner`。每组回读应用语言、夜间模式、字体倍率、覆盖密度和 am get-config 的逻辑宽度。语言 en-US / zh-CN × 浅 / 深 × 1.0 / 2.0 × 320 / 840 dp，密度 320，逻辑高 960 dp。

|AVD / 端口|镜像|实测页字节|通过|
|---|---|---:|---:|
|HDMotion02Synth4 / 5580|google_apis|4096|16/16|
|HDMotion02Synth16 / 5582|google_apis_ps16k|16384|16/16|

唯一方法 `readOnlyWeeklyCards` 共执行 32 次。每次 adb 退出 0，方法状态 0，OK (1 test)，Android runner 最终码 -1。无跳过。两台均恢复 1080×2400、420 dpi、1.0、custom_bedtime、应用语言 []，回读与初始一致，emu kill 正常退出 0 并确认设备离线。独立 AVD 留存。候选本地 .p0 下 build.log、create{4,16}.log、{4,16}-matrix.log、matrix.py 为原始证据，脚本 SHA256 dc9037825e120199804f8b2af998db7aa69d7b9cf30a8b3cc8642041f484abb4，限全新空设备。

## 结论和未验项

ActivityScenario 检查未导出，Compose 验证虚构标识、滚动后三组摘要和两组日图说明可见、唯一空态文本及无点击或编辑语义。周一延续 10 分钟、0 次开始、距离与步数未知。周日 10 分钟、1 次、1.23 km、运动步数明确为 0。空周 0 分钟、0 次、两项未知。期望文案取自同一语言资源，另核对中英文 XML。七槽索引 0 / 6、其余缺测、空周提前返回、双列条件及点击空回调仅按源码核对。日期和跨周值固定，未测时区计算或真实汇总。未复跑展示 01 参考测试。

未截屏或读取受保护画面。可见性断言不能证明全文无裁剪、换行、孤点像素与轴对齐或实际朗读。下一步在合成环境人工目视并用 TalkBack 听辨未知、零、跨周及空态。未接入真实设备、业务、数据库、授权、同步或发布。未改 main，未提交、推送或合并。
