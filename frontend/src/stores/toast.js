// src/stores/toast.js
import { defineStore } from 'pinia'
import { ref } from 'vue'

let id = 0

export const useToastStore = defineStore('toast', () => {
  const toasts = ref([])

  function add(msg, type = 'success', ms = 3000) {
    const t = { id: ++id, msg, type }
    toasts.value.push(t)
    setTimeout(() => remove(t.id), ms)
  }
  const success = (m) => add(m, 'success')
  const error   = (m) => add(m, 'error', 5000)
  const remove  = (id) => { toasts.value = toasts.value.filter(t => t.id !== id) }

  return { toasts, success, error, remove }
})
