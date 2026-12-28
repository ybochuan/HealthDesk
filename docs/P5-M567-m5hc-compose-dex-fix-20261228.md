# M5HC Compose 编译 RED：以结构化准入分支消除 inline key 返回

冻结父：`b1eda4fce7cf9b109b893732a4498a70135ec18e`，HcEntry.kt blob `a29a76e7ff787fb757508c67e067b814b1f365cf`。真实 Windows 严格构建 M5HC `:app:dexBuilderDebug` exit1，R8_8.9.35 报 `Method name '<anonymous>' in class '$$$$$NON_LOCAL_RETURN$$$$$' cannot be represented in dex format.` 构建日志 SHA256 `dfaa9a756392f49adb2efbcf746b1b7fc42a327d16ef77aed2ed762f78724ab5`。原始日志与本机复核保留在独立工作树，不是本次云端重跑。

实际失败类 `HcEntryKt$M5Entry$1.class`，本机责任人 javap 实证 constant #332 为该方法引用、bytecode 偏移1597 invokestatic #332。class SHA256 `1cdf099e0167cb926f26114604f4f32968dcfc540263d8dc1e27fc331bd878f1`。相对原成功构建，新改动引入 key 内的 `return@key`。保守最小修法不依赖该标记的正常 lowering：deny/pending 分支正常完成，用明确 else 包住原所有工作函数、实际SDK调用及按钮。未更改 token、valid、owner/member、撤权、权限检查、数据、依赖、D8版本、其他模式入口或 APK 审计工具；所有移动的原语句内容不变，只增加缩进。原失败记录仍保留。

- 远端冻结父源码的新增针对性静态回归实测 RED（3项中2失败，旧授权检查通过）；修补后3/3，分别检查三个入口的有效claim、M5HC inline key无return@key且所有授权工作均在else、原epoch/foreground/dispose/generation围栏不变。
- 尚未在云端实际执行 Compose 编译或 D8。实际新 Windows M5HC assembleDebug/assembleDebugAndroidTest、新版官方 aapt/签名及新APK SHA、专用4KB/16KB原生门槛待本机代理续验。旧M4/M5synthetic原已绿构件保持原SHA，不因本次仅M5HC源码集变化重跑；若需证明新树具体构件，须按真实影响矩阵再核对。不关闭原冷 Health Connect RED、不启生产同步/真实蓝牙，不修改main或触发CI。
