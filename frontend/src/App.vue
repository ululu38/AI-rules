<template>
  <div class="layout" v-if="isLoggedIn">
    <!-- Sidebar -->
    <aside class="sidebar">
      <div class="logo">⬡ ModulaIOT</div>
      <router-link to="/"         class="nav-item" active-class="active">📊 Dashboard</router-link>
      <router-link to="/devices"  class="nav-item" active-class="active">🔗 Devices</router-link>
      <router-link to="/triggers" class="nav-item" active-class="active">⏰ Triggers</router-link>
      <div style="flex:1"/>
      <div class="nav-item" style="margin-top:auto" @click="logout">🚪 Logout</div>
    </aside>

    <!-- Main -->
    <main class="main">
      <router-view />
    </main>
  </div>

  <!-- Auth pages (no sidebar) -->
  <router-view v-else />

  <!-- WebSocket status indicator -->
  <div v-if="isLoggedIn" style="position:fixed;bottom:16px;left:236px;display:flex;align-items:center;gap:6px;font-size:12px;color:var(--text-muted)">
    <span class="pulse" :style="wsConnected ? '' : 'background:var(--danger);animation:none'"></span>
    {{ wsConnected ? 'Live' : 'Disconnected' }}
  </div>

  <!-- Toasts -->
  <div class="toast-wrap">
    <div
      v-for="t in toasts"
      :key="t.id"
      class="toast"
      :class="t.type === 'error' ? 'toast-error' : 'toast-success'"
      @click="removeToast(t.id)"
    >{{ t.msg }}</div>
  </div>
</template>

<script setup>
import { computed, ref, onMounted, onUnmounted } from 'vue'
import { useRouter } from 'vue-router'
import { useDeviceStore } from './stores/device'
import { useToastStore } from './stores/toast'

const router   = useRouter()
const devStore = useDeviceStore()
const toast    = useToastStore()
const toasts   = computed(() => toast.toasts)
const removeToast = (id) => toast.remove(id)

const isLoggedIn  = computed(() => !!localStorage.getItem('token'))
const wsConnected = ref(false)
let ws = null

function connectWs() {
  const url = `${location.protocol === 'https:' ? 'wss' : 'ws'}://${location.host}/ws`
  ws = new WebSocket(url)
  ws.onopen  = () => { wsConnected.value = true }
  ws.onclose = () => { wsConnected.value = false; setTimeout(connectWs, 3000) }
  ws.onerror = () => { wsConnected.value = false }
  ws.onmessage = (e) => {
    try {
      const msg = JSON.parse(e.data)
      devStore.handleWsMessage(msg)
    } catch {}
  }
}

onMounted(() => { if (isLoggedIn.value) connectWs() })
onUnmounted(() => ws?.close())

function logout() {
  localStorage.removeItem('token')
  ws?.close()
  router.push('/login')
}
</script>
