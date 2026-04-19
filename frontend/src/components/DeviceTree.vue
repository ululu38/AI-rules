<template>
  <div>
    <div
      v-for="node in nodes"
      :key="node.id"
      style="margin-bottom:2px"
    >
      <div class="tree-node">
        <span style="color:var(--accent)">{{ typeIcon(node.id) }}</span>
        <span style="font-family:monospace;font-size:12px">{{ node.id }}</span>
        <span class="badge" :class="typeBadge(node.id)">{{ typeName(node.id) }}</span>
        <span style="flex:1"/>
        <button
          v-if="editable"
          class="btn btn-secondary"
          style="padding:4px 10px;font-size:11px"
          @click="$emit('push', node.id)"
        >Push</button>
      </div>
      <div class="tree-children" v-if="node.children?.length">
        <DeviceTree :nodes="node.children" :editable="editable" @push="$emit('push', $event)" />
      </div>
    </div>
  </div>
</template>

<script setup>
defineProps({
  nodes:    { type: Array, default: () => [] },
  editable: { type: Boolean, default: false },
})
defineEmits(['push'])

function typeId(hex) {
  return parseInt(hex.substring(0,2), 16)
}
function typeIcon(hex) {
  const t = typeId(hex)
  return t === 1 ? '🌐' : t === 2 ? '🔀' : t === 3 ? '💧' : '📦'
}
function typeName(hex) {
  const t = typeId(hex)
  return t === 1 ? 'Hub' : t === 2 ? 'Switch' : t === 3 ? 'Solenoid' : 'Unknown'
}
function typeBadge(hex) {
  const t = typeId(hex)
  return t === 1 ? 'badge-hub' : t === 2 ? 'badge-switch' : t === 3 ? 'badge-solenoid' : ''
}
</script>
