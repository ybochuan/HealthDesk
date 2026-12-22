const pairs: Record<string,[string,string]> = {
 safetyCandidate: ['生活安全卡 · 候选','Personal safety card · Candidate'],
 safetySetup: ['安全卡使用独立口令，不随本机登录自动解锁。请设置至少 10 个字符的安全卡口令。','The safety card uses a separate passphrase and does not unlock at sign-in. Use at least 10 characters.'],
 safetyRecovery: ['请单独保管此恢复密钥。关闭后不再显示；失去口令和密钥将无法解锁。请重新输入密钥以核对。','Keep this recovery key separately. It is not shown again after closing. Losing both credentials prevents unlocking. Re-enter the key to verify it.'],
 safetyDuration: ['查看授权固定 5 分钟，不因操作延长。退出或切换档案即撤销。','Read access lasts five minutes and does not renew with activity. Closing or switching profiles revokes it.'],
 safetyEmpty: ['此安全卡暂无内容。','The safety card has no content yet.'],
 safetyReauth: ['请重新输入独立口令或恢复密钥；确认只适用于已核对的这一次操作。','Re-enter the separate passphrase or recovery key. Confirmation applies only to this reviewed action.'],
 safetyConfirmWrite: ['确认这次变更','Confirm this change'],
 safetyReviewWrite: ['核对安全卡变更','Review safety card change'],
 safetyMode: ['验证方式','Credential type'],
 safetyPick: ['选择静态 PNG 原件','Choose a static PNG original'],
 safetyPayload: ['导出只含以下勾选内容，不含关联或未选原件；文件为明文。','Only selected items are exported. Links and unselected originals are omitted. The file is plaintext.'],
 safetyCancelAuth: ['取消并撤销授权','Cancel and revoke access'],
 safetyBadPicture: ['请选择有效的 PNG，最大 1 MiB。','Choose a valid PNG, up to 1 MiB.'],
 safetyConfirmScope: ['已核对导出的正文、历史、原件与明文风险。','I reviewed the selected text, history, originals and plaintext risk.'],
 safetyRetain: ['作废或移除只改变当前内容，历史仍保留。','Voiding or detaching affects current content only; history is retained.'],
}
export default pairs
