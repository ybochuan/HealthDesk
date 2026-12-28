# P5 M7 · 标准 BLE 合成验收

2026-12-28，独立本机分支 `feat/p5-m7`。基线为 05d `29f98dd8ee3e8e79ac86fa1b01cd2f15cfa986f9`，产品与测试冻结 `11e3c8e6aee0a708c2038265c52a54bb4cb6fb61`，Git tree `cfd968af3d857473663db68d9305078d766cf1d9`。依据 [v1.5 §6 及原矩阵](P5-Android客户端与桌面同步技术规范.md) 和 [A16-G11](P5-Android16原生底座深化与验收.md)。本轮编号限于用户指定的 BLE 子任务，未勾选原矩阵 07b 双桌面、07c 体重业务同步或 07d 逐域扩展；原 07a 仍欠真实型号、固件与 F5 验证。

## 实际范围

| 本轮 | 实现与断言 | 边界 |
|---|---|---|
| 07a | `SyntheticBle` 由单个模拟 owner 持有固定登记外设，区分 API、BLE、开关、SCAN、CONNECT、适配开关。主动发现 15 秒，选择后从首次发现起总计 90 秒。用户选择、模拟配对、系统 bond、成员绑定、一次授权、连接核验及订阅分离。 | 时限仅为合成参数。无真实扫描、自动重连、自动认领、GATT 写、厂商协议。登记只接受合成硬件和 `fixture-1` 固件，使用夹具对象身份，不用名称、MAC 或服务号认人。 |
| 07b | `SigDecoder` 只读完整最终特征，逐字段小端解析与长度校验。四项共 88 种低位 flags 组合，逐个前缀截断、尾随字节、超长、保留位和无效值有反例。 | 超出本实验支持的组合严格拒绝。只解码，不作诊断或仪器合规声明；不拼接片段，不接增强历史记录。 |
| 07c | 共用 `ReadScope`、`SpaceLease`、`Capture.SYSTEM`、本人 A；同 owner 一次一台，票据按对象身份隔离。模拟事件串行，切人、锁定、失焦、权限丢失、失密、断线、超时、取消、撤权后旧票据拒绝。 | 只在 JVM 测试模拟系统信号；owner 必须收到所有生命周期变化。计时在操作或轮询时检查，无后台定时任务。系统 bond 恢复不能恢复业务许可。 |
| 07d | 四类合成外设，单次订阅单个回调序号 1。同票据同序号同原帧幂等，异义拒绝且清掉预览；错误顺序、槽位、访客、设备、特征与旧代次不产新结果。 | 序号只代表合成投递，不是仪器记录 ID；不按数值合并不同测量，不声称跨重连去重。选 HC 后拒绝同路 BLE。无可靠源 ID、源版本、时区与实际成员证据时一律只待核对。 |

原帧按活票据单独复制，失效时清零 owner 所持字节并撤下预览，已合法交付给调用者的副本不能追溯回收。源时刻保留无时区本地时间；缺省为空，部分未知或非法日期拒绝；接收时刻另存，不能代填。无持久化、无跨端身份或新错误码、无手录和 HC 账本写入。局部解码结果保留 SIG 原单位，不新增共享业务模型。未接真实用户 UI，合成枚举不充当可公开错误码。

## 正式资料与版本

核对 [Assigned Numbers](https://www.bluetooth.com/wp-content/uploads/Files/Specification/HTML/Assigned_Numbers/out/en/index-en.html)、[GSS](https://www.bluetooth.com/specifications/gss/) 2026-12-18 PDF（SHA-256 `5207f366e7d77298cb0caedeb87784898c14f6e30bcdcf8b35daf8acc0d33408`），§§2.1.1、3.34、3.80、3.126、3.239、3.242、3.276。未分发标准、代码或测试素材，向量独立编写。

- [WSS 1.0.1](https://www.bluetooth.com/wp-content/uploads/Files/Specification/HTML/WSS_v1.0.1/out/en/index-en.html) 181D/2A9D indication。0.005 kg 或 0.01 lb 编码粒度，用户位、BMI 与身高配对留存，0xFFFF 不成功拒绝。实际精度需另核 Weight Scale Feature。
- [BLS 1.1.1](https://www.bluetooth.com/wp-content/uploads/Files/Specification/HTML/BLS_v1.1.1/out/en/index-en.html) 1810/2A35 indication。SFLOAT 成对压力（mmHg/kPa）、均压、脉率、状态和用户位；缺少主压力拒绝，均压与脉率 NaN 保留缺失，状态不推断左右臂。
- [HRS 1.0](https://www.bluetooth.com/wp-content/uploads/Files/Specification/HTML/HRS_v1.0/out/en/index-en.html) 180D/2A37 notification。8/16 位心率、接触状态、能量原始码和按先后顺序的 RR（1/1024 秒）。不折算热量或静息心率。
- [HTS 1.0](https://www.bluetooth.com/wp-content/uploads/Files/Specification/HTML/HTS_v1.0/out/en/index-en.html) 1809/2A1C indication。FLOAT 十进制原值、°C/°F 及 1–9 部位码。中间温度与中间袖带压拒绝。
- [Android BLE](https://developer.android.com/develop/connectivity/bluetooth/ble/ble-overview)、[蓝牙权限](https://developer.android.com/develop/connectivity/bluetooth/bt-permissions) 和 [Android 16 行为](https://developer.android.com/about/versions/16/behavior-changes-16) 仅用于建模。KEY_MISSING、失密、旧式 bond 丢失均撤销，后续加密恢复不自动重配。OEM 广播差异、真实权限、保护等级和关联身份待实测。
- 仅查阅 BSD-3-Clause 项目的公开说明与版本参考，[Android BLE Library 2.11.0](https://github.com/nordicsemi/Android-BLE-Library)、[Kotlin BLE Library 2.0.0-beta04](https://github.com/nordicsemi/Kotlin-BLE-Library/releases/tag/2.0.0-beta04)、[nRF Toolbox 4.6.1](https://github.com/nordicsemi/Android-nRF-Toolbox/releases)。未引入以上依赖、资产或 GPL 源码。M7 仅依赖既有 contract、锁定 Kotlin 2.0.21 和测试 JUnit 4.13.2。

## 独立审查和复跑

初版 18 项通过后，独立只读审查发现核对对象仍能复制旧帧、超时不先查询状态就阻止下一次主动发现，并要求验证 SELF 误标 B、第二外设抢占。同批修正为原帧仅 owner 持有、发现前检查过期、旧租约永久退休、本人 A 严格校验，补三项与既有失权用例。未记录测试失败，不把审查推断当成红测。

Windows x64，Temurin 17.0.21.1+2，Gradle 8.11.1，严格依赖校验、离线。仓库根运行 `python p0/verify_p5_plan.py` 通过（50 项计划检查）。在 `mobile/android` 运行：

```powershell
gradle --offline --dependency-verification strict --max-workers 2 -Pm7Lab=true :m7Lab:clean :contract:clean :m7Lab:test :contract:test :m7Lab:jar
gradle --offline --dependency-verification strict --max-workers 2 projects
gradle --offline --dependency-verification strict --max-workers 2 :app:assembleDebug
```

冻结后干净构建 11 步全执行，JUnit XML 汇总 M7 21/21（解析 7、流程 14），共享契约 45/45，均无跳过、失败或错误。专属 `m7Lab/build/libs/m7Lab.jar` 31072 字节，SHA-256 `84ff212b4d3e269fb96e10329c79ceedfcd0b82d6f58c962149ce0ffac73caca`，两次构建相同。需随现有 contract 和 Kotlin 运行库使用。默认 projects 仅 app、contract。

默认 Debug APK SHA-256 `3048df1f8bb125e8b50dd144e1982cc7a3af5386693b852922063711b0154046`。Build Tools 36.0.0 的 `aapt dump permissions` 仅见 USE_BIOMETRIC 和包内 DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION，解包 6 个 DEX 均无 `org/healthdesk/ble/`。构建提示三个已有原生库 libjnidispatch、libsodium、libsqlcipher 无法 strip，原样打包。未安装或执行 APK。

仍需独立批准与验收的范围包括 Android 实际 BLE 和逐型号链路、真实授权与仪器读数对照、Android 16/37 ARM64、16KB、折叠/分屏/主题/双语交互、加密入库与恢复、双机同步、完整 CI、签名和发行。未使用 adb、真机、真实健康资料或网络采集，未改桌面和其他冻结树。
