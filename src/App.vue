<template>
  <div class="app-container" :data-theme="uiTheme" :style="accentStyle">
    <Header />
    <div v-if="activePopover" class="dropdown-overlay-bg" @click="activePopover = null"></div>
    <GlobalMessages />

    <Editor v-if="currentMode === 'editor'" />
    <div v-else class="workspace-tabs" :class="{ 'slide-back': slideBack }">
      <Transition name="page">
        <component :is="tabs[currentMode]" />
      </Transition>
    </div>

    <Transition name="modal">
      <AiModal v-if="isAiModalOpen" />
    </Transition>
    <Transition name="modal">
      <UpdateModal v-if="showUpdateModal" />
    </Transition>
    <Transition name="modal">
      <TmModal v-if="showTmModal" />
    </Transition>
    <Transition name="modal">
      <SourceViewer v-if="showSourceModal" />
    </Transition>
    <Transition name="modal">
      <AddStringModal v-if="showAddStringModal" />
    </Transition>
    <Transition name="modal">
      <DeliveryHooksModal v-if="showDeliveryHooksModal" />
    </Transition>
    <Transition name="modal">
      <AboutModal v-if="showAboutModal" />
    </Transition>
    <Transition name="modal">
      <FilesModal v-if="showFilesModal" />
    </Transition>
    <Transition name="modal">
      <UncoveredModal v-if="showUncoveredModal" />
    </Transition>
    <Transition name="modal">
      <AppUpdateModal v-if="showAppUpdateModal && appUpdateInfo" />
    </Transition>
  </div>
</template>

<script setup>
import { onMounted, onUnmounted, computed, defineAsyncComponent, ref, watch } from 'vue'
import {
  showMsg,
  uiTheme,
  currentMode,
  activePopover,
  isAiModalOpen,
  showUpdateModal,
  showTmModal,
  showSourceModal,
  showAddStringModal,
  showDeliveryHooksModal,
  showAboutModal,
  showAppUpdateModal,
  appUpdateInfo,
  showFilesModal,
  showUncoveredModal,
  uiAccent,
  resolveAccent,
  contrastFor,
} from './store.js'

import Header from './components/Header.vue'
import GlobalMessages from './components/GlobalMessages.vue'
import AiModal from './components/AiModal.vue'
import UpdateModal from './components/UpdateModal.vue'
import TmModal from './components/TmModal.vue'
import AddStringModal from './components/AddStringModal.vue'
import DeliveryHooksModal from './components/DeliveryHooksModal.vue'
import UncoveredModal from './components/UncoveredModal.vue'
import AppUpdateModal from './components/AppUpdateModal.vue'
import { checkForAppUpdate } from './updater.js'
import { migrateApiKey } from './apiKeys.js'
import { t } from './locales.js'
import Dashboard from './components/Dashboard.vue'
import Editor from './components/Editor.vue'
import ImageGallery from './components/ImageGallery.vue'
import AudioGallery from './components/AudioGallery.vue'

const AboutModal = defineAsyncComponent(() => import('./components/AboutModal.vue'))
const FilesModal = defineAsyncComponent(() => import('./components/FilesModal.vue'))
const SourceViewer = defineAsyncComponent(() => import('./components/SourceViewer.vue'))

const tabs = { dashboard: Dashboard, gallery: ImageGallery, audio: AudioGallery }
const tabOrder = Object.keys(tabs)
const slideBack = ref(false)
watch(currentMode, (next, previous) => {
  slideBack.value = tabOrder.indexOf(next) < tabOrder.indexOf(previous)
})

const accentStyle = computed(() => {
  const a = resolveAccent(uiAccent.value)
  return { '--accent': a.c, '--accent-hover': a.h, '--accent-contrast': contrastFor(a.c) }
})

function handleContextMenu(e) {
  const target = e.target
  const isInput =
    target.tagName === 'INPUT' ||
    target.tagName === 'TEXTAREA' ||
    target.isContentEditable ||
    target.closest('.raw-code') !== null
  const hasSelection = window.getSelection().toString().length > 0
  if (!isInput && !hasSelection) e.preventDefault()
}

onMounted(() => {
  window.addEventListener('contextmenu', handleContextMenu)
  migrateApiKey().catch(() => showMsg('error', t('ai_key_storage_error')))
  setTimeout(() => checkForAppUpdate(), 3000)
})
onUnmounted(() => {
  window.removeEventListener('contextmenu', handleContextMenu)
})
</script>

<style>
/* Здесь подключаем стили из 4 пункта: */
@import './assets/style.css';
</style>
