export function trendTooltipColors(color: (token: string) => string) {
 return { backgroundColor: color('card'), textStyle: { color: color('ink') }, borderColor: color('edge') }
}
