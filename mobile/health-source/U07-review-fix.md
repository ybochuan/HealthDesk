# U07 独立复审 P1 修复（2026-12-28）

基线 `bdfe371217a4860f9985d5e898f0196354f92251`；范围仅 JVM 候选。基线 32/32 源文件及 fixture 清单的 Git blob SHA 对照远端一致。没有改桌面 TCX、Android 原生应用、R0、真实设备连接或厂商网络，默认能力仍关闭。

## P1-1 FTMS 的准确单位转换

原 `Reading.amount` 用 BigDecimal 精确除 360，循环小数会返回 null，连合法的 10/20/25 km/h 也被拒。0–60 km/h 范围 6,001 个编码值原接受 667 个，拒绝 5,334 个；现有效范围不再按十进制是否终止拒绝。以原始词法值和单位为事实，`exactAmount` 提供不舍入的分子/分母；`amount` 仅为兼容/展示的十进制投影，能精确除则保留精确值，其他采用小数点后 9 位 HALF_EVEN，`amountRounded` 明确标识。边界按未舍入的分子/分母比较；真实零、缺测、单位和原有守卫不变。源记录构造和数据类相等性不改；后续 UI 或原生桥接不得以展示投影替代事实、聚合和传输的准确表示。

BLE Indoor Bike Data 的当前限定帧仍仅已测试的只读标志。现有结构上限为 150 m/s（54000 编码值），不把结构上限说成设备正常速度。测试完整 uint16 输入域：54001/54001 范围内接受，11535/11535 超范围拒绝；额外验证踏频组合、单位、准确比例、量化误差和零值。

## P1-2 行者公开详情的严格兼容

依据[行者公开运动 API](https://developer.imxingzhe.com/docs/openapi/activities/) 的详情示例增加已知封装 `msg` 和已知字段：user_id、device_name、upload_time、thumbnail、爬升/下降、踏频/坡度/心率/功率摘要、FTP/NP/IF/TSS/VI、最低/最高海拔、weather。未确定单位和语义的值不进入 typed streams；核对类型、词法、上限后丢弃辅助字段。body user_id 不作为账户/授权证据，thumbnail 不访问网络；weather 暂收公开示例的空数组，非空结构未经审核仍拒绝。禁止任意未知字段、重复键、错类型、指数数值、坏页、越窗、错原请求；错误 code 不能被 msg 覆盖。原缩减详情仍兼容。全部通过的例子是使用合成值的完整公开字段形状，不证明真实账户/真实响应、非空 weather、权限或 SDK 原生集成。

## 独立红绿证据

JDK 21.0.13.1，Kotlin compiler embeddable 2.0.21（云端已固定工具链），Jackson Core 2.16.1 SHA256 f5f8ef90609e64fec82eb908e497dc7d81b2eb983fe509b870292a193cde4dfb。使用同一固定 base Scope/SleepRules/DailyStepRules 与 32 个核对源文件，独立编译同等 check.sh 套件（非 Gradle 2.0.20 的脚本原样执行）。

- RED: 先加入测试，分别运行 telemetryContract 与 xingzheJsonContract：前者拒绝编码速度 1，后者公开详情包 INVALID；两者退出 1。
- GREEN: 完整 BoundariesKt 退出 0，U07a–i、U05、来源、撤权、幂等、回执、默认关闭及原用例通过；全 65,536 个速度编码值按原上限验证，公开详情正控及 9 个字段/类型负控通过、负控零写；18/18 Python 重新生成 fixture 哈希相符。
- 历史 JUnit：使用先前从 check-history.sh 固定上游 refs 获取的源码树重新编译运行，76/76；R0 oracle：IANA 2026f、schema、10 projection、26 invalid、18 raw + 5 wire、7 序列/30 次，退出 0。
- 未执行 Android SDK/SQLCipher/真实 BLE 物理设备、真实行者请求、Windows 或远端全 CI。FIT/TCX/GPX 的原有限制和长程观测预算没有扩大，未来需独立兼容验证。
