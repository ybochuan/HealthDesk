# 三路组合复审：APK 权限证据必须绑定准确构件

基于证据候选 `7d64fda8327aa6a554e8b55ff468c8ae1c693635`，与原产品构建 cf7d6b 的实际 APK 无关地检查验收工具。仅修改 p0 审计工具与测试，不变更产品/manifest/权限/Android 源码或安装。

旧 M5HC 工具接收任意外部权限报告文本，未检查该报告是否来自给定 APK；旧普通/M6/M7 工具虽调用 aapt，却用局部权限黑名单，额外请求其它无关权限仍可能被误判为通过。实际合成负控分别证明旧 M5HC 接受一个独立报告 (exit0) 和旧普通检查器未拒额外请求权限。这里是**验收工具证据缺口**，不是原构件已发现异常权限；原实际构建报告载明其合法权限与下列白名单一致。

- 公共检查函数从给定 APK 实际运行 SDK aapt dump permissions/badging；精确 package、min/target36、声明的 uses-permission 集合，对未知请求行 fail closed。不接收历史孤立文本。
- ordinary/M5 synthetic/M6/M7：只有 USE_BIOMETRIC 与本包 AndroidX DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION；M4 仅再加原 manifest 已声明的 INTERNET、ACCESS_NETWORK_STATE、NEARBY_WIFI_DEVICES；M5HC 仅再加 READ_WEIGHT/READ_SLEEP/READ_STEPS。现有全部 DEX 候选类、隔离及负控保留。拒绝 Python -O 禁用断言。验证前后实际 APK SHA一致才打印成功。签名依旧由 apksigner 独立验证，不能用本脚本替代。
- M5HC 调用新入口：`python p0/verify_m567_hc_apk.py --aapt <已核验SDK工具> --apk <冻结合成APK>`。旧 positional APK + 权限文本调用拒绝。其余沿用 `python p0/verify_m5_apks.py --mode ordinary|m4Lab|m5Lab|m6Lab|m7NativeLab --aapt <aapt>`；readiness保持原独立 ABI 专用入口。不能把试验模式/签名当正式授权。
- `python -m unittest discover -s p0 -p test_apk_candidate_permissions.py`：真实旧工具 RED；最终 5/5，0 failed，Python AST 合法。仅合成 ZIP/模拟 aapt，覆盖实际路径传入、额外/缺失权限、错误包/SDK/格式、前后字节变更、旧文本入口拒绝、原 DEX 负控及合成正常输入。未运行真实 SDK aapt/APK/签名/设备；原构建报告证据不可改为新工具已实跑。后续对已有冻结 APK 只读重查，不需要重编、安装或触发 CI。M4/M5 synthetic 尚未有组合实际 APK，待对应构建和精确 whitelist 复核。
