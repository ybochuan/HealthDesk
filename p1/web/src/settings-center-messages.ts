// Localized static UI copy. No names, records or account identifiers.
const settingsCenterMessages:Record<string,[string,string]>={
  settingsCenterSection_weather:["天气与环境", "Weather & environment"],
  settingsCenterSection_ai:["AI 与模型", "AI & models"],
  settingsCenterIntro_weather:["选择本机的公共城市和天气偏好，不读取成员档案。", "Choose public cities and weather preferences for this device. No member records are read."],
  settingsCenterIntro_ai:["管理本账户的模型服务。保存配置不授权发送任何数据。", "Manage model services for this account. Saving a service never authorizes sending data."],
  settingsCenterBlock_publicWeather:["本机天气偏好", "Device weather preferences"],
  settingsCenterBlock_modelConfig:["账户服务配置", "Account service configuration"],
  settingsCenterRow_weather_preferences:["公共城市与天气偏好", "Public cities and weather"],
  settingsCenterRow_ai_services:["模型服务与凭据", "Model services and credentials"],
  settingsCenterRow_privacy_p4Pause:["暂停 P4 联网", "Pause P4 networking"],
  p4LocalConfig:["本地配置", "Local configuration"],
  p4LiveWeatherNote:["这里只保存本机偏好。开发候选版可在天气工作台逐次确认后查询公共城市；不会自动联网、定位或发送预警。","Settings on this device do not fetch forecasts. In this development candidate, confirm each public-city request in the weather workbench. No automatic fetches, location or alerts."],
  p4LocationDraft:["城市建议已填入草稿，请手动保存本机设置。","City suggestion is in the draft. Save device settings manually."],
  p4LocationAlreadySelected:["已是当前保存的城市，无需更改。","This is the already saved city. No change needed."],
  p4LocationWeatherNote:["定位候选只在你确认单次定位时请求 Windows。保存本机偏好不会获取天气、自动定位或发送预警。","The location candidate requests Windows only when you confirm one attempt. Saving device preferences never fetches weather, starts location or sends alerts."],
  p4WeatherNote:["此候选版只保存偏好，不联网取天气、不请求系统定位、不发送预警。", "This candidate saves preferences only. It does not fetch weather, request OS location or send alerts."],
  p4PauseNote:["暂停只限制 P4 天气和模型联网，不影响程序更新、医学参考或手机采集。取消暂停不会授予联网权限。", "Pause applies only to P4 weather and model requests. It does not affect program updates, medical references or mobile ingestion. Resuming grants no permission."],
  p4WeatherEnabled:["启用天气偏好", "Enable weather preference"],
  p4City:["默认公共城市", "Default public city"],
  p4NoCity:["未选择", "None selected"],
  p4City_beijing:["北京", "Beijing"],
  p4City_shenzhen:["深圳", "Shenzhen"],
  p4Favorites:["收藏城市", "Favorite cities"],
  p4Frequency:["期望刷新频率", "Preferred refresh interval"],
  p4Refresh_manual:["仅手动", "Manual only"],
  p4Refresh_m30:["每 30 分钟", "Every 30 minutes"],
  p4Refresh_m60:["每小时", "Every hour"],
  p4Refresh_m120:["每 2 小时", "Every 2 hours"],
  p4Locate:["允许后续提示我授权自动定位", "Offer automatic location setup when available"],
  p4Alerts:["关注天气预警", "Interested in weather alerts"],
  p4SaveLocal:["保存配置", "Save configuration"],
  p4Discard:["撤销未保存的修改", "Discard unsaved changes"],
  p4Busy:["正在处理本机配置…", "Reading or saving local configuration…"],
  p4Saved:["本机已确认保存。", "Saved on this device."],
  p4Reconcile:["请重新读取当前配置再操作，不会自动重试提交。", "Reload the current configuration before editing. No change will be submitted again automatically."],
  p4AiNote:["配置保存在本机。保存不会自动联网、调用模型或发送健康数据。模型 ID 请按供应商或本机部署填写。", "Configuration stays on this device. Saving does not connect, call a model or send health data. Enter the model ID from your provider or local deployment."],
  p4ChooseService:["已保存服务", "Saved services"],
  p4NewService:["＋ 新建服务", "＋ New service"],
  p4Preset:["服务预设", "Service preset"],
  p4Protocol:["接口协议", "Protocol"],
  p4Proto_chatCompletions:["Chat Completions", "Chat Completions"],
  p4Proto_responses:["Responses", "Responses"],
  p4Proto_messages:["Messages", "Messages"],
  p4Auth:["凭据方式", "Authentication"],
  p4Auth_noKey:["不使用密钥", "No key"],
  p4Auth_bearer:["Bearer 密钥", "Bearer key"],
  p4Auth_anthropicKey:["Anthropic 密钥", "Anthropic key"],
  p4Region:["区域", "Region"],
  p4Region_beijing:["北京", "Beijing"],
  p4Region_singapore:["新加坡", "Singapore"],
  p4Region_tokyo:["东京", "Tokyo"],
  p4Region_frankfurt:["法兰克福", "Frankfurt"],
  p4Region_virginia:["弗吉尼亚", "Virginia"],
  p4Region_hongKong:["中国香港", "Hong Kong"],
  p4Workspace:["工作空间 ID", "Workspace ID"],
  p4Class:["目的地类型", "Destination type"],
  p4Class_publicHttps:["公网 HTTPS", "Public HTTPS"],
  p4Class_loopbackHttp:["本机回环 HTTP", "Loopback HTTP"],
  p4Class_loopbackHttps:["本机回环 HTTPS", "Loopback HTTPS"],
  p4Origin:["服务源地址（不含路径）", "Service origin (no path)"],
  p4Prefix:["路径前缀（可空）", "Path prefix (optional)"],
  p4Model:["准确的模型 ID", "Exact model ID"],
  p4ModelHint:["填写实际使用的模型 ID", "Enter your deployment’s model ID"],
  p4RevokeFirst:["修改绑定目标或删除服务前，须先明确撤销旧凭据。", "Revoke the old credential before editing the bound service or deleting it."],
  p4RouteHint:["回环地址不保证推理只在本机；聚合或自定义服务的实际下游未验证。", "A loopback address does not prove local inference. Downstream routing for aggregators and custom services has not been verified."],
  p4BoundTarget:["已保存目的地（未验证连接）", "Saved destination (connection untested)"],
  p4Cleanup:["凭据待清理，当前不可用。", "Credential cleanup is pending; key operations are limited."],
  p4NeedsRevoke:['旧凭据绑定待撤销，不能用于此服务。','Revoke the previous credential binding; it cannot be used with this service.'],
  p4KeyBound:["已绑定凭据 · 未测试", "Credential bound · untested"],
  p4KeyNone:["未绑定凭据", "No credential bound"],
  p4WinOnly:["此构建不提供系统凭据写入或撤销。", "System credential editing is unavailable in this build."],
  p4Key:["新的 API Key（不会回显）", "New API key (never displayed)"],
  p4StoreKey:["绑定到此目的地", "Bind to this destination"],
  p4ReplaceKey:["替换已绑定凭据", "Replace bound credential"],
  p4Revoke:["撤销凭据", "Revoke credential"],
  p4Delete:["移除服务配置", "Remove service configuration"],
  p4ConfirmDelete:["移除此服务配置？不会删除健康记录。", "Remove this service configuration? No health records will be deleted."],
  p4ConfirmRevoke:["撤销此服务的系统凭据绑定？如需恢复，须重新输入 Key。", "Revoke this service credential binding? You will need to enter the key again to rebind it."],
  p4Confirm:["确认", "Confirm"],
  p4Cancel:["取消", "Cancel"],
  p4InvalidKey:["Key 必须是 1–2560 个非空格可打印 ASCII 字符，请重新输入。", "Enter 1–2,560 printable ASCII characters without spaces."],
  p4HomeNote:["联网扩展 · 仅本地配置，业务尚未启用", "Connected extensions · configuration only; services not active"],
  p4HomeWeather:["配置天气", "Configure weather"],
  p4HomeAi:["配置模型服务", "Configure model services"],
  settingsCenterLockFixed:["15 分钟 · 固定", "15 minutes · fixed"],
  settingsCenterOsLockFixed:["原生强制", "Enforced natively"],
  settingsCenterPrivateFixed:["5 分钟只读", "5-minute read grant"],
  settingsCenterNetworkManual:["按功能显式操作", "Explicit per-feature actions"],
  settingsCenterNetworkProgram:["程序更新", "Program updates"],
  settingsCenterNetworkReference:["参考资料更新", "Reference library updates"],
  settingsCenterNetworkMobile:["手机采集候选", "Mobile ingestion candidate"],
  settingsCenterNetworkOcr:["OCR 识别", "OCR recognition"],
  settingsCenterNetworkUnknown:["状态未确认", "Status not confirmed"],
  settingsCenterNetworkConfigured:["来源已配置", "Source configured"],
  settingsCenterNetworkUnconfigured:["来源未配置", "Source not configured"],
  settingsCenterNetworkCandidate:["候选能力，不代表已连接", "Candidate capability, not connected"],
  settingsCenterNetworkUnavailable:["候选入口不可用", "Candidate entry unavailable"],
  settingsCenterNetworkOffline:["本地离线", "On-device offline"],
  settingsCenterNetworkHint:["这里只展示运行能力与本机状态，不是实时网络流量监控或统一联网开关；不会自动检查远端。", "Capability and local status only, not a live network monitor or master switch. No automatic remote check."],
  settingsCenterOcrCpuFixed:["CPU（固定）", "CPU (fixed)"],
  settingsCenterBackupReceiptWarning:["回执重新读取失败，当前显示的时间仅来自最近已确认结果。", "Receipt refresh failed. The displayed time is only the last confirmed result."],
  settingsCenterOsLockHint:["系统锁屏和休眠触发原生失效；唤醒不等于解锁，真机验收单列。", "OS lock and suspend invalidate native access. Wake is not unlock; physical-device QA is separate."],
  settingsCenterUpdateUnknownNote:["尚未取得原生版本与更新能力，不推定已启用。", "Native version and update capability unavailable; not assumed enabled."],
  settingsCenterReloadLocalVersion:["重新读取本机版本", "Reload local version"],
  settingsCenterLocalVersionHint:["仅读取本机程序信息，不检查远端版本。", "Reads local program information only; does not contact the update server."],
  settingsCenterStorageHint:["仅统计当前家庭的已知加密库和备份文件；不递归扫描、未包括日志、临时文件或其他账号。", "Known encrypted archive and backup files in this household only. Excludes logs, temporary files and other accounts."],
  settingsCenterStorageArchive:["档案数据库合计", "Archive database total"],
  settingsCenterBackup_member:["成员备份（家庭目录）", "Member backups (household folder)"],
  settingsCenterBackup_family:["家庭备份", "Household backups"],
  settingsCenterBackup_cabinet:["共享药箱备份", "Shared cabinet backups"],
  settingsCenterLatestFile:["最新文件修改时间", "Latest file modification"],
  settingsCenterNoCopyTime:["无可用时间", "No available time"],
  settingsCenterBackupKind:["备份类别", "Backup type"],
  settingsCenterBackupFile:["选择已存在的备份", "Choose existing backup"],
  settingsCenterNoBackups:["暂无可检查备份", "No backup to check"],
  settingsCenterBackupPassword:["独立备份口令", "Independent backup password"],
  settingsCenterVerifyHint:["只读检查所选备份，不恢复、不覆盖。成员备份检查数据库和密文完整性；家庭与药箱检查清单和内容摘要。私密原件独立解锁后的逐字节比对不在本次检查范围。", "Read-only verification; no restore or overwrite. Member backups check database and ciphertext integrity; household/cabinet check manifests and digests. Unlocked private-original byte comparison is not included."],
  settingsCenterVerifyNow:["开始检查", "Verify now"],
  settingsCenterVerifyMemberPass:["数据库及密文完整性检查通过；未执行恢复。", "Database and ciphertext integrity passed; no restore performed."],
  settingsCenterVerifyContainerPass:["备份清单与内容摘要检查通过；未执行恢复或私密解锁。", "Manifest and content digest checks passed; no restore or private unlock performed."],
  settingsCenterBackupReadFailed:["回执读取失败","Receipt unavailable"],
  settingsCenterBackupUnknown:["本次会话未确认", "Not confirmed in this session"],
  settingsCenterBackupScopeHint:["仅显示本次成员会话内实际成功的备份时间。历史家庭备份文件不能推断成员归属；在存储统计查看家庭目录。", "Only confirmed backup completion in this member session. Historic household backup files cannot be attributed to a member; see household storage."],
  settingsCenterCachePending:["暂未开放清理", "Cleanup not available"],
  settingsCenterCacheHint:["当前无已验收的安全临时缓存白名单；不会删除 OCR 模型、资料库、档案、原件或备份。", "No validated safe temporary-cache allowlist yet. OCR models, catalog, archives, originals and backups are never cleared here."],
  settingsCenterOcrUnknown:["尚未取得引擎状态", "Engine status unavailable"],
  settingsCenterOcrLoaded:["引擎已初始化", "Engine initialized"],
  settingsCenterOcrNotLoaded:["内置模型；引擎尚未初始化", "Embedded models; engine not initialized"],
  settingsCenterOcrHint:["固定内置测试图离线识别，不读取健康报告、不创建记录。CPU 模式固定，GPU 暂未开放。", "Offline recognition of a fixed built-in test image; no health reports or records. CPU is fixed; GPU not available."],
  settingsCenterOcrPass:["内置测试图识别通过", "Built-in test image recognized"],
  settingsCenterDiagHint:["显式检查当前已解锁成员数据库的完整性，读取原生版本、架构、WebView 运行时版本与 OCR 初始化状态。不读取任何记录值或私密模块，不等于真实系统 WebView2 和恢复验证。", "Explicitly check the unlocked database and read native version, architecture, WebView runtime version and OCR initialization. No record values or private-module details. Not a full WebView2 or restore test."],
  settingsCenterRunCheck:["运行本地自检", "Run local check"],
  settingsCenterDiagPass:["数据库完整性检查通过；以下为本次诊断快照。", "Database integrity check passed; this is the current diagnostic snapshot."],
  settingsCenterDiagExportHint:["仅下列五个字段写入本机 JSON，明文、不联网；状态变化须重新自检。", "Only these five fields are written to local plaintext JSON, never uploaded. Recheck if status changes."],
  settingsCenterDiagConfirm:["已确认导出上述脱敏内容", "Confirm export of this redacted content"],
  settingsCenterDiagExport:["导出诊断文件", "Export diagnostic file"],
  settingsCenterDiagSaved:["诊断文件已保存到本机专用目录。", "Diagnostic file saved to the dedicated local folder."],
  settingsCenterDiagFolder:["打开诊断目录", "Open diagnostic folder"],
  settingsCenterErrorSearch:["搜索规范错误码或说明", "Search error code or description"],
  settingsCenterNoticeDraft:["声明为待定稿（未生效），完整第三方许可清单待发布时确认。", "Draft statements (not in effect); complete third-party notices await release review."],
  settingsCenterPrivacyDraft:["草稿：健康档案本机加密保存，诊断不含健康内容。导出由本人明确确认。", "Draft: health archives are encrypted locally; diagnostics exclude health content. Exports require explicit confirmation."],
  settingsCenterTermsDraft:["草稿：供个人记录、整理和查阅；正式条款及生效日期待确认。", "Draft: for personal recording, organization and reference. Formal terms and effective date pending."],
  settingsCenterMedicalDraft:["草稿：仅提供记录与参考，不作为诊断、处方、用药或治疗建议。", "Draft: recording and reference only, not diagnosis, prescriptions, medication or treatment advice."],
  settingsCenterKnownNotices:["已核实品牌字体 Kaushan Script（SIL OFL 1.1）及 Lucide 图标（许可证随项目源资产保留）；完整分发依赖许可仍待定稿。", "Verified brand font Kaushan Script (SIL OFL 1.1) and Lucide icons (license retained in source assets); full distribution notices remain pending."],
  settingsCenterCopyCode:["复制错误码与追踪号", "Copy code and trace"],
  settingsCenterCopyErrorOnly:["复制错误码", "Copy error code"],
  settingsCenterCopyFailed:["未能复制。请选中上方错误码手动复制。", "Couldn’t copy. Select and copy the code above."],
  settingsCenterNoErrorResults:["没有匹配的错误码。请换个关键词。", "No matching error codes. Try another keyword."],
  settingsCenterCopied:["已复制", "Copied"],
  settingsCenterMemoryHint:['仅跨启动记忆正常工作台位置、尺寸和缩放；登录窗保持原方案，屏幕变化自动裁正。','Remember only normal workspace position, size and scale across launches. Login geometry stays fixed; detached displays are clamped.'],
  settingsCenterMemoryError:['窗口记忆未确认保存，恢复时使用有效范围。','Window memory not confirmed; restoration uses valid bounds.'],
  settingsCenterCloseAuto:['自动（有提醒时进托盘）','Automatic (tray when reminders enabled)'],
  settingsCenterCloseTray:['始终进入托盘','Always close to tray'],
  settingsCenterCloseHint:['后台提醒不会被关窗终止。进入托盘始终先锁定；托盘菜单可明确退出。','Closing never stops active reminders. Hiding locks first; explicitly quit from the tray.'],
  settingsCenterCloseError:['关窗偏好未确认，请重新读取。','Close preference not confirmed. Reload to check.'],
  settingsCenterAutostartPending:['待安装/卸载清理与 Windows 验收','Pending install/uninstall and Windows validation'],
  settingsCenterNavHint:['总览始终可见。隐藏只影响导航，搜索、窄窗查看全部及恢复默认仍能进入。保存仅影响当前成员。','Overview is always visible. Hidden pages remain accessible via search, compact Show all, or reset. Save affects only the current member.'],
  settingsCenterNavUp:['向上移动 {name}','Move {name} up'],
  settingsCenterNavDown:['向下移动 {name}','Move {name} down'],
  settingsCenterNavReset:['恢复默认顺序与显隐','Restore default navigation'],
  settingsCenterNavAll:['查看全部（含隐藏）','Show all (including hidden)'],
  settingsCenterNavConfigured:['仅显示自定义导航','Show configured navigation'],
  settingsCenterStandard:['标准','Standard'],
  settingsCenterCompact:['紧凑','Compact'],
  settingsCenterReduce:['减少动效','Reduce motion'],
  settingsCenterDeviceSaveError:['本机偏好保存未确认，界面保持原设置。','Preference save unconfirmed. Previous display retained.'],
  settingsCenterPrefUnavailable:['成员偏好未读取，暂不可保存','Member preferences unavailable'],
  settingsCenterPrefUnconfirmed:['成员偏好保存未确认，已尝试重新读取。请核对后重试。','Preference save unconfirmed. Review after refresh, then retry.'],
  settingsCenterResetDevice:['恢复本机显示默认','Reset device display preferences'],
  settingsCenterResetMember:['恢复成员首页默认','Reset member overview'],
  settingsCenterConfirmReset:['确认恢复默认','Confirm reset'],
  settingsCenterResetDeviceHint:['恢复标准布局、100% 字号、系统动效和总览启动页；不改主题、语言或健康数据。','Reset density, 100% text, system motion and overview startup; keep theme, language and records.'],
  settingsCenterResetMemberHint:['仅恢复当前成员趋势首页和默认四张卡；保留人体可见性、关联、提醒与健康记录。','Reset only this member’s trend overview and four default cards; keep body visibility, links, reminders and records.'],
  settingsCenterGoFamily:['前往家庭管理','Go to family management'],
  settingsCenterOpenExport:['打开授权导出','Open authorized export'],
  settingsCenterReferenceVersion:['资料库版本 {version}','Catalog version {version}'],
  settingsCenterReferenceBelow:['下方统一管理','Manage below'],
  settingsCenterSeparateAuth:['需独立授权','Separate authorization required'],
  settingsCenterNoAttempt:['暂无可用更新记录','No available update history'],
  settingsCenterFinishEdit:['正在保存或编辑，请先完成或取消。','Finish or cancel the edit before navigating.'],
  settingsCenterLoading:['尚未读取设置','Settings not loaded'],
  settingsCenterNotRequired:['无需操作','Not needed'],
  "settingsCenterTitle": [
    "设置中心",
    "Settings"
  ],
  "settingsCenterBack": [
    "返回工作台",
    "Back to workspace"
  ],
  "settingsCenterSearch": [
    "搜索设置",
    "Search settings"
  ],
  "settingsCenterSearchResults": [
    "搜索结果",
    "Search results"
  ],
  "settingsCenterNoResults": [
    "没有匹配的设置",
    "No matching settings"
  ],
  "settingsCenterClear": [
    "清除搜索",
    "Clear search"
  ],
  "settingsCenterCategory": [
    "设置分类",
    "Settings category"
  ],
  "settingsCenterSettingsNav": [
    "设置导航",
    "Settings navigation"
  ],
  "settingsCenterNeedFamily": [
    "到家庭管理后操作",
    "Open household management first"
  ],
  "settingsCenterSignOut": [
    "退出登录后操作",
    "Sign out first"
  ],
  "settingsCenterPending": [
    "待接入",
    "Not connected"
  ],
  "settingsCenterReadOnly": [
    "只读状态",
    "Read-only status"
  ],
  "settingsCenterReserved": [
    "暂未开放",
    "Not available"
  ],
  "settingsCenterOpen": [
    "打开",
    "Open"
  ],
  "settingsCenterNotConnected": [
    "功能尚未接入设置中心，保留原有入口。",
    "Not connected to Settings yet. Existing entry remains available."
  ],
  "settingsCenterScope_local": [
    "本机通用",
    "This device"
  ],
  "settingsCenterScope_account": [
    "全家共用",
    "Household"
  ],
  "settingsCenterScope_member": [
    "仅当前成员",
    "Current member"
  ],
  "settingsCenterScope_private": [
    "独立授权",
    "Separate grant"
  ],
  "settingsCenterGroup_application": [
    "应用",
    "Application"
  ],
  "settingsCenterGroup_account": [
    "账户与安全",
    "Account & security"
  ],
  "settingsCenterGroup_data": [
    "数据与连接",
    "Data & connections"
  ],
  "settingsCenterGroup_support": [
    "更新与支持",
    "Updates & support"
  ],
  "settingsCenterIntro_general": [
    "管理语言、启动与桌面运行方式。",
    "Manage language, launch and desktop behaviour."
  ],
  "settingsCenterIntro_appearance": [
    "自定义工作台的外观、密度与展示。",
    "Customize workspace appearance, density and layout."
  ],
  "settingsCenterIntro_family": [
    "管理本机账户与家庭成员。",
    "Manage the local account and household members."
  ],
  "settingsCenterIntro_privacy": [
    "维护权限及安全策略。",
    "Review access and security policies."
  ],
  "settingsCenterIntro_notifications": [
    "按当前成员管理提醒。",
    "Manage reminders for the current member."
  ],
  "settingsCenterIntro_data": [
    "按权限范围管理备份和恢复。",
    "Manage backups and recovery by scope."
  ],
  "settingsCenterIntro_devices": [
    "管理导入、设备及离线识别。",
    "Manage imports, devices and offline recognition."
  ],
  "settingsCenterIntro_reference": [
    "查阅独立的离线医学资料库。",
    "Browse the independent offline medical library."
  ],
  "settingsCenterIntro_update": [
    "管理程序版本及受信更新状态。",
    "Review application version and trusted update status."
  ],
  "settingsCenterIntro_about": [
    "查看产品、声明和诊断信息。",
    "Review product, declarations and diagnostics."
  ],
  "settingsCenterSection_general": [
    "常规",
    "General"
  ],
  "settingsCenterSection_appearance": [
    "外观与布局",
    "Appearance & layout"
  ],
  "settingsCenterSection_family": [
    "账户与家庭",
    "Account & family"
  ],
  "settingsCenterSection_privacy": [
    "安全与隐私",
    "Security & privacy"
  ],
  "settingsCenterSection_notifications": [
    "通知与提醒",
    "Notifications & reminders"
  ],
  "settingsCenterSection_data": [
    "数据与备份",
    "Data & backup"
  ],
  "settingsCenterSection_devices": [
    "设备与导入",
    "Devices & imports"
  ],
  "settingsCenterSection_reference": [
    "医学参考",
    "Medical reference"
  ],
  "settingsCenterSection_update": [
    "程序更新",
    "Program updates"
  ],
  "settingsCenterSection_about": [
    "关于与诊断",
    "About & diagnostics"
  ],
  "settingsCenterRow_general_language": [
    "界面语言",
    "Display language"
  ],
  "settingsCenterRow_general_startPage": [
    "默认启动页",
    "Default landing page"
  ],
  "settingsCenterRow_general_restoreWindow": [
    "记住窗口大小",
    "Remember workspace size"
  ],
  "settingsCenterRow_general_autoStart": [
    "开机自启动",
    "Start with Windows"
  ],
  "settingsCenterRow_general_closeBehavior": [
    "关闭窗口行为",
    "Window close behaviour"
  ],
  "settingsCenterRow_appearance_theme": [
    "颜色模式",
    "Color mode"
  ],
  "settingsCenterRow_appearance_density": [
    "界面密度",
    "Layout density"
  ],
  "settingsCenterRow_appearance_textScale": [
    "字号",
    "Text scale"
  ],
  "settingsCenterRow_appearance_reducedMotion": [
    "减少动效",
    "Reduce motion"
  ],
  "settingsCenterRow_appearance_memberView": [
    "默认总览",
    "Default overview"
  ],
  "settingsCenterRow_appearance_memberCards": [
    "首页指标卡片",
    "Dashboard cards"
  ],
  "settingsCenterRow_appearance_bodyVisible": [
    "人体总览显示",
    "Body overview visibility"
  ],
  "settingsCenterRow_appearance_navOrder": [
    "导航排序与显隐",
    "Navigation customization"
  ],
  "settingsCenterRow_family_accountInfo": [
    "账户信息",
    "Account information"
  ],
  "settingsCenterRow_family_password": [
    "修改账户密码",
    "Change account password"
  ],
  "settingsCenterRow_family_members": [
    "成员管理",
    "Manage members"
  ],
  "settingsCenterRow_family_cabinet": [
    "共享药箱管理",
    "Shared medicine cabinet"
  ],
  "settingsCenterRow_privacy_autoLock": [
    "自动锁定策略",
    "Automatic lock policy"
  ],
  "settingsCenterRow_privacy_osLock": [
    "锁屏、休眠与托盘",
    "Lock, sleep and tray"
  ],
  "settingsCenterRow_privacy_privatePolicy": [
    "独立私密权限说明",
    "Separate private authorization"
  ],
  "settingsCenterRow_privacy_privateCredentials": [
    "私密凭据管理",
    "Private credential management"
  ],
  "settingsCenterRow_privacy_networkOverview": [
    "网络权限状态",
    "Network permissions overview"
  ],
  "settingsCenterRow_notifications_master": [
    "启用提醒",
    "Enable reminders"
  ],
  "settingsCenterRow_notifications_inAppOnly": [
    "仅应用内提醒",
    "In-app only"
  ],
  "settingsCenterRow_notifications_follow": [
    "复查提醒",
    "Follow-up reminders"
  ],
  "settingsCenterRow_notifications_followTime": [
    "复查时刻",
    "Follow-up time"
  ],
  "settingsCenterRow_notifications_routine": [
    "作息提醒",
    "Routine reminders"
  ],
  "settingsCenterRow_notifications_routineMode": [
    "作息提醒范围",
    "Routine timing"
  ],
  "settingsCenterRow_notifications_doseRules": [
    "用药规则",
    "Medication reminder rules"
  ],
  "settingsCenterRow_notifications_preview": [
    "试发通知",
    "Test notification"
  ],
  "settingsCenterRow_notifications_retry": [
    "调度状态与重试",
    "Scheduling state and retry"
  ],
  "settingsCenterRow_data_memberBackup": [
    "当前成员备份",
    "Member backup"
  ],
  "settingsCenterRow_data_memberExport": [
    "导出当前成员",
    "Export member"
  ],
  "settingsCenterRow_data_familyBackup": [
    "家庭备份",
    "Household backup"
  ],
  "settingsCenterRow_data_cabinetBackup": [
    "共享药箱备份",
    "Cabinet backup"
  ],
  "settingsCenterRow_data_recovery": [
    "管理备份与恢复",
    "Manage and restore copies"
  ],
  "settingsCenterRow_data_storage": [
    "存储统计",
    "Storage usage"
  ],
  "settingsCenterRow_data_lastBackup": [
    "最近备份",
    "Last backup"
  ],
  "settingsCenterRow_data_verifyBackup": [
    "检查备份完整性",
    "Verify backup"
  ],
  "settingsCenterRow_data_clearCache": [
    "清理临时缓存",
    "Clear temporary cache"
  ],
  "settingsCenterRow_devices_offlineImport": [
    "离线多人导入",
    "Offline multi-member import"
  ],
  "settingsCenterRow_devices_receipts": [
    "外部来源记录",
    "External import receipts"
  ],
  "settingsCenterRow_devices_bindings": [
    "手机设备管理",
    "Mobile bindings"
  ],
  "settingsCenterRow_devices_ocrStatus": [
    "OCR 引擎及模型状态",
    "OCR engine status"
  ],
  "settingsCenterRow_devices_ocrAccel": [
    "OCR 加速策略",
    "OCR acceleration"
  ],
  "settingsCenterRow_devices_ocrTest": [
    "OCR 自检",
    "OCR self-test"
  ],
  "settingsCenterRow_reference_browse": [
    "查阅医学参考",
    "Browse medical references"
  ],
  "settingsCenterRow_reference_status": [
    "参考库版本",
    "Reference library version"
  ],
  "settingsCenterRow_reference_check": [
    "参考更新",
    "Check reference updates"
  ],
  "settingsCenterRow_reference_install": [
    "安装参考库",
    "Install reference update"
  ],
  "settingsCenterRow_reference_rollback": [
    "回滚参考库",
    "Roll back reference library"
  ],
  "settingsCenterRow_update_version": [
    "程序版本",
    "Program version"
  ],
  "settingsCenterRow_update_check": [
    "检查程序更新",
    "Check program updates"
  ],
  "settingsCenterRow_update_download": [
    "下载更新",
    "Download update"
  ],
  "settingsCenterRow_update_install": [
    "安装并重启",
    "Install and restart"
  ],
  "settingsCenterRow_update_lastAttempt": [
    "上次更新结果",
    "Last update attempt"
  ],
  "settingsCenterRow_update_channel": [
    "更新渠道与频率",
    "Update channel & frequency"
  ],
  "settingsCenterRow_about_identity": [
    "产品信息及构建",
    "Product and build information"
  ],
  "settingsCenterRow_about_project": [
    "项目主页",
    "Project home"
  ],
  "settingsCenterRow_about_privacy": [
    "隐私声明",
    "Privacy statement"
  ],
  "settingsCenterRow_about_terms": [
    "用户协议及许可",
    "Terms and license"
  ],
  "settingsCenterRow_about_medical": [
    "医疗免责声明",
    "Medical disclaimer"
  ],
  "settingsCenterRow_about_notices": [
    "第三方许可及致谢",
    "Third-party notices"
  ],
  "settingsCenterRow_about_selfTest": [
    "环境自检",
    "Environment self-test"
  ],
  "settingsCenterRow_about_errors": [
    "错误码帮助",
    "Error code help"
  ],
  "settingsCenterRow_about_diagnostics": [
    "脱敏诊断包",
    "Redacted diagnostics"
  ]
}
Object.assign(settingsCenterMessages,{
  "settingsCenterBlock_basic": [
    "基础设置",
    "Basics"
  ],
  "settingsCenterBlock_window": [
    "窗口与后台",
    "Window & background"
  ],
  "settingsCenterBlock_theme": [
    "主题",
    "Theme"
  ],
  "settingsCenterBlock_display": [
    "显示与交互",
    "Display & interaction"
  ],
  "settingsCenterBlock_workspace": [
    "工作台个性化",
    "Workspace personalization"
  ],
  "settingsCenterBlock_account": [
    "账户",
    "Account"
  ],
  "settingsCenterBlock_household": [
    "家庭成员与共享",
    "Household members & sharing"
  ],
  "settingsCenterBlock_lock": [
    "锁定与授权",
    "Lock & authorization"
  ],
  "settingsCenterBlock_private": [
    "独立私密保护",
    "Separate private access"
  ],
  "settingsCenterBlock_network": [
    "网络与隐私",
    "Network & privacy"
  ],
  "settingsCenterBlock_delivery": [
    "通知方式",
    "Notification delivery"
  ],
  "settingsCenterBlock_reminders": [
    "提醒类别",
    "Reminder categories"
  ],
  "settingsCenterBlock_reminderStatus": [
    "测试与状态",
    "Test & status"
  ],
  "settingsCenterBlock_memberData": [
    "成员数据",
    "Member data"
  ],
  "settingsCenterBlock_familyData": [
    "家庭数据",
    "Household data"
  ],
  "settingsCenterBlock_storage": [
    "存储维护",
    "Storage maintenance"
  ],
  "settingsCenterBlock_importing": [
    "外部来源",
    "External sources"
  ],
  "settingsCenterBlock_ocr": [
    "离线 OCR",
    "Offline OCR"
  ],
  "settingsCenterBlock_referenceInfo": [
    "参考库信息",
    "Reference library"
  ],
  "settingsCenterBlock_referenceUpdate": [
    "资料库更新",
    "Library updates"
  ],
  "settingsCenterBlock_programInfo": [
    "更新信息",
    "Update information"
  ],
  "settingsCenterBlock_programActions": [
    "升级流程",
    "Upgrade flow"
  ],
  "settingsCenterBlock_identity": [
    "产品信息",
    "Product information"
  ],
  "settingsCenterBlock_notice": [
    "声明与许可",
    "Declarations & licenses"
  ],
  "settingsCenterBlock_diagnostics": [
    "诊断支持",
    "Diagnostics"
  ],
  "settingsCenterDetails_general_language": [
    "仅改变界面语言，保留医疗原文。",
    "Changes interface language, not original medical records."
  ],
  "settingsCenterDetails_general_closeBehavior": [
    "保留原生关闭、锁定与后台提醒规则。",
    "Preserves native close, lock and background reminder rules."
  ],
  "settingsCenterDetails_appearance_theme": [
    "浅色、深色或跟随系统。",
    "Light, dark, or follow system."
  ],
  "settingsCenterDetails_appearance_density": [
    "紧凑设置行自适应内容，不裁切文本。",
    "Compact rows adapt to content without clipping text."
  ],
  "settingsCenterDetails_appearance_bodyVisible": [
    "仅控制显示，不改变健康记录和已有部位关联。",
    "Presentation only; preserves records and existing body links."
  ],
  "settingsCenterDetails_family_password": [
    "在家庭管理中验证当前密码后修改。",
    "Change after verifying the current password in household management."
  ],
  "settingsCenterDetails_family_cabinet": [
    "账户级共享库存，与成员档案分离。",
    "Household inventory, separate from member records."
  ],
  "settingsCenterDetails_privacy_autoLock": [
    "原生强制自动锁定策略，不可关闭。",
    "Native automatic lock policy; cannot be disabled."
  ],
  "settingsCenterDetails_privacy_privatePolicy": [
    "独立验证，固定五分钟只读授权。",
    "Separate verification with a fixed five-minute read grant."
  ],
  "settingsCenterDetails_notifications_master": [
    "总开关控制当前成员的提醒调度。",
    "Master switch controls scheduling for the current member."
  ],
  "settingsCenterDetails_notifications_inAppOnly": [
    "锁屏通知使用中性文案，不透露健康数据。",
    "Lock-screen notifications use neutral text, never health content."
  ],
  "settingsCenterDetails_notifications_doseRules": [
    "不自动推定已服药或扣减库存。",
    "Never records doses taken or deducts stock automatically."
  ],
  "settingsCenterDetails_data_familyBackup": [
    "明确选中成员，家庭药箱只保存一份。",
    "Explicitly selected members; one shared cabinet."
  ],
  "settingsCenterDetails_data_clearCache": [
    "仅清理允许列表中的临时缓存，不触碰档案和备份。",
    "Allowlisted temporary files only; never archives or backups."
  ],
  "settingsCenterDetails_devices_offlineImport": [
    "按来源组审核成员归属，不以姓名推断。",
    "Review member mapping per source group; no name inference."
  ],
  "settingsCenterDetails_devices_ocrTest": [
    "使用合成图片自检，不读取真实原件。",
    "Synthetic image only; no medical originals."
  ],
  "settingsCenterDetails_reference_status": [
    "独立公开资料库，不修改个人报告。",
    "Independent public library; never alters personal reports."
  ],
  "settingsCenterDetails_update_version": [
    "当前版本及能力状态以原生为准。",
    "Version and capability come from native runtime."
  ],
  "settingsCenterDetails_update_channel": [
    "默认手动；正式渠道未启用前不联网。",
    "Manual by default; no networking until channel is enabled."
  ],
  "settingsCenterDetails_update_install": [
    "需完全退出账户并通过签名校验。",
    "Requires sign-out and signature verification."
  ],
  "settingsCenterDetails_about_medical": [
    "仅记录、整理与参考，不替代专业医疗。",
    "Recording and reference only; not a substitute for medical care."
  ],
  "settingsCenterDetails_about_diagnostics": [
    "预览脱敏清单，不收集凭据和健康数据。",
    "Preview redacted manifest; no credentials or health data."
  ]
})
Object.assign(settingsCenterMessages,{
 settingsCenterThemePreview:['主题预览（只读）','Theme preview (read-only)'],
 settingsCenterTheme_system:['跟随系统','System'],
 settingsCenterTheme_light:['浅色','Light'],
 settingsCenterTheme_dark:['深色','Dark'],
 settingsCenterSelected:['当前选择','Current selection'],
 settingsCenterUpdateDisabled:['更新未启用','Updates disabled'],
 settingsCenterUpdateEnabled:['更新候选已启用','Update candidate enabled'],
 settingsCenterUpdateDisabledNote:['普通版本不联网检查更新；正式签名升级待验收。','The normal build does not check online; signed upgrade QA is pending.'],
 settingsCenterUpdateSignOutNote:['请退出账户后使用原程序更新入口。','Sign out of the account before using the existing updater.'],
 settingsCenterUpdateReadyNote:['在既有更新入口显式检查、下载并确认安装。','Use the existing updater to check, download and explicitly confirm installation.'],
 settingsCenterCurrentVersion:['当前版本','Current version'],
 settingsCenterVersionUnavailable:['版本信息待接入','Version information not connected'],
})
export default settingsCenterMessages
