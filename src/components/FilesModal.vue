<template>
  <div v-show="!showSourceModal" class="modal-overlay" @click.self="close">
    <div class="modal-content files-modal">
      <div class="modal-header">
        <h2><Icon name="file" :size="16" /> {{ t('files_modal_title') }}</h2>
        <div v-glide class="segmented-control">
          <button class="seg-btn" :class="{ active: !byText }" @click="byText = false">
            {{ t('source_names') }}
          </button>
          <button class="seg-btn" :class="{ active: byText }" @click="byText = true">
            {{ t('source_content') }}
          </button>
        </div>
        <button class="icon-close-btn" @click="close" :title="t('close')">
          <Icon name="x" :size="18" />
        </button>
      </div>

      <div class="fm-toolbar">
        <form v-if="byText" class="fm-text-search" @submit.prevent="search()">
          <div class="editor-search-wrap fm-search">
            <span class="editor-search-icon"><Icon name="search" :size="14" /></span>
            <input
              ref="searchInput"
              v-model="phrase"
              :placeholder="t('source_search_hint')"
              maxlength="256"
              class="editor-search"
            />
            <button
              type="button"
              v-if="phrase"
              class="editor-search-clear"
              @click="phrase = ''"
              :title="t('close')"
            >
              <Icon name="x" :size="13" />
            </button>
          </div>
          <button v-if="busy" type="button" class="btn btn-secondary" @click="stop">
            {{ t('source_stop') }}
          </button>
          <button
            v-else
            type="submit"
            class="btn btn-primary"
            :disabled="loading || !phrase.trim()"
          >
            {{ t('source_find') }}
          </button>
        </form>
        <div v-else class="editor-search-wrap fm-search">
          <span class="editor-search-icon"><Icon name="search" :size="14" /></span>
          <input v-model="query" :placeholder="t('files_modal_search')" class="editor-search" />
          <button v-if="query" class="editor-search-clear" @click="query = ''" :title="t('close')">
            <Icon name="x" :size="13" />
          </button>
        </div>
        <div v-glide class="segmented-control fm-filters">
          <button
            v-for="f in filters"
            :key="f.k"
            :class="['seg-btn', { active: filter === f.k }]"
            @click="filter = f.k"
          >
            {{ t(f.label) }}<span class="fm-count" v-if="counts[f.k]"> {{ counts[f.k] }}</span>
          </button>
        </div>
      </div>

      <p v-if="!byText" class="fm-hint">{{ t('files_modal_hint') }}</p>
      <div v-else class="fm-hint fm-progress" aria-live="polite">
        <span v-if="!started">{{ t('source_search_info') }}</span>
        <template v-else>
          <span v-if="busy" class="src-spinner"></span>
          <span
            >{{ t('source_checked') }} {{ cursor.file }} / {{ pool.length }} ·
            {{ t('source_found') }} {{ hits.length }}{{ hasMore ? '+' : '' }}</span
          >
          <span v-if="skipped.length" :title="skipped.join('\n')"
            >{{ t('source_skipped') }} {{ skipped.length }}</span
          >
        </template>
      </div>

      <div class="fm-body" ref="body">
        <div v-if="loading" class="source-status">
          <span class="src-spinner"></span> {{ t('loading_editor') }}
        </div>
        <div v-else-if="failure" class="source-status">{{ failure }}</div>
        <div v-else-if="byText" class="fm-list">
          <button
            v-for="h in pageHits"
            :key="h.file + ':' + h.line"
            class="fm-row fm-hit"
            @click="openHit(h)"
            :disabled="opening"
            :title="h.file"
          >
            <span class="fm-name"
              >{{ h.file }} <b>· {{ h.line }}</b></span
            >
            <code
              >{{ h.before }}<mark>{{ h.matched }}</mark
              >{{ h.after }}</code
            >
          </button>
          <div
            v-if="started && !busy && !hits.length && cursor.file === pool.length"
            class="source-status"
          >
            {{ t('source_no_hits') }}
          </div>
        </div>
        <div v-else-if="!visible.length" class="source-status">{{ t('files_modal_empty') }}</div>
        <div v-else class="fm-list">
          <button
            v-for="f in visible"
            :key="f.rel_path"
            class="fm-row"
            @click="open(f)"
            :title="f.rel_path"
          >
            <span class="fm-name">
              <span class="fm-dir" v-if="dir(f.rel_path)">{{ dir(f.rel_path) }}/</span
              ><span class="fm-leaf">{{ name(f.rel_path) }}</span>
            </span>
            <span class="fm-meta">
              <span v-if="f.status === 'extracted'" class="fm-prog"
                >{{ f.translated }} / {{ f.total }}</span
              >
              <span class="fm-badge" :class="'fm-' + f.status">{{ statusLabel(f) }}</span>
            </span>
          </button>
        </div>
      </div>
      <div class="fm-pages" v-if="byText && started && !failure && (page || hasMore) && !busy">
        <button class="btn btn-secondary" :disabled="!page" @click="changePage(-1)">
          {{ t('prev') }}
        </button>
        <span>{{ page + 1 }}</span>
        <button class="btn btn-secondary" :disabled="!hasMore" @click="changePage(1)">
          {{ hits.length > pageEnd ? t('next') : t('source_resume') }}
        </button>
      </div>
    </div>
  </div>
</template>

<script setup>
import { ref, computed, onMounted, onBeforeUnmount, watch, nextTick } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import {
  showFilesModal,
  showSourceModal,
  sourceSearchHit,
  currentMode,
  projectPath,
  getFileName,
  getFolderFromPath,
} from '../store.js'
import { openEditor } from '../actions.js'
import { t } from '../locales.js'
import Icon from './Icon.vue'

const files = ref([])
const loading = ref(true)
const query = ref('')
const filter = ref('all')
const byText = ref(false)
const phrase = ref('')
const searchInput = ref(null)
const body = ref(null)
const busy = ref(false)
const opening = ref(false)
const started = ref(false)
const failure = ref('')
const hits = ref([])
const skipped = ref([])
const cursor = ref({ file: 0, line: 0 })
const page = ref(0)
const pageSize = 100
const pageEnd = computed(() => (page.value + 1) * pageSize)
const pageHits = computed(() => hits.value.slice(page.value * pageSize, pageEnd.value))
const hasMore = computed(
  () => cursor.value.file < pool.value.length || hits.value.length > pageEnd.value,
)
let generation = 0

function stop() {
  generation++
  busy.value = false
}
onBeforeUnmount(stop)

function reset() {
  stop()
  started.value = false
  hits.value = []
  skipped.value = []
  failure.value = ''
  cursor.value = { file: 0, line: 0 }
  page.value = 0
  if (body.value) body.value.scrollTop = 0
}
watch([phrase, filter, byText], reset)
watch(byText, () => nextTick(() => searchInput.value?.focus()))

async function search(resume = false) {
  if (!phrase.value.trim() || busy.value || loading.value) return
  if (!resume) reset()
  const token = ++generation
  started.value = busy.value = true
  try {
    // Read one extra hit so an exact page boundary never leads to an empty page.
    while (cursor.value.file < pool.value.length && hits.value.length <= pageEnd.value) {
      // Keep the sidecar command below the Windows command line length limit.
      const batch = []
      let size = 0
      for (const f of pool.value.slice(cursor.value.file, cursor.value.file + 140)) {
        size += f.rel_path.length + 8
        if (batch.length && size > 20000) break
        batch.push(f.rel_path)
      }
      const result = await invoke('search_source_batch', {
        projectPath: projectPath.value,
        files: batch,
        query: phrase.value.trim(),
        start: cursor.value.line,
        limit: pageEnd.value + 1 - hits.value.length,
      })
      if (token !== generation) return
      cursor.value.file += result.completed
      cursor.value.line = result.next_line
      skipped.value.push(...result.skipped)
      hits.value.push(...result.hits)
    }
  } catch (e) {
    if (token === generation) failure.value = String(e)
  } finally {
    if (token === generation) busy.value = false
  }
}

function changePage(delta) {
  if (delta < 0 || hits.value.length > pageEnd.value) page.value += delta
  if (delta > 0 && hits.value.length <= pageEnd.value) search(true)
  body.value.scrollTop = 0
}

async function openHit(hit) {
  stop()
  opening.value = true
  await openEditor(hit.file, { silent: true })
  opening.value = false
  if (currentMode.value !== 'editor') return
  sourceSearchHit.value = hit
  showSourceModal.value = true
}

const filters = [
  { k: 'all', label: 'files_filter_all' },
  { k: 'empty', label: 'files_filter_empty' },
  { k: 'extracted', label: 'files_filter_extracted' },
  { k: 'lang', label: 'files_filter_lang' },
]

onMounted(async () => {
  try {
    files.value = (await invoke('list_game_files', { projectPath: projectPath.value })) || []
  } catch (e) {
    files.value = []
    failure.value = String(e)
  } finally {
    loading.value = false
  }
})

const counts = computed(() => {
  const c = { all: files.value.length, empty: 0, extracted: 0, lang: 0 }
  for (const f of files.value) c[f.status] = (c[f.status] || 0) + 1
  return c
})

const pool = computed(() =>
  filter.value === 'all' ? files.value : files.value.filter((f) => f.status === filter.value),
)
const visible = computed(() => {
  const q = query.value.trim().toLowerCase()
  return q ? pool.value.filter((f) => f.rel_path.toLowerCase().includes(q)) : pool.value
})

function name(rel) {
  return getFileName(rel)
}
function dir(rel) {
  const d = getFolderFromPath(rel)
  return d && d !== '/' ? d : ''
}
function statusLabel(f) {
  if (f.status === 'extracted') return t('files_status_extracted')
  if (f.status === 'lang') return t('files_status_lang') + (f.lang ? ` (${f.lang})` : '')
  return t('files_status_empty')
}

async function open(f) {
  showFilesModal.value = false
  await openEditor(f.rel_path, { silent: true })
  showSourceModal.value = true
}
function close() {
  showFilesModal.value = false
}
</script>

<style scoped>
.files-modal {
  width: 820px;
  max-width: 92vw;
  height: 78vh;
  display: flex;
  flex-direction: column;
}

.fm-toolbar {
  display: flex;
  align-items: center;
  gap: 14px;
  padding: 18px 24px 10px;
  flex-wrap: wrap;
}
.fm-search {
  flex: 1 1 260px;
  min-width: 0;
}
.fm-text-search {
  display: flex;
  width: 100%;
  gap: 10px;
  align-items: center;
}
.fm-progress,
.fm-pages {
  display: flex;
  align-items: center;
  gap: 10px;
}
.fm-pages {
  padding: 10px;
  border-top: 1px solid var(--border-main);
  justify-content: center;
  font-size: 13px;
}
.fm-list .fm-hit {
  flex-direction: column;
  align-items: flex-start;
  gap: 5px;
  color: var(--text-secondary);
}
.fm-hit .fm-name {
  max-width: 100%;
  color: var(--text-muted);
  font-size: 12px;
}
.fm-hit b {
  color: var(--accent);
}
.fm-hit code {
  font-size: 13px;
  overflow-wrap: anywhere;
  white-space: pre-wrap;
  color: var(--text-main);
}
.fm-hit mark {
  background: color-mix(in srgb, var(--accent) 35%, transparent);
  color: inherit;
  border-radius: 2px;
}
.fm-filters {
  flex: 0 0 auto;
}
.fm-filters .seg-btn {
  padding: 6px 14px;
}
.fm-count {
  opacity: 0.7;
  font-variant-numeric: tabular-nums;
  margin-left: 3px;
}
.fm-hint {
  font-size: 12px;
  color: var(--text-muted);
  margin: 0;
  padding: 0 24px 14px;
  line-height: 1.45;
}

.fm-body {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  padding: 0 24px 22px;
}
.fm-list {
  display: flex;
  flex-direction: column;
  gap: 7px;
}
.fm-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  width: 100%;
  text-align: left;
  padding: 13px 18px;
  border-radius: 10px;
  background: var(--bg-panel);
  border: 1px solid var(--border-input);
  cursor: pointer;
  transition:
    border-color 0.15s,
    background 0.15s;
}
.fm-row:hover {
  border-color: var(--accent);
  background: color-mix(in srgb, var(--accent) 9%, var(--bg-panel));
}
.fm-name {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: 13.5px;
}
.fm-dir {
  color: var(--text-muted);
}
.fm-leaf {
  color: var(--text-main);
  font-weight: 600;
}
.fm-meta {
  flex: 0 0 auto;
  display: inline-flex;
  align-items: center;
  gap: 14px;
}
.fm-prog {
  font-size: 12px;
  color: var(--text-secondary);
  font-variant-numeric: tabular-nums;
}
.fm-badge {
  font-size: 10px;
  font-weight: 700;
  text-transform: uppercase;
  letter-spacing: 0.5px;
  padding: 4px 11px;
  border-radius: 999px;
  white-space: nowrap;
}
.fm-extracted {
  color: #3fae6a;
  background: rgba(63, 174, 106, 0.15);
}
.fm-empty {
  color: #eab308;
  background: rgba(234, 179, 8, 0.16);
}
.fm-lang {
  color: var(--text-secondary);
  background: color-mix(in srgb, var(--text-secondary) 16%, transparent);
}

.source-status {
  flex: 1;
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 10px;
  padding: 40px 24px;
  text-align: center;
  color: var(--text-muted);
}
.src-spinner {
  width: 16px;
  height: 16px;
  border: 2px solid color-mix(in srgb, var(--text-muted) 35%, transparent);
  border-top-color: var(--accent);
  border-radius: 50%;
  animation: spin 1s linear infinite;
  display: inline-block;
}
</style>
