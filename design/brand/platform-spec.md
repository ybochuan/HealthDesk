# HealthDesk 品牌与跨平台图标方案

## 01 识别与字体（新版：所有图标均保留 Kaushan Script 字标）
- 名称统一拼写 **HealthDesk**。品牌主标记：纯白底 `#FFFFFF` + 正红切面心，心形主红 `#DA2935`、高光 `#FF5960`、深切面 `#9A1125`；字标 `#50182B`。
- **Kaushan Script Regular** 统一用于产品名和各个平台图标内部的 HealthDesk 字样。Windows 小图标、Android 启动器与主题单色图标、网页 favicon 也保留字形，不自动切换为无字。特别小的尺寸只能辨认整体，名称是否可读应和操作系统图标旁的标准应用名分开看。页面正文、表单与图表不在这次更改范围。Windows、Android 的系统级标题/标签字体由系统决定，不用打包字体去覆盖。
- Kaushan Script 是 HealthDesk 后续指定的品牌字标；此包替代旧 Raymont 设计包。`01-source/HealthDesk-Kaushan.svg` 是可编辑母版，白底、切面心、字标分组；字标转为路径，不需安装字体。字体由 Google Fonts 字体仓库提供，采用 [SIL OFL 1.1](https://github.com/google/fonts/blob/main/ofl/kaushanscript/OFL.txt)，允许用于商用 Logo、图标、网页和宣传品。若把字体文件随应用或站点分发，保留原版权和 OFL 条款。本包不含字体二进制，附 `01-source/OFL-KaushanScript.txt`。

## 02 Windows 桌面
- `02-windows/HealthDesk.ico`：16/20/24/32/40/48/64/96/128/256 px，共十档；透明外角、白底、正红心和内嵌 Kaushan Script。
- `tray-16/20/24/32.png`：独立托盘资产，保留字标；16 px 实尺寸下小字不保证可读。Tauri 项目接入时用 ICO 更新打包和安装图标，单独替换托盘使用的 PNG；验证 Explorer、开始菜单、任务栏、托盘、安装器高 DPI 和图标缓存。未修改仓库或安装包。
- [Microsoft Windows 图标尺寸与构造](https://learn.microsoft.com/zh-cn/windows/apps/design/iconography/app-icon-construction)

## 03 Android（设计与资源，不是 APK）
- `03-android/res/`：108×108 dp 自适应前景与白色独立背景。心形与字标都置于直径 66 dp 的保守圆形安全区，保留系统蒙版和动画余量；API 26+ 自适应，API 33+ 另含系统主题用单色层。
- 传统图标按 mdpi/hdpi/xhdpi/xxhdpi/xxxhdpi 输出 48/72/96/144/192 px，均有方形与圆形变体。接入示例：将资源并入模块 res，AndroidManifest 的 android:icon 和 android:roundIcon 分别引用 @mipmap/ic_launcher 与 @mipmap/ic_launcher_round。
- `Google-Play-512.png`：512×512、32-bit RGBA、sRGB、全方形白底，不预加平台圆角或外部阴影；与手机启动器层分开使用。
- [Android 自适应图标](https://developer.android.com/develop/ui/compose/system/icon_design_adaptive)；[Google Play 图标规范](https://developer.android.com/distribute/google-play/resources/icon-design-specifications)

## 04 网页 UI（设计建议，非全站换肤）
- 浏览器标签优先 favicon.svg，附 favicon.ico 及 16/32 PNG；主屏幕另有 apple-touch-icon 180，PWA 提供 192/512 any 和独立 512 maskable。把 web 文件放同一公开目录再加 rel=icon、rel=apple-touch-icon、rel=manifest；示例 manifest 为相对路径，网站若部署在子路径请核对 scope/start_url。
- 页首品牌区（网页及安装后打开的 PWA 页面）：用一体式横向 SVG，左为无底色正红切面心，右为 Kaushan Script 字标；整组为透明底。浅色使用 brand-lockup.svg，深色使用 brand-lockup-dark.svg。wordmark-kaushan 两个原文件名是相同的兼容别名。建议导航展示宽 160–172 CSS px，保留比例并设 alt 为 HealthDesk。浏览器标签和 PWA 安装图标仍使用原方形带字规范；maskable 保留不透明白底，不能用横向品牌标识替换。
- 保留 HealthDesk 现有健康工作台色盘，不拿品牌红代替数据状态。浅色：画布 #F5F5F0、卡片 #FFFFFF、正文 #202A2C、操作色 #176B5D。深色：画布 #101719、卡片 #192326、正文 #EDF4F3、操作色 #62CBB6。趋势和数据仍可沿用雾蓝；临床结论不靠红/绿颜色表达。
- 建议版式：8 px 间距基线，导航高 56 px，侧栏桌面 224 px，设备变窄时折叠；桌面页面留白 24–32 px，卡片间距 16 px、内边距 20 px、圆角 12 px。中英文使用同一版式，英文长名称允许换行；正文用系统无衬线，中英字重与行高统一。
- [MDN 图标与 maskable 安全区](https://developer.mozilla.org/en-US/docs/Web/Progressive_web_apps/How_to/Define_app_icons)

本包是设计和接入资产，不包含可安装 Windows/Android 应用，也没有更改 HealthDesk 源码。
