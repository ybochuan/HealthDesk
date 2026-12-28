# HealthDesk 远端旧分支清理记录（2026-12-28）

用户明确确认仅删除 74 个经精确祖先关系证明完全包含于 main 的旧分支。清理前 139，清理后 65；本次清理后的时点 main 60c81e0c5292b1539a0c7206244ca6dab2437584，其他保留分支的 SHA 全部未变，未误删。当前候选开发另建分支不属于本次清理。

分支名删除不影响其已进入 main 的提交历史；如需复查使用下列 SHA。保留所有未能证明完全包含的分支、P5/D6/诊断/主线及本地工作区。

| 已删除分支 | 原 SHA |
|---|---|
| ci/ia1-account-member-20261222 | 3f791261c7696edbec9783fe2c8d7a7b808cd4af |
| ci/ia2-access-lifecycle-20261222 | 01a8f963592aad73aad5e8c8a867d50b2f2e297b |
| ci/ia3a-shared-cabinet-20261222 | a3693867e1729ff073aad4aece19f5e43d11d077 |
| ci/ia4-family-backup-private-20261222 | 4fee814ce0367322434f579e624c8e7e3656a811 |
| ci/ia5-windows-verification-20261222 | 6cfa72fe0ad5999778e1cf7654aad0cb31ccf129 |
| ci/ia6-windows-verification-20261222 | 0fc3cf62fb5cc06a16b60183fd30dbad2cc98e8a |
| ci/ia-integration-repair-windows-20261222 | 71b0e42bc713345935a73b5190999ac3e975e166 |
| ci/main-regression-20261225 | 468e5ce3dd225aebf46d1c3d7dc93728a2cd9ce4 |
| codex/b2-private-events | 2e31a30e2f0e4d64389c41bf8fd0efd716f1890e |
| docs/healthdesk-apache-license-20261226 | f2d6f74c07b6ec911a7dd361c4791a90cd81181d |
| docs/ordinary-export-provenance-wa27-20261226 | 2e2406626b9cb86d489a8f279396a0e015507fef |
| docs/q1-q8-desktop-quality-plan-20261226 | d7fed84347ad2bd07762ba862093d67365761f76 |
| docs/q8-media-evidence-20261226 | ea7b2c711b7a74d45c7b5b5e76887ed96f4a8847 |
| docs/weather-broker-transport-s4-20261226 | cacece19c51d36f30b61511234870de4dd89f209 |
| docs/weather-service-account-20261226 | 9854057874e4cc86f994a37ffc88f8069468fb50 |
| docs/weather-w12-transfer-review-20261226 | 1cd42b9849488c9a17abb1dfcff5e6c86b6c56c1 |
| feat/d4-pdf-ocr-closeout | 0e35329f9785986801d3eb223f0289fcb2be5452 |
| feat/d5-seven-day-regression | 970f8e6f8de4d360dc836e4378c3e0ed8900bb90 |
| feat/final-desktop-20261226 | 483f570e16ac04911878ad8df4dabae995f16d30 |
| feat/ia1-account-member | 8396f2a64d683863dbfb691ec783444cdc05e572 |
| feat/ia2-access-lifecycle | f0df8df4af1c5f0c367eb794f9038ddc23342010 |
| feat/ia3a-shared-cabinet | 87bab6233cf3ebf2f519bf1824b4b42cd841cca3 |
| feat/ia4-family-backup-private | 08fde850b04a9ba118fcc28f8067667b53e8194d |
| feat/ia5-r2-multi-member-ingest | c6c62320ba6f7d57bb7d45180824cc1dc1bacd5d |
| feat/ia6-r3-device-pairing | 8dbde58cdb5ed3013c89f828dc8e2fee80d32e4a |
| feat/mobile-ingest-contract-r0 | b074069058bb9dbfdf2f878cc9453ef1eb6dd90e |
| feat/mobile-ingest-offline-r1 | cba38dd18c18014f9dcaaa8669abeb2bc8d1b1a3 |
| feat/mobile-ingest-session-r1 | 8050f70d606bab7034304b414d7d17ff083c485d |
| feat/offline-medical-reference | 977490a3439d07a9d5fffa30f8f0e4a1a36a8d4c |
| feat/ordinary-export-provenance-ov1-20261226 | 2e29b09e8cd2900187a80571eeec37bfe6b34db5 |
| feat/ordinary-export-provenance-ov2-20261226 | 71b58966ed2aaca93f841468b40a0bef91127ad9 |
| feat/ordinary-export-provenance-ov3-20261226 | 2b9793aae01a0785e0d6c1020daa07070c576c14 |
| feat/p4-e2-completion-20261225 | 6dfa8b1ee35af13bb7fa78c90841aeb1d5cca340 |
| feat/p4-e4-closeout-20261225 | 2f7b69f9397860afa9a58d940444614990fb9e17 |
| feat/p4-foundation | 9b65675d35d2069d2d4d3a2ab0d894051d89f83c |
| feat/q8-build-provenance-20261226 | 49f7784109a565b37606f7d262af40fcb2d19467 |
| feat/q8-provenance-dot-20261226 | 7b2473810ca084b9dd5c4c396cd708ebbe2cd07f |
| feat/qb-desktop-quality-20261226 | 9a9bbce6f84ed28946d5d5086bd1787faf70ab97 |
| feat/settings-center | 262ea6a908c987ac5b8153bf00b142f18301561b |
| feat/settings-center-closure | 795493c2a196a5233cd1a9746b46c422ec98ab32 |
| feat/w12-environment-history-20261225 | cbd20e0a0c79523c67a90770833bb554dd28374a |
| feat/weather-broker-delivery-s4a3-20261226 | b4b27809c103242f65730d6503a4f49563b8a93a |
| feat/weather-broker-policy-s4c-20261226 | 2f66aaf2e685137998e66f51c0e67ea0abb02272 |
| feat/weather-broker-s0a-20261226 | 4ebf04ef1bc5b01f6fc51a0a7f0eaa073b36cac4 |
| feat/weather-broker-transport-s4a-20261226 | 9201403fb23a1c30d086e5f7cccfb10b50675b8e |
| feat/weather-broker-transport-s4b-20261226 | 761f01548be48ce10112edd57c3855d1329f987b |
| feat/weather-client-contract-s0b-20261226 | 405aebf439978245ce3a2acee0c079d6ce9e3f28 |
| feat/weather-final-20261226 | 2b080c9726102e0aed2aecac1d66635440e5cbf3 |
| feat/weather-legacy-migration-s2-20261226 | 8454bd66e055015d46077fcd7cbb48aa68d4ecc1 |
| feat/weather-native-owner-s1-20261226 | 022482e10e11f1ec299744d607f5c362a9d3ef41 |
| feat/weather-native-runtime-s1-20261226 | e04d9e5e490633da5fc6fca75f4cb86f6646a289 |
| feat/weather-policy-fixtures-s0c-20261226 | 47bee0a853de40c659a4610ed33b38bf1cd63d91 |
| feat/weather-settings-route-s2-20261226 | 9ffb91d520daca33af56146f697a0718191c7a9e |
| feat/weather-settings-s1-20261226 | 0febf15b210212284df20c7aae3829c0ecc26d68 |
| feat/weather-shared-service-s0-integration-20261226 | b3cf93d05e51d4984551be055fb2189643912bcd |
| feat/weather-shared-service-s1-integration-20261226 | 5db3d8099ab38c18af92b6d8117c7b66d3d7ca88 |
| feat/weather-shared-service-s2-integration-20261226 | 64ec379dda27cb5cc1e1293fa96adf23a05dc9ea |
| feat/weather-w12-integrity-s3-20261226 | 79b6f1a9ae15998bc8338dd2b1ba36f7dd4951da |
| feat/weather-w12-scope-copy-s3b3-20261226 | 6af12df49ca8131f492c0dc7b2998056580c4a0e |
| feat/weather-w12-scope-s3b-20261226 | 2a2cde7d0695dcab0698a577e32d23e629de8f78 |
| feat/weather-w12-scope-v2-s3b2-20261226 | f66c167e38cdc6359afa9cb4ba59e23088c469b5 |
| feat/window-chrome-v33 | d40c7235ff07a22784bb018e85e90c777f54783d |
| fix/ia1-ia6-integration-audit | a4a6f014b53bb10d4026af79adef752add6e4457 |
| fix/ia-second-round-audit | 9a865e1054ba8e51ca1297b3e9d0842ce4769ce1 |
| fix/login-reference-search | 0c597a785e0afc3544d0d3fda3ec9edba2b9d1d9 |
| fix/mobile-ingest-r01-final-audit | 6772306c58ae4c8812d365b629442e9e253dce8f |
| fix/ocr-sampling-date-20261224 | e177689324dbda03ebe311f5063deef194332f19 |
| fix/weather-wire-c-boundaries-20261226 | 7438e5a830e2003bda27cc892fb5fbf413c6a27f |
| integrate/audit-followup-20261222 | 3a603ae5fcbf56413272060bc112689e0b87a656 |
| integrate/d4-d5-after-updater | 123b25f6e57a3892db8907c7ee9e22855c281fca |
| integrate/offline-medical-reference-20261221 | 507c6d6d9c3c3a12581666a43ce737a2074c72db |
| integrate/r01-audit-fixes-20261221 | 81e777b6ebfe53b658da6447e69a17d57bbd6e5d |
| integrate/windows-app-update-20261222 | cf6711912dcdfb7d32dc87dad32adb11f350acda |
| integration/settings-ocr-20261224 | 681f409863a35a846f11f4d5a441807424e73271 |
