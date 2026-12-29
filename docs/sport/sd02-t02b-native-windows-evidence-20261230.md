# SD02 T02-B1/B2 Windows 原生固定偏移与只读重复审查（2026-12-29 至30）

**独立 test-only 候选最终：新6/6、联合34/34、默认旧域5/5、默认候选注册0，实际 Windows 通过。** 不表示完整T02、持久去重、真实设备接入、产品功能、全量测试、主线或发行许可。

## 冻结和验证范围

直接父是 `5fad6e839307d1f70888673c910d3a4e4555dd1b`（树 `b4064a22f05834f2788585a351d91fc68134e505`），此父为未执行RED草案；其原测试文件 blob `233d3a97db60f3aead4b3d96c53df1a802362a8b` 17619字节全文作为最终测试的完全一致前缀（之前A7原10252字节也完全一致）；最终仅追加两个真实行为RED先行的安全回归。T02-A `b5c752198039e1621d42db211ffad0a2ce0b8acf`（树 `4463a6bff0596066a54ce6aebe224a553cb288a4`）和原T01 `2518352212ec5e0c0941e72a15eb86c5c0161a16` 保留为各自证据链。未合并 b89/主线。

原云端计算机重置、两次连接失稳，按用户授权改用 Windows 宿主独立纯文件根、C盘独立缓存/增量target/合成临时目录及固定工具链；未复制 .git，不访问日用库。首次 Git archive 字节校验被 EOL转换拒绝，保留失败记录，改以原专用T01冻结对象库 read-only cat-file 原始blob 流导出，逐个 Git SHA 验证1126原对象。按 b5c 精确源码5路径覆盖并独立重算1129 tracked Git root tree；追加原RED草案2路径，独立重算1130 tracked root tree 与5fad完全相同。无 .git/符号链接/reparse；另外4锁定OCR模型由明示白名单逐尺寸/SHA256验证。Rust1.100.1 (20ddd0171 2026-11-25) x86_64-pc-windows-msvc、Cargo1.100.1、MSVC14.51.36231、Windows SDK10.0.26100.0。原产品Cargo.lock原始 SHA256 `98b75387a74939b202807043c811761dc473ff2483d21d58a17449ab7b61ac79`，557/557 registry crate SHA256匹配，独立 clean cache 仅复制冻结 tarballs/index 后重新解包；ORT 固定 dist `f99aaef23f12986abb05924c944d8433521263ad756b462df762a5a982c98405` 两文件 `DirectML.dll` / `onnxruntime.lib` 原锁哈希验证后独立复制。18份冻结 fixtures 重生逐文件SHA一致。CLI `--locked --offline`，固定本地ORT cache、无联网回退；不改产品lock/manifest或启动安全配置。初始C95.9GiB，最后C91.47GiB/D103.41GiB（D空间扩大由用户单独批准清理，本专项不参与）；本专项不新增D盘占用。单一2-job runner设C50/D20硬下限、其他编译/快速D下降时停止自身，不重启原工作或改动其他目录。

## 变更

第一轮仅 test+sport-workbench-candidate cfg 内的 `p1/core/src/accounts_sport.rs` 从原 blob `00536550c529592a663a40b4f66db33a4920c191` 改为 `a5cb0d4ea7a2c3e9d7e4fa742f40fe9cf44ca3b0`（17,505 bytes）；独立逐blob复核1130 tracked，相对RED草案其余1129原样，原测试断言不变。

- 仅已明确确认 UTC 或固定整数分钟非零偏移(-840..840)，绑定从真实UTC换算的当地开始日；不从系统时区猜测，不接纳未确认零偏移、日期矛盾，无法表达 DST/中途偏移变化的资料仍待核。原源UTC毫秒、距离原值、缺测、canonical facts和 source identity 不改变。独立 versioned 日界/投影证据与原file/fact digest绑定；保留准确当地始末日、旧 UTC 分钟 floor+时长 half-up(max1)、当地午夜cuts及距离3位km half-up，与现有TCX投影口径一致。未知不是零。
- 动态只读 `sport_review`：复用原 `sport_inspect`、真实 Accounts 成员授权和guard，复用 `activity::ordinary_export_records` 的验证后有效活动fold，读UTC半开分钟区间；不另建活动状态。只读审查当前有效暂存票、重验实际 raw/canonical/projection/作用域/原TTL，拒绝失效或篡改；同源同事实同确认投影为精确**暂存**重复，同源不同确认/事实为冲突，异来源同事实或重叠仅疑似。不自动归并、删除、切换主源、落盘或发回执；旧手录/TCX投影冲突是 review flag。当前旧布局持久FIT检查恒为 Unknown，不提供 commit/retry/授权证明。原生 guard、history、原deadline交付前复核，不刷新原认证idle。
- 原守卫上限20票/单4MiB/总16MiB/4096单点/16384总点/300s，仍严格。没有生产IPC、持久 Schema、同步、文件picker、新权限或实际用户数据修改。

## Windows 第一轮实跑证据（后续安全收紧前，不冒充最终产物）

所有日志前后重新 SHA256 与退出包匹配；stdout/stderr分开记录。前台重复门曾检测原任务仍在运行而退出，没有启动第二个编译。在连接中断期间原 runner 独立继续，复连验到真实退出。

| 门禁 | 实际结果 | stdout SHA256 | stderr SHA256 |
|---|---|---|---|
| 精确 draft RED | 368条 Compiling；781.24s；19个编译错误全为预期接口缺失，exit101，stop_reason=null | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` | `c3347e3a301c9d1876c49fc75457f54758fb54ef2675dcb55e179a29c05608a8` |
| 新GREEN | 4/4，0 fail/ignore，697 filtered，2.79s，编译35.85s，总50.10s，exit0 | `d8f689d129c2ce82aaecba6c8347e258dba3d9240fede5ed61c384fca73c9806` | `4654037d55ec51371ed3bb40b94512cb71af37e651f8284e97df8b9aa50d80cf` |
| 联合native回归 | 32/32（含B4、A7、T01/RB/旧域，非重复计数），0 fail/ignore，669 filtered，22.32s，总30.07s，exit0 | `8d07b37ab88bc71695fc23e064049f10c7f210cdbdd2145be10df413ed1e8a45` | `89b450f8971c3439c8a01905a99e248a30cbcb2320ac177109222a2641db4c1b` |
| 默认清单 | 681 tests，T02/T01/RB均0，exit0 | `88b6e779c654fe93e7e162584d4fd76906994eb237e22e5e49394a279937b549` | `eba3a9b081caae6cef7e3e2c660f612c723a81f6ce1e380b824757ca12cbfbf7` |
| 默认旧域 | 5/5，0 fail/ignore，676 filtered，1.93s，exit0 | `aafecd381394b0a859fb55e3bcaec2dc7def2f30e6aa45440223702776d5e170` | `119bcee12bfb9e70189a62a5a1d0105978b3614f3ed09bcd82973c642c966100` |

RED 精确错误构成 E0599（缺 ConfirmedFixed/sport_review）、E0609（缺 projection/projection_digest）、E0425（缺 project_day）、E0433（缺 PersistedFitReview），没有依赖/链接/权限错误。首次原 marker Python -I 不能导入同目录 inventory，失败日志 SHA256 `04c85e3caa77ad4950e5a387d8f6a4acb0342cac3cac330a667ea4a4fd8cabb9` 保留；只改调用方式以明确冻结 docs/sport 局部路径，不变测试源码/断言。marker 6404 raw值通过、exit0，日志SHA `42f1707a3737be33e8d6dbb3a21a6578c56fdca4e1bcb3d03745b1266eca5904`；schema4/4、exit0，日志SHA `a2b198750a810053c4d6d72dca9402896a7eeb2db3ab68d2c8ddb3ea8466fb24`。

第一轮实测 AMD64 PE（已由最终候选替代，保留该轮实际观察）：
- 候选 108,846,592B SHA256 `b9c9fc55648a15f0f8bc62ea8b721954030ba56bd8e4db6b035637c2271df758`。
- 默认 108,430,336B SHA256 `b5512af09ef55f37955bf72cff63f2201b323088d2b42157ab2f96864c1a66a9`。

实际命令（独立同一 C target/cache/temp，产品 manifest 原样）：

```sh
cargo test --manifest-path MANIFEST --locked --offline --lib --features sport-workbench-candidate accounts::accounts_sport::tests::t02_b_ -- --test-threads=1
cargo test --manifest-path MANIFEST --locked --offline --lib --features sport-workbench-candidate -- --test-threads=2 activity:: sport_tests:: accounts::accounts_sport::tests::t02_ tests::account_and_member_boundaries tests::ia1_archive_is_not_deletion_and_old_sessions_cannot_resume tests::ia1_account_identity_and_concurrent_member_edits accounts::network::tests::captured_member_lease_is_frozen_and_never_refreshes_either_idle_clock accounts::network::tests::real_menu_renewal_member_switch_and_login_retire_every_prior_lease accounts::family_backup_tests::ia4_member_restore_rejects_unknown_layout_without_publishing accounts::family_backup_tests::family_snapshot_excludes_active_selected_member_without_partial_output
cargo test --manifest-path MANIFEST --locked --offline --lib -- --list
cargo test --manifest-path MANIFEST --locked --offline --lib -- --test-threads=2 activity:: sport_tests::
python -I -B -X utf8 -c "import runpy,sys; sys.path.insert(0, FROZEN_DOCS_SPORT); runpy.run_path(FROZEN_MARKER_TEST, run_name='__main__')"
python -I -B -X utf8 docs/sport/schema_test.py
```

## 独立审查与比较票安全收紧（2026-12-30）

独立复核指出：比较票逐项检查后可能在最终交付前失效，原先只复核选中票；腐坏比较票虽然拒绝却未立即释放。先追加两原生测试，不改原11条。缺接口真实编译RED后，仅接通test-only hook不修原比较逻辑，实际两组行为RED，随后最小修正：清理已知旧history、过期、损坏比较票，仅作用于Zeroizing暂存；记录选中及比较票原deadline、原同成员guard/完整stamp、当前比较集合；交付前重新核权限、实际原始bytes hash、票据/历史及原deadline未改，并在所有计算完成后比较最早原deadline。任何失效或集合变化拒绝结果，不假称无重复；不修改业务历史、原事实、同步权限、真实时钟或持久库。

最终库源码 `c6dd79c3ac693398708c1da3af421a3b23206de8` 20,864B，最终测试 `2e30531a7b2454ee37c2583af877f947e41db3ea` 20,224B。实证本机逐blob复核相对直接父5fad只改这两个 test-only 源码文件；原A7前10252B hash `040b14237fca183a41f4c1798bdf607535acf5f1`，原B4草案前17619B hash `233d3a97db60f3aead4b3d96c53df1a802362a8b`，两组追加从补充编译RED到最终GREEN的完整测试文件同一blob `2e30531...`。

- `t02_b_comparison_ticket_expiry_before_delivery_denies_and_cleans`：真实合成Vault、同member两张票，hook只将比较票的deadline置过期，不改选中票/真实授权/闲置时钟，无sleep；旧实现实际错误返回Ok（本应session.locked），新实现拒绝且清理，后续当前票可合法重评审。
- `t02_b_comparison_raw_corruption_denies_and_drops_only_bad_ticket`：错误raw实际旧实现拒绝但坏票仍保留，修补后拒绝并释放坏票，选中票仍能只读检查，数据库stamp不变。

| 最终门禁 | 实际结果 | stdout SHA256 | stderr SHA256 |
|---|---|---|---|
| 新两组编译RED | exit101，20.13s，唯一E0599缺sport_review_with_hook | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` | `3fc4d427a432680534823461def3d6fbfddfbe4f5036a947262a0951e8676514` |
| hook-only行为RED | 实际0/2、预期2项失败，1.90s，701 filtered，总30.06s，exit101 | `636570213c6408bf3f51013a88849db52e00e7f716d6aa7878cea0d5dc149501` | `ad7bde56f483aad23f235ce257d9023290c79039b8d95b227033fa8cbf9f5329` |
| 最终B全部GREEN | 6/6，0 fail/ignore，697 filtered，4.76s，编译14.36s，总30.07s，exit0 | `863ebbf7f6c2aa31914fd8794542a9fc29f0f46c5eaffc369569d454cf3a7207` | `eb755ba9aaab92cc670978c89cc41c3a09c20dcb5a2185f97cd2912dca685a60` |
| 最终联合回归 | 34/34（包含B6、A7及T01/RB/旧域；非重复相加），0 fail/ignore，669 filtered，23.51s，总30.07s，exit0 | `953b80442f92ab82328ef658a4380d51cc1a725c60fab70164932b19c742f550` | `4d578139de79d136e5f99fd8fd85cf93f2b6715c91e5463893001050d94cefc4` |
| 最终默认清单 | 681 tests，T02/T01/RB均0，exit0 | `88b6e779c654fe93e7e162584d4fd76906994eb237e22e5e49394a279937b549` | `119bcee12bfb9e70189a62a5a1d0105978b3614f3ed09bcd82973c642c966100` |
| 最终默认旧域 | 5/5，0 fail/ignore，676 filtered，1.77s，exit0 | `1959e944500a0818518b3446bde56a36e194c1c4d233b23520f19501bfa980ba` | `43fc634e346713b6aabf9b46965cc457d2394392fe51f11273d496d7f737b970` |

最终 marker6404原值、schema4/4均exit0，SHA分别 `42f1707a3737be33e8d6dbb3a21a6578c56fdca4e1bcb3d03745b1266eca5904` / `c18c01fac4b0755f46af0f47f3f909f2ef9a6fae57f67897c1946afc84cce4e2`。最终独立runner实际输出 `all scoped gates complete`，无stderr；上述各退出包重新逐日志hash核对。

最终实际Windows AMD64 PE候选 **108,883,456B SHA256 `2115186288cf4bfe03319114f2bfc446315260041a046f3979b58a7e09552c13`**；默认 **108,430,336B SHA256 `b5512af09ef55f37955bf72cff63f2201b323088d2b42157ab2f96864c1a66a9`** 与第一轮一致。补充两次RED命令沿上述原生candidate命令，仅过滤 `accounts::accounts_sport::tests::t02_b_comparison_`；最终GREEN和联合/default命令相同，保留失败日志不覆盖。

## 下一轮边界

本次四项真实 B1/B2检查为 `t02_b_explicit_offset_is_bound_to_actual_local_date_and_raw_fact`、`t02_b_projection_cross_midnight_uses_existing_minute_rounding`、`t02_b_staging_duplicate_conflict_and_different_bytes_are_not_commit_proof`、`t02_b_legacy_active_fold_and_half_open_projected_overlap`。联合旧TCX/授权/备份覆盖原域行为；仍需补运动review直接TCX attach/select/undo、第二连接修订、实际review交付前跨线程barrier、不同owner新review、明确不能表达的时区变化和毫秒/分钟冲突细化用例（见原RED草案），不能将上述通过当作全量T02或T03/T04完成。此候选只读 test-only，下一步正式存储/来源映射、实际跨树备份/回执/同步、Windows整合和真实硬件均另行门禁。未构建/启动日用程序、未执行全量CI、未触真实资料或知识库工作区。
