<template>
  <div class="window-controls" data-tauri-drag-region>
    <button
      :title="t('window_minimize')"
      :aria-label="t('window_minimize')"
      @click="win.minimize()"
    >
      <svg viewBox="0 0 12 12" aria-hidden="true"><path d="M1 6.5h10" /></svg>
    </button>
    <button :title="sizeLabel" :aria-label="sizeLabel" @click="win.toggleMaximize()">
      <svg viewBox="0 0 12 12" aria-hidden="true">
        <path v-if="maximized" d="M3.5 3.5v-2h7v7h-2 M1.5 3.5h7v7h-7z" />
        <rect v-else x="1.5" y="1.5" width="9" height="9" rx="1" />
      </svg>
    </button>
    <button class="window-close" :title="t('close')" :aria-label="t('close')" @click="win.close()">
      <svg viewBox="0 0 12 12" aria-hidden="true"><path d="m1.5 1.5 9 9m0-9-9 9" /></svg>
    </button>
  </div>
</template>

<script setup>
import { computed, onMounted, onUnmounted, ref } from 'vue'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { t } from '../locales.js'

const props = defineProps({ confirmClose: { type: Function, required: true } })
const win = getCurrentWindow()
const maximized = ref(false)
const sizeLabel = computed(() => t(maximized.value ? 'window_restore' : 'window_maximize'))

async function syncSize() {
  maximized.value = await win.isMaximized()
}

let confirming = false
async function handleClose(event) {
  if (confirming) return event.preventDefault()
  confirming = true
  try {
    if (!(await props.confirmClose())) event.preventDefault()
  } finally {
    confirming = false
  }
}

const listeners = [win.onResized(syncSize), win.onCloseRequested(handleClose)]
onMounted(syncSize)
onUnmounted(() => {
  for (const listener of listeners) listener.then((unlisten) => unlisten())
})
</script>

<style scoped>
.window-controls {
  display: flex;
  align-items: center;
  gap: 2px;
  padding-left: 12px;
  margin-left: 4px;
  position: relative;
}
.window-controls::before {
  content: '';
  position: absolute;
  left: 0;
  height: 22px;
  width: 1px;
  background: var(--border-input);
}
button {
  display: grid;
  place-items: center;
  width: 40px;
  height: 34px;
  border: 0;
  border-radius: 6px;
  color: var(--text-secondary);
  background: transparent;
  transition:
    background-color 120ms,
    color 120ms;
}
svg {
  width: 12px;
  height: 12px;
  fill: none;
  stroke: currentColor;
  pointer-events: none;
}
button:hover {
  color: var(--text-main);
  background: var(--btn-sec-hover);
}
.window-close:hover {
  background: #c42b1c;
  color: white;
}
button:active {
  opacity: 0.75;
}
@media (max-width: 1150px) {
  .window-controls {
    padding-left: 7px;
    margin-left: 0;
  }
  button {
    width: 34px;
  }
}
</style>
