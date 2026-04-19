import { createApp } from 'vue'
import { createPinia } from 'pinia'
import { createRouter, createWebHistory } from 'vue-router'
import App from './App.vue'
import Dashboard from './views/Dashboard.vue'
import Devices from './views/Devices.vue'
import Triggers from './views/Triggers.vue'
import Login from './views/Login.vue'
import './style.css'

const router = createRouter({
  history: createWebHistory(),
  routes: [
    { path: '/',         component: Dashboard,  meta: { auth: true }  },
    { path: '/devices',  component: Devices,    meta: { auth: true }  },
    { path: '/triggers', component: Triggers,   meta: { auth: true }  },
    { path: '/login',    component: Login                              },
  ]
})

router.beforeEach((to) => {
  const token = localStorage.getItem('token')
  if (to.meta.auth && !token) return '/login'
})

const app = createApp(App)
app.use(createPinia())
app.use(router)
app.mount('#app')
