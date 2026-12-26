<template>
  <div class="modal-overlay" @click.self="close">
    <div class="modal-content update-modal">
      <div class="modal-header">
        <h2>{{ t('update_title') }}</h2>
        <button class="icon-close-btn" @click="close" :title="t('close')">
          <Icon name="x" :size="18" />
        </button>
      </div>

      <div class="modal-scroll-body">
        <p class="update-intro">{{ t('update_intro') }}</p>

        <div class="update-pick">
          <div class="update-pick-label">{{ t('update_old_folder') }}</div>
          <div class="update-pick-row">
            <span class="update-path" :title="oldPath">{{
              oldPath || t('update_not_selected')
            }}</span>
            <button class="btn btn-secondary" @click="pickFolder" :disabled="isRunning || loading">
              <Icon name="folder" :size="15" /> {{ t('select_folder') }}
            </button>
          </div>
          <div v-if="loading" class="btn-spinner"></div>
          <select
            v-else-if="sources.length"
            v-model="source"
            class="settings-select source-picker"
            :disabled="isRunning"
            :aria-label="t('update_old_folder')"
            @change="report = null"
          >
            <option v-for="item in sources" :key="item.name" :value="item">
              {{ item.name }} · {{ t('stat_translated') }} {{ item.translated }}
            </option>
          </select>
          <p v-else-if="error" class="update-hint">
            {{ error.startsWith('update_') ? t(error) : error }}
          </p>
        </div>

        <!-- ОТЧЁТ -->
        <div v-if="report" class="update-report">
          <div class="ur-card ur-exact">
            <div class="ur-num">{{ report.carried_exact }}</div>
            <div class="ur-label">{{ t('update_exact') }}</div>
          </div>
          <div class="ur-card ur-fuzzy">
            <div class="ur-num">{{ report.carried_fuzzy }}</div>
            <div class="ur-label">{{ t('update_fuzzy') }}</div>
          </div>
          <div class="ur-card ur-new">
            <div class="ur-num">{{ report.new_strings }}</div>
            <div class="ur-label">{{ t('update_new') }}</div>
          </div>
          <div class="ur-card ur-gone">
            <div class="ur-num">{{ report.old_unused }}</div>
            <div class="ur-label">{{ t('update_gone') }}</div>
          </div>
        </div>
        <p v-if="report" class="update-untr">
          {{ t('update_still') }}: <b>{{ report.still_untranslated }}</b>
        </p>
        <p v-if="report && report.carried_fuzzy > 0" class="update-hint">
          {{ t('update_review_hint') }}
        </p>
      </div>

      <div class="ai-footer">
        <span class="ai-footer-info">{{ t('update_safe_note') }}</span>
        <button
          class="btn btn-primary ai-run-btn"
          @click="run"
          :disabled="!source?.translated || isRunning || !projectPath"
        >
          <span v-if="isRunning" class="btn-spinner"></span>
          {{
            isRunning ? t('update_running') : report ? t('update_done_btn') : t('update_run_btn')
          }}
        </button>
      </div>
    </div>
  </div>
</template>

<script setup>
import { ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { open as openDialog } from '@tauri-apps/plugin-dialog'
import { showUpdateModal, projectPath, showMsg } from '../store.js'
import { migrateTranslations } from '../actions.js'
import { t } from '../locales.js'
import Icon from './Icon.vue'

const oldPath = ref('')
const sources = ref([])
const source = ref(null)
const loading = ref(false)
const error = ref('')
const report = ref(null)
const isRunning = ref(false)

function close() {
  if (!isRunning.value) showUpdateModal.value = false
}

async function pickFolder() {
  try {
    const selected = await openDialog({ multiple: false, directory: true })
    if (!selected) return
    oldPath.value = selected
    report.value = source.value = null
    sources.value = []
    loading.value = true
    error.value = ''
    sources.value = await invoke('migration_sources', {
      newProjectPath: projectPath.value,
      oldProjectPath: selected,
    })
    source.value = sources.value[0] ?? null
    if (!source.value) error.value = 'update_no_source'
  } catch (e) {
    error.value = String(e)
  } finally {
    loading.value = false
  }
}

async function run() {
  if (!source.value?.translated || isRunning.value || !projectPath.value) return
  isRunning.value = true
  try {
    report.value = await migrateTranslations(oldPath.value, source.value.name)
    showMsg('success', t('update_success'), 6000)
  } catch (e) {
    showMsg('error', t(String(e)), 12000)
  } finally {
    isRunning.value = false
  }
}
</script>

<style scoped>
.source-picker {
  width: 100%;
  margin-top: 10px;
}
</style>
