<template>
  <div>
    <!-- Stats row -->
    <div class="card-grid">
      <div class="card stat-card" style="--accent-color:#6c63ff">
        <div class="stat-label">Total Devices</div>
        <div class="stat-value">{{ store.stats.total }}</div>
      </div>
      <div class="card stat-card" style="--accent-color:#00d4aa">
        <div class="stat-label">Live Messages</div>
        <div class="stat-value">{{ store.feed.length }}</div>
      </div>
      <div class="card stat-card" style="--accent-color:#ff6584">
        <div class="stat-label">Active Triggers</div>
        <div class="stat-value">{{ triggerCount }}</div>
      </div>
      <div class="card stat-card" style="--accent-color:#ffa502">
        <div class="stat-label">Uptime</div>
        <div class="stat-value">{{ uptime }}</div>
      </div>
    </div>

    <!-- 2-col grid -->
    <div style="display:grid;grid-template-columns:1fr 1fr;gap:20px;margin-bottom:20px">
      <!-- Device tree -->
      <div class="card">
        <div class="section-header">
          <div>
            <div class="section-title">Device Network</div>
            <div class="section-sub">RS485 Chain topology</div>
          </div>
          <button class="btn btn-secondary" @click="store.fetchDevices()">↺ Refresh</button>
        </div>
        <div v-if="store.tree.length === 0" style="color:var(--text-muted);padding:20px 0">
          No devices registered yet.
        </div>
        <DeviceTree v-else :nodes="store.tree" />
      </div>

      <!-- Live feed -->
      <div class="card">
        <div class="section-header">
          <div>
            <div class="section-title">Live MQTT Feed</div>
            <div class="section-sub">Real-time device messages</div>
          </div>
          <span class="pulse"></span>
        </div>
        <div class="feed">
          <div class="feed-item" v-for="(m, i) in store.feed" :key="i">
            <span class="feed-time">{{ m.time }}</span>
            <span class="feed-topic">{{ m.topic }}</span>
            <span class="feed-body">{{ m.payload }}</span>
          </div>
          <div v-if="store.feed.length === 0" style="color:var(--text-muted);padding:12px 0;font-size:12px">
            Waiting for messages…
          </div>
        </div>
      </div>
    </div>

    <!-- Quick action: push message -->
    <div class="card">
      <div class="section-title" style="margin-bottom:16px">Quick Push Message</div>
      <div style="display:grid;grid-template-columns:1fr 1fr 120px;gap:12px;align-items:end">
        <div class="form-group" style="margin:0">
          <label class="form-label">Device ID (hex)</label>
          <input v-model="pushForm.device_id" placeholder="1244ACBD" />
        </div>
        <div class="form-group" style="margin:0">
          <label class="form-label">JSON Payload</label>
          <input v-model="pushForm.payload" placeholder='{"valve":"open"}' />
        </div>
        <button class="btn btn-primary" @click="doPush">▶ Send</button>
      </div>
    </div>
  </div>
</template>

<script setup>
import { ref, onMounted, computed } from 'vue'
import { useDeviceStore } from '../stores/device'
import { useToastStore } from '../stores/toast'
import DeviceTree from '../components/DeviceTree.vue'
import api from '../api'

const store   = useDeviceStore()
const toast   = useToastStore()
const triggerCount = ref(0)
const uptime       = ref('00:00:00')

const pushForm = ref({ device_id: '', payload: '' })

onMounted(async () => {
  await store.fetchDevices()
  try {
    const { data } = await api.get('/api/trigger')
    triggerCount.value = data.triggers?.filter(t => t.enabled).length ?? 0
  } catch {}

  // Uptime counter
  const start = Date.now()
  setInterval(() => {
    const s = Math.floor((Date.now() - start) / 1000)
    uptime.value = `${String(Math.floor(s/3600)).padStart(2,'0')}:${String(Math.floor((s%3600)/60)).padStart(2,'0')}:${String(s%60).padStart(2,'0')}`
  }, 1000)
})

async function doPush() {
  if (!pushForm.value.device_id) { toast.error('Enter device ID'); return }
  try {
    const payload = JSON.parse(pushForm.value.payload || '{}')
    await store.pushMessage(pushForm.value.device_id, '', payload)
  } catch (e) {
    toast.error('Invalid JSON or push failed')
  }
}
</script>
