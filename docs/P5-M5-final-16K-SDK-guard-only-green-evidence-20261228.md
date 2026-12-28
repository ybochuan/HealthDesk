# M5 最终16KB真实冷SDK修复复验（2026-12-28）

**最新16KB非兼容严格 GREEN 1/1，双边普通 app UID 前置严格 GREEN。** 同一生产 app 字节下，4KB 原严格冷SDK GREEN（e899bd2保留）与最新16KB非兼容严格冷SDK GREEN 分别有真实证据。前代73f runner teardown RED以及两早期冷RED独立保留，不覆盖、不删改历史结果。仅合成运行、源/产品/契约范围无扩大，非真机、非生产许可、非M5同步开放。

## 精确构件与源

- 同一生产源码 80098c9，原 app 真构建 b860c3ea875f04a6625ca531ddfe22666f43a3bf，APP SHA615b07d02764ac61e08b069580b7be5a7777d1d1b78e53b50bf61039d2ae261f。新 test freeze 本机 04839a3816beec38eb2b6aa1155c7b641fc55c7a / tree c88029bc1ac15dc54f5ea905be8ab9190a1309c0；同签实际 assembleDebugAndroidTest strict47/47, exit0 (1m11s)，原 app compile Jar426/426逐条SHA等价、原app字节未改，没有重新冒称打包。新 test SHA b295465de26cc9bda3bc0e779a75716afc16bd3e74cafbd72ddd1a26485b90d2，同 app signer 383e6028f52b970ba0308c3377861bf816a30cc01b96a093f510a7a2fc6b02f4，真实 target/API36/runner/aapt/ZIP16确认。
- 04839a3新合成writer真实JDK17/API36直编/签名，APK f8ce3b4a9d672416ad8bf22e0235eee20eb69b81e0d348675ac3e0d6df09de9b signer e4754fb4c50f509089268b47d7e7dacf17514f49809b8c19be16abbf2f9d4690，仍仅原三项WRITE，writer evidence SHA d1c11443649b6c20017a5d2b72212bc884019f6352c52c3d3055cccc335c671b。host Python7/7、实际SDK36 Kotlin/Java类型编译、Kotlin28/28、Java14/14。
- 实际 app classes等价配对证据SHA052597472d8c852c71cc186d2477ee277599ec902a2963c488fe59c1f136aec8；实际三包 source-bound manifest SHA3d864ffe0aee32b5d2ab07b53396c4bd2362e3112824820bad99867d20d890af，溯源SHA6b4847f51699402da53df017f07ae59a44687ab6411e9943f621ab23cdad5df4。三APK签名、安装前/预检/前置前后/原测试前后真实字节完全一致。该测试提交和此文档只本机冻结；远端推送审批未获，不绕过。

## 实际独立设备和过程

全新独立 AVD路径，HD05eFinal16K / emulator-5592 / official system-images;android-36;google_apis_ps16k;x86_64 rev7 extension17，sdk_gphone16k_x86_64/ranchu/x86_64，PAGE_SIZE=16384、bionic linker compat=false、pm compat disabled=true、飞行模式=1、WiFi/蜂窝禁用，boot 6e2d130c-2e9f-4d14-b72b-00e3262c52de、UTC日2026-12-28。三包均无健康权限安装。

1. 真实普通UID前置：reader HcSdkColdFixtureGateTest#ordinaryUidGuestPropertyMatches 1/1、0.158s、status1/0、OK (1 test)、instrumentation -1、exit0，真实固定只读 getprop 读到精确专用 guest 名、三 READ 仍拒绝。writer 真实普通UID guard-only 同一固定属性/三 WRITE 拒绝，fixture=guard-ok、instrumentation -1、exit0。两端无Health Connect SDK调用/平台数据/存储/seed、没有UiAutomation注册、不shell/提权/host冒充/权限变更。严格双端guard receipt passed=true、同boot、同manifest及前后APK字节一致、无seed marker。
2. 仅双端前置严格绿之后，通过公开系统UI首次逐项授予合成writer三写、reader三读；seed前Activity来源优先级列表 writer 明确在列，无排序变更。
3. 唯一原 HcEmulatorTest#platformRoundTrip mode=all：实际 original initial/delta 各一次成功，status1/0，OK (1 test)，INSTRUMENTATION_CODE -1，exit0，5.228s。无前代 UiAutomation.disconnect teardown crash。仍未调整任何业务断言：105→104体重+1墓碑，睡眠，SQLCipher游标/中断恢复，租约失效拒绝，stepAggregateGaps=0、5日无记录/2日 source-incomplete review 原字面0与1234 preserved，weight_record/outbox=0。**source-incomplete 仍不发布为可用日步数。**
4. 同系统公开 Activity sources/totals 显示 December 27 1,234 steps，source Synthetic HC 05e fixture 排第1；Steps > Entries > Yesterday 同源条目与汇总 1,234；截图及XML见证。通过正常公共 Remove all 各自撤销合成reader/writer，逐项开关全false并保留截图。只关闭 5592，adb空、无emulator/qemu进程、D51.27GiB、RAM20.66GiB。未重跑guard或原all、未补零、未重启、未访问真机/真实健康数据/私有平台数据库、未合main/日用。
5. 历史结果分列：73f7559 16KB初轮真正RED（status0后 Process crashed、Instrumentation.finish UiAutomationService not registered；e899bd2完整证据）；73f7559 4KB严格1/1 GREEN（source-before正常，after额外公共总量截图屏锁banner遮挡未得，双方撤权证据完整）；04839a3当前16KB独立补验严格过；相同生产 app 字节，变化只有测试夹具守卫/前置，不宣称最新不同test APK下再次跑了4KB或native19。

## 真实证据文件（本机 D:/HealthDesk-worktrees/p5-m5-sdk-guest-preflight-20261228/.p0/guard16k/evidence）

|文件|SHA256|
|---|---|
|preflight.json|2c7d533d81618615d9baed03ffbf2146ee285988528753958cf43031c7cd9449|
|guard-only-started.json|1596cb261df413d37b170d7a1b5806c9c36f5f0c88548d57d5b4466c8f7fc5ed|
|guard-only-result.json|6e912f645193d53583db9434517e5fabdbd1e8c2b055a66563efea382089d83d|
|guard-reader.log|92ac816537cf3a2795e2337aac666fc9e72a5f113c74a865f0a47ce0569d28fc|
|guard-writer.log|8f62c484201ded0c2131c8df17aa1c0b6046938bc4fd27d6ed1a9b816b0f5f89|
|run-started.json|9ba86cebf451690b2bee2f720ff99007ec434c9d64a731735e1ccd923dd145d4|
|result.json|19e71955be7f870f58fe3d2d4fbc3613b1a5fae52f3015805c402cfa5802dbb4|
|cold-all.log|00f667bee037309494c208e20f9dd76a0f2b79a9d2bf4f29c032f66f00fd240b|
|seed-initial.log|c4f48f7949c816de25d9e8601e59c7ca68d0be52d6a0c0765a63a84da6c481d8|
|seed-delta.log|b38657d9e45183453b628a5cb8d20e2da13309d40d85a9d918301d71f2e5ce95|
|writer-permissions.png|a9997f8cbd6d3ec098d6f2e58b1c8e7641f3c5d832b864910cf6f0cd81e1804c|
|reader-permissions.png|e893c2bbb8b47d7feaa7af6fb9a723ba7de55afcba2d4ace4bc215fe5128a448|
|activity-sources-before.png|4e98471dfee5a6d861dba48dc54316078bf803d9244491a11dd85a0003f41cfc|
|activity-sources-after.png|80572a4f7fb8b30a04d76c244c513b1b0e8710db9f43ec06ee9bb9d1f95bf5e0|
|writer-steps-entries.png|dd0d33d9fecad8362be6ea0a3f30b1042f10d4259211ce8dd5dbeac2a013c483|
|reader-revoked.png|080f6bf92df6ca53b9df1c2c75351e4da69435fa7a1b2c5b571f9f2cfd8c0b05|
|writer-revoked.png|0a7addd4708b16d32c04638854ef32ee5fb05ea54f28a2d9163363a25011cdbc|

后续：严格4KB/16KB真实SDK合成此项已形成双页正证据；历史组合native19/19独立保留。最新整合版本的真实手机（OPPO国行/真实许可）、健康平台/厂商协议、全量业务同步/R0、独立成员/数据治理各专项未凭本次自动放行；仅同一冻结 app 的合成测试切片可结项交接，不宣称所有M5能力生产开放。
