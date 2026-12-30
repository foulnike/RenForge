import { createApp } from 'vue'
import App from './App.vue'
import glide from './glide.js'

createApp(App).directive('glide', glide).mount('#app')
