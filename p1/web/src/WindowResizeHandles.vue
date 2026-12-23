<script setup lang="ts">
const directions=['North','NorthEast','East','SouthEast','South','SouthWest','West','NorthWest'] as const
type Direction=typeof directions[number]
const props=withDefaults(defineProps<{enabled?:boolean,maximized?:boolean}>(),{enabled:false,maximized:false})
const emit=defineEmits<{resize:[direction:Direction]}>()
function resize(e:PointerEvent,direction:Direction){
 if(!props.enabled||props.maximized||!e.isPrimary||e.button!==0)return
 e.preventDefault();emit('resize',direction)
}
</script>
<template>
 <div v-if="enabled&&!maximized" class="resize-frame" aria-hidden="true">
  <span v-for="edge in directions" :key="edge" class="resize-hit" :data-resize="edge" @pointerdown="resize($event,edge)"/>
 </div>
</template>
<style scoped>
/* The end gutter in WindowChrome belongs to the resize frame. The north strip
   intentionally stops before the quick/system controls; no button loses hit area. */
.resize-frame{position:fixed;inset:0;z-index:6;pointer-events:none}
.resize-hit{position:absolute;pointer-events:auto;touch-action:none;user-select:none}
[data-resize=North]{top:0;left:8px;right:304px;height:4px;cursor:n-resize}
[data-resize=South]{bottom:0;left:5px;right:5px;height:4px;cursor:s-resize}
[data-resize=West],[data-resize=East]{top:8px;bottom:8px;width:4px}
[data-resize=West]{left:0;cursor:w-resize}
[data-resize=East]{right:0;cursor:e-resize}
[data-resize=NorthWest],[data-resize=NorthEast],[data-resize=SouthWest],[data-resize=SouthEast]{width:5px;height:8px}
[data-resize=NorthWest]{top:0;left:0;cursor:nw-resize}
[data-resize=NorthEast]{top:0;right:0;cursor:ne-resize}
[data-resize=SouthWest]{bottom:0;left:0;cursor:sw-resize}
[data-resize=SouthEast]{bottom:0;right:0;cursor:se-resize}
@media(max-width:760px){[data-resize=North]{right:196px}}
@media print{.resize-frame{display:none}}
</style>
