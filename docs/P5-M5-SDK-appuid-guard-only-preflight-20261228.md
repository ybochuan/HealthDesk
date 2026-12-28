# M5 真实普通 app UID 的双端前置 guard-only 门禁

基于 a5a0dabfd9d761da7dd3f328906ea1317a5d6828。保留最新实际4KB绿与16KB runner teardown RED（e899bd2）。仅增加测试/夹具的前置验证、未改变任何生产/业务断言/原seed/授权范围。

真实新16KB合成 AVD, app/test/新 writer 精确签名哈希且无健康许可安装完成后，原候选 host preflight 校验 source/tree/已安装字节、官方 model/page/name、16KB两兼容开关关闭、飞行模式、同boot、全新marker。随后只执行一次 guard-only（新增）：
1. Reader HcSdkColdFixtureGateTest#ordinaryUidGuestPropertyMatches 使用真正目标 app instrumentation 的普通 app UID 执行固定无 shell 无提权 getprop 守卫，并确认三项 READ 仍为权限拒绝，无 Health Connect 调用、无数据库访问、无seed。严格 status1/0、OK (1 test)、instrumentation -1、exit0。
2. 仅 reader 过后启动 writer 独立 instrumentation mode=guard，使用同样真实 writer app UID 守卫，并确认三项 WRITE 仍拒绝，立即返回 fixture=guard-ok、instrumentation -1、exit0，完全不取 HealthConnectManager，不执行 initial/delta，不触健康数据。
3. 同一 boot/设备/APK前后不变、没有 writer marker；记录独占 guard-only-started、真实两端 logs、严格结果及哈希。如果其中一个 guard 或 instrumentation 实际拒绝/失败，记录 RED，绝不授权、不seed、不重试，不以 adb run-as 不同SELinux域冒充真实 app，也不提权。只在双端通过且同manifest/boot/原日志哈希一致才允许新版16KB的原 mode=all 运行；正常公开UI授予三+三并记录 writer priority，然后原 all 仅一次，实际失效保持红灯。4KB历史独立writer不支持guard-only，旧路径不改，不重复4KB。guard-only本身无SDK读取/写入，因此与冷SDK gate 分离。

新增 reader+writer guard-only 真正 Android36 SDK、锁定AndroidX monitor/JUnit实际类型编译通过；Kotlin28/28（14+14）、Java14/14、host Python7/7（拒绝缺少/篡改/错误guard结果、错boot/manifest及伪造日志成功）。正式同签test APK重编、新独立16KB普通UID实读与全部冷门禁仍待资源安排；没有证据则保持RED/待验，不碰 M6/M7 现有 AVD，不改 main/生产。
