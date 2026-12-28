# UI-F0：普通同步中心四轴纯显示合同（局部合成首批）
2026-12-29，独立测试候选，不修改生产 UI、原始传输/账本或权限。上位总纲 [dbf92bee](https://github.com/ybochuan/HealthDesk/blob/dbf92bee6eb8e7eea8519c3637f696a08f2797d6/docs/P5-unified-delivery-blueprint-v2-20261229.md) §3、5、6F；[UI v2](https://github.com/ybochuan/HealthDesk/blob/c1b04f415fe50bd01dfe939a05426b82803af951/docs/quality/p5-m6-ui-sync-delivery-acceptance-v2-20261229.md) §5.2。真实冻结 Android PR20 b34ecaff 的 WeightOutbox.kt blob 7c69d0f0ca2a90e8c1d1f7f1ee6416d62bdfc152，实际旧枚举 FROZEN/IN_FLIGHT/PENDING/UNKNOWN/COMMITTED/REJECTED/CANCELLED，仅作体重窄路径参考；本模型不修改或扩展该旧类，不声称已有普通OD1接口。

范围：仅合成 weight 一域的事实(F)、质量(Q)、能力(A)、传输(S)独立显示和动作邀请，32个固定用例。所有输入代表 test-only 假定的 native DTO（包括 scope/epoch、真实原生冻结、同域当前授权和 durability），本模块**不能**认证、验证密钥/真实receipt、查真实数据、生成批、执行发送或取消，模型里的强一致匹配不等于真实原生授权。普通未知/私密类型拒绝显示，不能以此证明真实普通通道无存在性泄漏。只支持本测试weight fixture，未获准任意真实字段、普通其他域或私密。源状态和保真值由原生唯一权威负责；未知/来源不全不伪零。相同本机版本、同scope/epoch、当前授权、精确digest/receipt版本且真实耐久证据才允许 currentConfirmed；历史旧版本仅HISTORICAL，不等于当前ACK；REJECTED/processed不能标COMMITTED；锁定或旧租约输出中性；UNKNOWN/PENDING只能提示人工核对原批，不能新发送；未取得真实冻结证据仅预览。不同步状态与本机保存独立。

实际云端 Node v24.24.0，命令：
```sh
cd docs/quality/ui-f0-presentation-20261229
node check.mjs --stub # 预期exit1，全部32条缺失行为失败
node check.mjs        # 实际32/32，exit0
```
TDD第一轮 hosted JS stub 0/26，最小模型26/26；复查扩6条，原模型3/6、三项预期负控（非布尔许可、未知能力标签、畸形freeze）FAIL，修正全部32/32；云端Node最终独立再跑stub exit1，green exit0、32/32、fail=[]。没有运行生产Web/Android/Rust/Windows或新增UI，未验原生、真实设备、普通存在性、非空保全、正式CI。未来各端native DTO/身份接口、F/Q/A/S词典、双端适配、原始 R3 回归及真实UI验收仍待独立门禁，不因模型通过而开产品入口。

冻结文件SHA256：
- projection.mjs 249c404bc9a6af9231182a46dfb25aadd93929f60c723647f42abbda4bc44688
- check.mjs 441a36dc078e65c1da003e4339aee8c66409574dcbeb2fb6c8ae2abca6b981b2
- cases.json c08a309b90ea3a628c84bb60b23cc00c91b2314823de19e19361972bb3979b08
- 原Node red.log a75b1beada2b877fd5add40b46185b141ba438972501aa0e8f61abe2c07a2275
- 原Node green.log 0042c1ac776934ddd8b2a9a1eeb836062ceda5e7b3202959252dc733bb93699e
