export function sidebarFold(compactWidth: boolean, manual: boolean | null): boolean {
 return manual ?? compactWidth
}
// 跨越 1200 px 断点时丢弃上一宽度下的手动选择，让新宽度回到默认折叠状态；同一宽度内仍以手动为准。
export function manualFoldForResize(previousCompact: boolean, compact: boolean, manual: boolean | null): boolean | null {
 return previousCompact === compact ? manual : null
}
