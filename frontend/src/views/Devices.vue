<template>
  <div>
    <div class="section-header">
      <div>
        <div class="section-title">Devices</div>
        <div class="section-sub">Register and manage your IoT chain</div>
      </div>
      <button class="btn btn-primary" @click="showModal = true">+ Register Device</button>
    </div>

    <!-- Device tree card -->
    <div class="card" style="margin-bottom:20px">
      <DeviceTree :nodes="store.tree" :editable="true" @push="openPush" />
    </div>

    <!-- Register modal -->
    <div class="modal-backdrop" v-if="showModal" @click.self="showModal=false">
      <div class="modal">
        <div class="modal-title">Register New Device</div>
        <div class="form-group">
          <label class="form-label">Device ID (8 hex digits)</label>
          <input v-model="form.device_id" placeholder="1244ACBD" maxlength="8" />
          <small style="color:var(--text-muted);font-size:11px">
            First byte = type: 01=Hub, 02=Switch, 03=Solenoid
          </small>
        </div>
        <div class="form-group">
          <label class="form-label">Name (optional)</label>
          <input v-model="form.name" placeholder="Main Hub" />
        </div>
        <div class="form-group">
          <label class="form-label">Parent Device ID (optional)</label>
          <input v-model="form.parent_id" placeholder="Leave empty for root" />
        </div>
        <div style="display:flex;gap:8px;justify-content:flex-end">
          <button class="btn btn-secondary" @click="showModal=false">Cancel</button>
          <button class="btn btn-primary" @click="doRegister" :disabled="!form.device_id">Register</button>
        </div>
        <div v-if="result" style="margin-top:16px;padding:12px;background:rgba(0,212,170,0.05);border:1px solid rgba(0,212,170,0.2);border-radius:8px;font-size:12px;font-family:monospace">
          <div>Static Token: <strong>{{ result.static_token }}</strong></div>
          <div style="color:var(--text-muted);margin-top:4px">Store this token on the device firmware.</div>
        </div>
      </div>
    </div>

    <!-- Push modal -->
    <div class="modal-backdrop" v-if="pushTarget" @click.self="pushTarget=null">
      <div class="modal">
        <div class="modal-title">Push to {{ pushTarget }}</div>
        <div class="form-group">
          <label class="form-label">JSON Payload</label>
          <textarea v-model="pushPayload" rows="5" placeholder='{"valve":"open"}'></textarea>
        </div>
        <div style="display:flex;gap:8px;justify-content:flex-end">
          <button class="btn btn-secondary" @click="pushTarget=null">Cancel</button>
          <button class="btn btn-primary" @click="doPush">Send</button>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup>
import { ref, onMounted } from 'vue'
import { useDeviceStore } from '../stores/device'
import { useToastStore } from '../stores/toast'
import DeviceTree from '../components/DeviceTree.vue'

const store      = useDeviceStore()
const toast      = useToastStore()
const showModal  = ref(false)
const pushTarget = ref(null)
const pushPayload = ref('')
const result     = ref(null)
const form       = ref({ device_id: '', name: '', parent_id: '' })

onMounted(() => store.fetchDevices())

async function doRegister() {
  try {
    result.value = await store.registerDevice({
      device_id: form.value.device_id,
      name:      form.value.name || undefined,
      parent_id: form.value.parent_id || undefined,
    })
    toast.success('Device registered!')
    form.value = { device_id: '', name: '', parent_id: '' }
  } catch (e) {
    toast.error('Registration failed: ' + (e.response?.data || e.message))
  }
}

function openPush(deviceId) {
  pushTarget.value = deviceId
  pushPayload.value = ''
}

async function doPush() {
  try {
    await store.pushMessage(pushTarget.value, '', JSON.parse(pushPayload.value || '{}'))
    pushTarget.value = null
  } catch (e) {
    toast.error('Push failed')
  }
}
</script>
