<template>
  <div style="min-height:100vh;display:flex;align-items:center;justify-content:center">
    <div class="card" style="width:400px">
      <div style="text-align:center;margin-bottom:28px">
        <div style="font-size:36px">⬡</div>
        <div style="font-size:22px;font-weight:800;background:linear-gradient(135deg,var(--accent),var(--accent-2));-webkit-background-clip:text;-webkit-text-fill-color:transparent">
          ModulaIOT
        </div>
        <div style="color:var(--text-muted);font-size:13px;margin-top:4px">Smart Device Platform</div>
      </div>

      <!-- Tabs -->
      <div style="display:flex;gap:4px;background:rgba(255,255,255,0.04);border-radius:10px;padding:4px;margin-bottom:24px">
        <button class="btn" :style="tab==='login' ? 'background:var(--bg-card-h);flex:1;' : 'flex:1;'" @click="tab='login'">Login</button>
        <button class="btn" :style="tab==='register' ? 'background:var(--bg-card-h);flex:1;' : 'flex:1;'" @click="tab='register'">Register</button>
      </div>

      <form @submit.prevent="submit">
        <div class="form-group" v-if="tab==='register'">
          <label class="form-label">Username</label>
          <input v-model="form.username" placeholder="john" required />
        </div>
        <div class="form-group">
          <label class="form-label">Email</label>
          <input v-model="form.email" type="email" placeholder="john@example.com" required />
        </div>
        <div class="form-group">
          <label class="form-label">Password</label>
          <input v-model="form.password" type="password" placeholder="••••••••" required />
        </div>
        <button class="btn btn-primary" type="submit" style="width:100%;justify-content:center;margin-top:8px">
          {{ tab === 'login' ? 'Login' : 'Create Account' }}
        </button>
        <div v-if="error" style="color:var(--danger);font-size:12px;margin-top:10px;text-align:center">{{ error }}</div>
      </form>
    </div>
  </div>
</template>

<script setup>
import { ref } from 'vue'
import { useRouter } from 'vue-router'
import api from '../api'

const router = useRouter()
const tab    = ref('login')
const error  = ref('')
const form   = ref({ username: '', email: '', password: '' })

async function submit() {
  error.value = ''
  try {
    const url = tab.value === 'login' ? '/api/auth/login' : '/api/auth/register'
    const { data } = await api.post(url, {
      email:    form.value.email,
      password: form.value.password,
      ...(tab.value === 'register' ? { username: form.value.username } : {})
    })
    localStorage.setItem('token', data.token)
    router.push('/')
  } catch (e) {
    error.value = e.response?.data || 'Authentication failed'
  }
}
</script>
