<template>
  <div>
    <div class="section-header">
      <div>
        <div class="section-title">Time Triggers</div>
        <div class="section-sub">Schedule cron-based device commands</div>
      </div>
      <button class="btn btn-primary" @click="showModal=true">+ New Trigger</button>
    </div>

    <div class="card">
      <div class="table-wrap">
        <table>
          <thead>
            <tr>
              <th>Device</th>
              <th>Cron</th>
              <th>Action</th>
              <th>Last Run</th>
              <th>Enabled</th>
            </tr>
          </thead>
          <tbody>
            <tr v-if="triggers.length === 0">
              <td colspan="5" style="color:var(--text-muted)">No triggers yet</td>
            </tr>
            <tr v-for="t in triggers" :key="t.id">
              <td><code style="font-size:11px">{{ t.device_id }}</code></td>
              <td><code style="color:var(--accent-2)">{{ t.cron }}</code></td>
              <td><code style="font-size:11px">{{ JSON.stringify(t.action) }}</code></td>
              <td style="color:var(--text-muted)">{{ t.last_run ? new Date(t.last_run).toLocaleString() : '—' }}</td>
              <td>
                <span class="badge" :class="t.enabled ? 'badge-online' : 'badge-offline'">
                  {{ t.enabled ? 'On' : 'Off' }}
                </span>
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </div>

    <!-- Create modal -->
    <div class="modal-backdrop" v-if="showModal" @click.self="showModal=false">
      <div class="modal">
        <div class="modal-title">New Time Trigger</div>
        <div class="form-group">
          <label class="form-label">Device ID (hex)</label>
          <input v-model="form.device_id" placeholder="1244ACBD" />
        </div>
        <div class="form-group">
          <label class="form-label">Cron Expression</label>
          <input v-model="form.cron_expr" placeholder="0 6 * * *" />
          <small style="color:var(--text-muted);font-size:11px">e.g. "0 6 * * *" = every day 6:00 AM</small>
        </div>
        <div class="form-group">
          <label class="form-label">Action Payload (JSON)</label>
          <textarea v-model="form.action" rows="4" placeholder='{"valve":"open"}'></textarea>
        </div>
        <div style="display:flex;gap:8px;justify-content:flex-end">
          <button class="btn btn-secondary" @click="showModal=false">Cancel</button>
          <button class="btn btn-primary" @click="doCreate">Create</button>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup>
import { ref, onMounted } from 'vue'
import api from '../api'
import { useToastStore } from '../stores/toast'

const toast     = useToastStore()
const triggers  = ref([])
const showModal = ref(false)
const form      = ref({ device_id: '', cron_expr: '', action: '' })

onMounted(fetchTriggers)

async function fetchTriggers() {
  try {
    const { data } = await api.get('/api/trigger')
    triggers.value = data.triggers ?? []
  } catch { toast.error('Failed to load triggers') }
}

async function doCreate() {
  try {
    await api.post('/api/trigger', {
      device_id: form.value.device_id,
      cron_expr: form.value.cron_expr,
      action:    JSON.parse(form.value.action || '{}'),
    })
    toast.success('Trigger created!')
    showModal.value = false
    await fetchTriggers()
    form.value = { device_id: '', cron_expr: '', action: '' }
  } catch (e) {
    toast.error('Failed: ' + (e.response?.data || e.message))
  }
}
</script>
