// src/stores/device.js
import { defineStore } from 'pinia'
import { ref, reactive } from 'vue'
import api from '../api'
import { useToastStore } from './toast'

export const useDeviceStore = defineStore('device', () => {
  const devices       = ref([])
  const tree          = ref([])
  const feed          = ref([])  // live MQTT messages
  const stats         = reactive({ total: 0, hubs: 0, solenoids: 0, switches: 0 })

  async function fetchDevices() {
    try {
      const { data } = await api.get('/api/device/tree')
      tree.value = data.tree ?? []
      // flatten for stats
      const flat = []
      const walk = (nodes) => nodes.forEach(n => { flat.push(n); walk(n.children) })
      walk(tree.value)
      stats.total = flat.length
    } catch (e) {
      useToastStore().error('Failed to load devices')
    }
  }

  function handleWsMessage(msg) {
    if (msg.event === 'mqtt_message') {
      feed.value.unshift({
        time:    new Date().toLocaleTimeString(),
        topic:   msg.topic,
        payload: msg.payload,
      })
      if (feed.value.length > 200) feed.value.pop()
    }
  }

  async function registerDevice(form) {
    const { data } = await api.post('/api/device/register', form)
    await fetchDevices()
    return data
  }

  async function pushMessage(deviceId, token, payload) {
    await api.post('/api/device/push', { device_id: deviceId, token, payload })
    useToastStore().success('Message pushed!')
  }

  async function searchDevice(deviceId, token) {
    const { data } = await api.post('/api/device/search', { device_id: deviceId, token })
    tree.value = data.tree ?? []
    useToastStore().success('Device tree refreshed')
  }

  return { devices, tree, feed, stats, fetchDevices, handleWsMessage, registerDevice, pushMessage, searchDevice }
})
