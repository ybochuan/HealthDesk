# Q8 离线分发介质身份专项取证（2026-12-26 核验轮）

> **审阅候选、未批准放行。** 本文独立于产品实现，基线为 `20cb7affa08576a91f1671bc4f80bceb50e4f03e`。保持 `p1/stable-offline-media-lock.json` 中 WebView2、ORT 两项 `not-verified`，不启用默认独立封包入口，不合主线，不覆盖日用版，不改变现有配置。

## 1. WebView2：独立公开分发目录发现精确的本机介质匹配

### 1.1 实际本机只读证据（由主验收者提供）

| 项目 | 已观察事实 |
|---|---|
| 当前候选来源 | 仓库忽略路径 `.p0/webview.exe`，只读观察，未移动/覆盖 |
| 字节数 | 295406344 |
| SHA256 | `00e9d4b9a1fc262393234092f4aa5ec565479caed2801d2df01634a7429674eb` |
| FileVersion / ProductVersion | 1.3.327.23 / 1.3.327.23 |
| ProductName / FileDescription | Microsoft Edge Update / Microsoft Edge Update Setup |
| OriginalFilename | MicrosoftEdgeUpdateSetup.exe |
| Windows Get-AuthenticodeSignature | Valid；Microsoft Corporation；证书指纹 `B2989172F6DC2A8DD97241B3E4DD10995A85CFA3` |

本表来自主验收者本机只读测量，本次云任务未重复读取本地文件。**1.3.327.23 是安装器容器版本，不是 WebView2 Runtime 版本；通用 Microsoft 签名亦不等于离线 x64 身份。**

### 1.2 厂商官方渠道与第三方目录不混用

- [Microsoft Edge WebView2 官方下载页面](https://developer.microsoft.com/en-us/microsoft-edge/webview2/) 将 Evergreen 联网 Bootstrapper 与独立离线安装器分别展示，后者区分 x86、x64 和 ARM64。
- [Microsoft Learn 分发说明的 Offline deployment](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/distribution#offline-deployment) 说明 offline standalone installer 是离线部署入口，而不是 tiny bootstrapper。
- [MicrosoftEdge/WebView2Feedback #3287](https://github.com/MicrosoftEdge/WebView2Feedback/issues/3287) 中 MSFT 维护者 champnic 在 2024-05-31 分别给出三种架构；x64 的官方 Evergreen 跳转入口为 `https://go.microsoft.com/fwlink/?linkid=2124701`（x86 为 2099617，ARM64 为 2099616）。它是更新型入口，不是对某一版本永久不变的字节承诺。
- Microsoft 维护的公开 WinGet package catalog（包条目可由社区提交）提供了版本固定的额外独立目录证据；使用 GitHub 读取固定 commit 的实际 YAML blob，不只依靠搜索摘要。其 [精确 immutable manifest](https://github.com/microsoft/winget-pkgs/blob/4225449a36b022010cafa4860029e511a732e0f0/manifests/m/Microsoft/EdgeWebView2Runtime/159.0.4402.55/Microsoft.EdgeWebView2Runtime.installer.yaml) 对应：
  - 目录 commit `4225449a36b022010cafa4860029e511a732e0f0`；Git blob SHA `2a26e7b28ce5bfcd810585379851d24628255c9c`。
  - PackageIdentifier: Microsoft.EdgeWebView2Runtime；PackageVersion **159.0.4402.55**；ReleaseDate: 2026-12-10。
  - 两个 x64 scope（user 和 machine）均列出厂商固定分发链接及同一 SHA256：
    - URL: `https://msedge.sf.dl.delivery.mp.microsoft.com/filestreamingservice/files/43207df9-e138-4c66-b6d4-73b5f82d6702/MicrosoftEdgeWebView2RuntimeInstallerX64.exe`
    - SHA256: `00e9d4b9a1fc262393234092f4aa5ec565479caed2801d2df01634a7429674eb`
  - 同 manifest 的 x86 与 ARM64 摘要不同：x86 `5a9b2ae39b7326e019c89c08ee61de8bd5c0dab530f3f5e54d6ea10ecba2b14c`，ARM64 `9de5d7b4c4738b43acfea5da31617f6b401c1b4ae30afbd2f52e44a1d79faa91`。

**结论：** 本机摘要已与公开目录中 159.0.4402.55 的 x64 独立安装器条目逐字节摘要吻合，显著强于仅签名或 PE 容器判断。可以把该版本、链接和精确摘要作为待审阅的候选身份；不能把未重新取得的厂商二进制、目录记录的产品名或安装后 runtime 版本冒称实测。目录属于微软官方维护的社区包索引，不是厂商签署的内嵌 payload 证明、也不是当日最新版本或安全支持承诺。当前 Evergreen fwlink 未实际解析成功；未确认其仍指向此历史固定版本。

### 1.3 网络、介质和实际验证边界

云端一次官方页面 GET、一次 x64 官方 fwlink HEAD、一次 ORT 固定 archive HEAD（TLS 验证不关闭，未调用替代镜像），均实际出现 connect timeout / curl exit 28 / HTTP 000，约 12 秒；无 HTTP 跳转、厂商响应头或下载字节。未再尝试同源下载。没有 WebView2 安装器的新下载、静态内嵌内容、云端证书链验证或运行证据；本机原文件未修改。主线当前正常构建和旧包证据不能替代新 Q8 实机验证。

## 2. ORT：已钉住锁定维护方发布索引，实际 archive 与成员仍待核

上一轮独立云端从 crates.io 实际取得 59,054 字节的 [ort-sys 2.0.0-rc.15 源归档](https://static.crates.io/crates/ort-sys/ort-sys-2.0.0-rc.15.crate)，其摘要与 HealthDesk Cargo.lock 一致。此轮读取前序取证，不声称重新下载源归档。

| 证据 | 值 |
|---|---|
| 源 crate SHA256 | `8d22b0417f1838db5a3ac0b3f98dfe39f6fb73624aa0a27c6bbb5040b9c7db2b` |
| crate 内部 build/download/dist.tsv SHA256 | `c97e3c8c098d9c704eb7e98bc568254bedd487fad9a61a7acb088d63e5de9675` |
| target / variant | x86_64-pc-windows-msvc / directml |
| 索引固定 URL | `https://cdn.pyke.io/0/pyke:ort-rs/ms@1.31.0/x86_64-pc-windows-msvc+directml.tar.lzma2` |
| 索引列示 archive SHA256 | `f99aaef23f12986abb05924c944d8433521263ad756b462df762a5a982c98405` |
| 实际 archive / byte count / SHA256 | 未取得 / 未知 / 未核对 |
| onnxruntime.lib / DirectML.dll | 实际源归档成员摘要、大小、路径、独立解包均未取得 |

维护方锁定发布索引是归档预期摘要，不是现有缓存验真的依据。现有代码中已存在目录可能跳过维护方下载校验。即使本机两个缓存文件均存在、DirectML DLL 是有效 PE，也是待比对对象，不可反向把它们的自报摘要写进已审阅锁。此轮未下载 ORT 二进制、不执行 DLL、不提取或上传任何成员、不启用第三方下载。

### 2.1 本机缓存对象的实际只读测量（主验收者追加证据）

在非虚拟 Windows 本机的 `%LOCALAPPDATA%/ort.pyke.io/dfbin/x86_64-pc-windows-msvc/f99aaef23f12986abb05924c944d8433521263ad756b462df762a5a982c98405` 目录实际发现仅以下两个文件（未修改）：

| 现存 cache 文件 | 实际字节数 | SHA256 |
|---|---:|---|
| onnxruntime.lib | 359948106 | `62264c006c6071c95d0a2a08e50082015f8da1dfa2de08a8909086c6f76d0a47` |
| DirectML.dll | 18527776 | `9c9e6d822561c6c41b90e6994b3e8857cf1d66dbfb1e0c4c799c7c89b4e92da1` |

缓存根目录仅见 dfbin，未见原始归档；上述摘要只能作为后续待比对的真实本机值，不是独立供应方证明。主验收者在本机 Dot 受控执行环境一次对精确 HTTPS CDN 的 curl.exe HEAD 返回 exit 6（DNS unresolved），无传输。它与云端 exit 28 分开记录，不推断用户普通网络同样不可达。未利用目录名或现有缓存摘要更新 lock。

## 3. 后续最小独立审阅与实机路线（待开展，不把本轮误作 PASS）

1. **WebView2 合法来源身份闭合。** 独立复核上面的不可变公开目录、微软明确 x64 分发入口与现有文件的精确 hash/signature；判断要沿用 159.0.4402.55 还是取得新的官方 x64 完整安装器。若当前版本变化，不借用旧摘要；从官网/Azure 微软批准域名只读获取新副本，保留完整 URL 链、HTTP 日期/ETag/字节数、实际 SHA256 与目录证据。检查独立版本/产品资源及签名；能够安全静态提取时，独立核验内嵌 `msedgewebview2.exe` 的架构与 runtime 版本；不能安全提取则单列 Windows 隔离 VM 安装验证（不运行宿主真实介质做静态检查）。通过合法源审查、适用的许可及安全版本审查后才允许 review 状态变化。
2. **ORT 合法归档闭合。** 仅从上表固定维护方 URL 取得实际归档，独立计算 SHA256/字节数，必须与锁定索引吻合。先列全成员并严格限定路径类型、数量、展开上限、大小和 Windows 别名，拒绝绝对路径、dotdot、symlink、hardlink、特殊设备、重复文件与不明确结构；只将唯一确定的 ONNX 静态库与 DirectML DLL 写入新的隔离目录，不执行。记录实际成员相对路径、SHA256、大小、DirectML PE 架构、发行许可文件，并与本机缓存目标逐件比较。若无法获得且核验归档，继续 not-verified；不使用镜像或其他版本来代替。
3. **独立审批与锁定。** 以上原始证据有独立审核者确认后，以单独受审 commit 更新媒体 lock（当前本文仅候选文档）。Runtime version 与容器版本分立；实际产品名、证书指纹、真正的 installer hash 与已审阅分发 identity 分立。不能通过外部 receipt、缓存目录名称、当前登录用户的自报 hash 绕过构建前门。
4. **真实 Windows P6/安装验收。** 新的隔离 fresh target；实际 Windows SDK/工具链与源码输入冻结；真实 Cargo artifact、OCR、NSIS产物、内嵌 NSIS payload 独立提取比对；待真实 Win11 干净 VM 断网安装、升级保留合成档案、权限/签名及用户批准等门槛满足再定发布。不要更改日用版或真实档案来代替合成验收。

状态摘要：WebView2 公开独立目录精确匹配 **已取得**；实际官方介质重新获取/静态 payload **未取得**；ORT 实际 archive / member **未取得**；真实 Windows P6、安全与签名 **未验**。两个媒体状态仍 `not-verified`。
