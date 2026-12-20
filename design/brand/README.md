# HealthDesk 品牌定稿

- [平台接入规范](platform-spec.md) · [全平台方案图](platform-overview.png) · [深浅图标图](icon-theme-overview.png)。
- [方形矢量母版](source/HealthDesk-Kaushan.svg)：底色、红心切面、Kaushan 字标均可编辑，字标已转路径，不含运行时字体文件。字体许可见 [OFL](source/OFL-KaushanScript.txt)。
- 网页及 PWA 页头使用 [浅色横排 SVG](../../p1/web/public/brand/brand-lockup.svg) / [深色横排 SVG](../../p1/web/public/brand/brand-lockup-dark.svg)，左边红心无底色，右边为品牌字标。正式桌面前端按现有深浅主题切换品牌标，正文仍用系统字体。
- Windows 默认浅色应用 ICO 在 [正式桌面入口](../../p1/core/icons/icon.ico)，现有托盘沿用原生默认图标；[深浅备选与托盘资源](windows/) 可独立选用。当前未新增根据主题自动切换 Windows 系统图标的行为。
- [Android 图标和 Play 商店图](android/) 是设计资源；[Web/PWA 资源](../../p1/web/public/brand/) 包含 favicon、manifest 与图标，不代表桌面版已经变成可独立运行的网页应用。以后独立网页部署时按站点路径验证 manifest scope；桌面前端没有新增 Service Worker。
