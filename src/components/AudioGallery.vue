<template>
  <div class="gallery-workspace">
    <aside class="sidebar media-sidebar">
      <div class="sidebar-title">{{ t('folders') }}</div>
      <div class="sidebar-list">
        <div
          class="sidebar-item media-folder-item"
          :class="{ active: audioSelectedFolder === '' }"
          @click="audioSelectedFolder = ''"
        >
          <span class="folder-name">{{ t('all_folders') }}</span>
        </div>
        <div
          class="sidebar-item media-folder-item"
          :class="{ active: audioSelectedFolder === '/', 'is-faded': hiddenFolders.includes('/') }"
          @click="audioSelectedFolder = '/'"
        >
          <span class="folder-name">{{ t('root_folder') }}</span>
          <button
            class="icon-text-btn folder-eye-btn"
            @click.stop="toggleHideFolder('/')"
            :title="hiddenFolders.includes('/') ? t('btn_show') : t('btn_hide')"
          >
            <Icon :name="hiddenFolders.includes('/') ? 'eye-off' : 'eye'" />
          </button>
        </div>
        <div
          class="sidebar-item media-folder-item"
          v-for="f in audioFolders"
          :key="f"
          :class="{ active: audioSelectedFolder === f, 'is-faded': hiddenFolders.includes(f) }"
          @click="audioSelectedFolder = f"
        >
          <span class="folder-name" :title="f">{{ f }}</span>
          <button
            class="icon-text-btn folder-eye-btn"
            @click.stop="toggleHideFolder(f)"
            :title="hiddenFolders.includes(f) ? t('btn_show') : t('btn_hide')"
          >
            <Icon :name="hiddenFolders.includes(f) ? 'eye-off' : 'eye'" />
          </button>
        </div>
      </div>
    </aside>

    <main class="media-main audio-main">
      <div class="gallery-header audio-header">
        <h2>
          {{ t('audio') }}
          <span
            style="color: var(--text-muted); font-weight: normal; font-size: 14px; margin-left: 5px"
            >› {{ audioSelectedFolder === '' ? t('all_folders') : audioSelectedFolder }}</span
          >
        </h2>
        <AudioTransport
          v-if="current"
          :player="current.player"
          :path="current.track.rel_path"
          :can-skip="filteredAudio.length > 1 || (filteredAudio.length === 1 && currentIndex < 0)"
          @skip="skipTrack"
          @toggle="togglePlayback"
          @seek="seekTrack"
          @locate="locateTrack"
        />
        <div class="gallery-actions">
          <div class="audio-volume" :title="t('volume')">
            <button
              class="icon-text-btn"
              @click="toggleMute"
              :title="audioVolume === 0 ? t('volume_unmute') : t('volume_mute')"
            >
              <Icon :name="audioVolume === 0 ? 'volume-x' : 'volume'" :size="18" />
            </button>
            <input
              type="range"
              min="0"
              max="1"
              step="0.01"
              v-model.number="audioVolume"
              class="audio-volume-range"
            />
            <span class="audio-volume-val">{{ Math.round(audioVolume * 100) }}%</span>
          </div>
          <label
            class="toggle-hidden"
            style="margin: 0; align-items: center; display: flex"
            v-if="hiddenAudio.length > 0 || hiddenFolders.length > 0"
          >
            <input type="checkbox" v-model="showHiddenMedia" />
            {{ t('show_hidden') }}
          </label>
          <input
            type="text"
            v-model="audioSearch"
            :placeholder="t('search_placeholder')"
            class="search-input"
          />
        </div>
      </div>

      <div v-if="isAudioLoading" class="gallery-loading" style="padding: 30px; text-align: center">
        <p>{{ t('loading_audio') }}</p>
      </div>

      <div v-else class="gallery-scroll-container">
        <div
          class="gallery-grid"
          style="grid-template-columns: repeat(auto-fill, minmax(320px, 1fr))"
        >
          <div
            class="gallery-card"
            v-for="(aud, index) in renderedAudio"
            v-show="index < paginatedAudio.length"
            :key="aud.rel_path"
            style="min-height: auto"
            :data-relpath="aud.rel_path"
            :class="{
              'current-track': current?.track === aud,
              'is-hidden': hiddenAudio.includes(aud.rel_path),
              'drag-over': dragOverPath === aud.rel_path,
            }"
          >
            <div
              style="
                padding: 15px 15px 10px;
                background: var(--bg-panel);
                border-bottom: 1px solid var(--border-main);
                text-align: center;
                position: relative;
              "
            >
              <audio
                ref="players"
                :data-path="aud.rel_path"
                controls
                controlsList="nodownload"
                :src="getAudioSrc(aud)"
                @play="onAudioPlay($event, aud)"
                @volumechange="onAudioVolumeChange"
                style="width: 100%; height: 36px; outline: none"
              ></audio>
              <div
                v-if="aud.is_translated"
                class="status-badge status-done img-badge"
                style="position: absolute; top: 10px; right: 10px; margin: 0"
              >
                {{ t('status_translated') }}
              </div>
            </div>
            <div
              style="
                padding: 12px;
                background: var(--bg-app);
                border-bottom: 1px solid var(--border-main);
                flex: 1;
                display: flex;
                flex-direction: column;
              "
            >
              <div
                v-if="aud.mapped_text"
                style="
                  display: flex;
                  flex-direction: column;
                  gap: 8px;
                  flex: 1;
                  justify-content: center;
                "
              >
                <div
                  style="
                    font-size: 13px;
                    font-weight: 500;
                    color: var(--text-main);
                    font-style: italic;
                    background: var(--bg-base);
                    padding: 8px 10px;
                    border-radius: 6px;
                    border-left: 3px solid var(--accent);
                    line-height: 1.4;
                  "
                >
                  {{ aud.mapped_text }}
                </div>
                <div
                  style="
                    font-size: 11px;
                    color: var(--text-muted);
                    font-weight: 600;
                    display: flex;
                    align-items: center;
                    gap: 5px;
                    min-width: 0;
                  "
                  :title="aud.mapped_script"
                >
                  <Icon name="file" :size="12" />
                  <span style="overflow: hidden; text-overflow: ellipsis; white-space: nowrap">{{
                    aud.mapped_script
                  }}</span>
                </div>
              </div>
              <div
                v-else
                style="
                  display: flex;
                  align-items: center;
                  justify-content: center;
                  height: 100%;
                  opacity: 0.6;
                "
              >
                <span style="font-size: 12px; color: var(--text-muted); font-style: italic">{{
                  t('audio_unmapped')
                }}</span>
              </div>
            </div>
            <div class="gallery-card-info" style="border-top: none">
              <div class="img-path" style="margin-bottom: 4px" :title="aud.rel_path">
                {{ aud.rel_path }}
              </div>
              <div class="card-actions">
                <button
                  class="icon-text-btn import-btn"
                  @click="importAudioDialog(aud)"
                  :title="`${t('btn_translate')} (Import)`"
                >
                  <Icon name="download" />
                </button>
                <button
                  class="icon-text-btn"
                  @click="toggleHideAudio(aud.rel_path)"
                  :title="hiddenAudio.includes(aud.rel_path) ? t('btn_show') : t('btn_hide')"
                >
                  <Icon :name="hiddenAudio.includes(aud.rel_path) ? 'eye-off' : 'eye'" />
                </button>
                <button
                  v-if="aud.is_translated"
                  class="icon-text-btn"
                  style="color: var(--error-text)"
                  @click="revertAudio(aud)"
                  :title="t('revert_audio')"
                >
                  <Icon name="undo" />
                </button>
                <button
                  class="icon-text-btn"
                  @click="openImgFolder(aud.original_path)"
                  :title="t('open_folder')"
                >
                  <Icon name="folder" />
                </button>
              </div>
            </div>
          </div>
        </div>

        <div
          v-if="filteredAudio.length === 0"
          style="text-align: center; color: var(--text-muted); padding: 40px"
        >
          {{ t('no_audio_found') }}
        </div>

        <div v-if="audioTotalPages > 1" class="pagination-container">
          <button
            class="btn btn-secondary"
            :disabled="audioCurrentPage === 1"
            @click="audioCurrentPage = 1"
          >
            «
          </button>
          <button
            class="btn btn-secondary"
            :disabled="audioCurrentPage === 1"
            @click="audioCurrentPage--"
          >
            ‹
          </button>
          <span class="pagination-info"
            >{{ t('page') }}
            <input
              type="number"
              v-model.lazy="audioCurrentPage"
              min="1"
              :max="audioTotalPages"
              class="page-input"
              @change="validateAudioPage"
            />
            {{ t('out_of') }} {{ audioTotalPages }}</span
          >
          <button
            class="btn btn-secondary"
            :disabled="audioCurrentPage === audioTotalPages"
            @click="audioCurrentPage++"
          >
            ›
          </button>
          <button
            class="btn btn-secondary"
            :disabled="audioCurrentPage === audioTotalPages"
            @click="audioCurrentPage = audioTotalPages"
          >
            »
          </button>
        </div>
      </div>
    </main>
  </div>
</template>

<script setup>
import {
  ref,
  shallowRef,
  defineAsyncComponent,
  computed,
  watch,
  onMounted,
  onBeforeUnmount,
  onUnmounted,
  nextTick,
} from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { convertFileSrc } from '@tauri-apps/api/core'
import { getCurrentWebview } from '@tauri-apps/api/webview'
import { open as openDialog } from '@tauri-apps/plugin-dialog'
import { t } from '../locales.js'
import Icon from './Icon.vue'
import {
  projectPath,
  targetLang,
  hiddenAudio,
  hiddenFolders,
  showHiddenMedia,
  showMsg,
  getFolderFromPath,
} from '../store.js'

const AudioTransport = defineAsyncComponent(() => import('./AudioTransport.vue'))
const audioFiles = ref([])
const audioSearch = ref('')
const audioSelectedFolder = ref('')
const audioCurrentPage = ref(1)
const audioItemsPerPage = 100
const isAudioLoading = ref(false)
const players = shallowRef([])
const current = shallowRef(null)

// --- Единая громкость для всех плееров (синхронизируется в обе стороны, хранится в localStorage) ---
const VOLUME_KEY = 'renforge_audio_volume'
function loadVolume() {
  const v = parseFloat(localStorage.getItem(VOLUME_KEY))
  return isNaN(v) || v < 0 || v > 1 ? 1 : v
}
const audioVolume = ref(loadVolume())
let lastNonZeroVolume = audioVolume.value > 0 ? audioVolume.value : 1

// Применяет текущую громкость ко всем плеерам на странице. Сравнение по допуску, чтобы
// не гонять лишние присваивания и не зацикливать событие volumechange.
function applyVolumeToAll() {
  players.value.forEach((a) => {
    if (Math.abs(a.volume - audioVolume.value) > 0.001) a.volume = audioVolume.value
    a.muted = audioVolume.value === 0
  })
}

watch(audioVolume, (v) => {
  if (v > 0) lastNonZeroVolume = v
  localStorage.setItem(VOLUME_KEY, String(v))
  applyVolumeToAll()
})

function toggleMute() {
  audioVolume.value = audioVolume.value === 0 ? lastNonZeroVolume : 0
}

// Штатный регулятор громкости конкретного плеера изменил значение → поднимаем его в общий
// ползунок (watch затем разольёт по остальным плеерам). Допуск гасит обратную волну событий.
function onAudioVolumeChange(e) {
  const v = e.target.muted ? 0 : e.target.volume
  if (Math.abs(v - audioVolume.value) > 0.005) audioVolume.value = v
}

// --- Drag&drop аудиофайлов из ОС ---
const dragOverPath = ref(null)
const AUDIO_EXTS = ['ogg', 'mp3', 'wav']
let unlistenDrop = null

function cardPathAtPoint(pos) {
  if (!pos) return null
  const dpr = window.devicePixelRatio || 1
  const el = document.elementFromPoint(pos.x / dpr, pos.y / dpr)
  const card = el && el.closest ? el.closest('.gallery-card') : null
  return card ? card.getAttribute('data-relpath') : null
}

async function importDroppedAudio(relPath, sourceFilePath) {
  const aud = audioFiles.value.find((a) => a.rel_path === relPath)
  if (!aud) return
  const ext = (sourceFilePath.split('.').pop() || '').toLowerCase()
  if (!AUDIO_EXTS.includes(ext)) {
    showMsg('error', t('drop_not_audio'))
    return
  }
  try {
    const translated_path = await invoke('import_localized_audio', {
      projectPath: projectPath.value,
      targetLang: targetLang.value,
      relPath,
      sourceFilePath,
    })
    aud.is_translated = true
    aud.translated_path = translated_path
    showMsg('success', t('audio_copied'))
  } catch (e) {
    showMsg('error', e.toString())
  }
}

watch([audioSearch, audioSelectedFolder], () => {
  audioCurrentPage.value = 1
})
// Перезагружаем список аудио при смене проекта/языка, даже если вкладка не переоткрывалась.
watch([projectPath, targetLang], () => {
  resetPlayback()
  audioCurrentPage.value = 1
  loadAudio()
})

function resetPlayback() {
  current.value?.player.pause()
  current.value = null
}
onBeforeUnmount(resetPlayback)

onMounted(() => {
  loadAudio()
  getCurrentWebview()
    .onDragDropEvent((event) => {
      const p = event.payload
      if (p.type === 'drop') {
        const relPath = cardPathAtPoint(p.position)
        dragOverPath.value = null
        if (relPath && p.paths && p.paths.length) importDroppedAudio(relPath, p.paths[0])
      } else if (p.type === 'leave' || p.type === 'cancelled') {
        dragOverPath.value = null
      } else {
        dragOverPath.value = cardPathAtPoint(p.position)
      }
    })
    .then((u) => {
      unlistenDrop = u
    })
    .catch(() => {})
})
onUnmounted(() => {
  if (unlistenDrop) {
    unlistenDrop()
    unlistenDrop = null
  }
})

const audioFolders = computed(() => {
  const folders = new Set()
  audioFiles.value.forEach((aud) => {
    folders.add(getFolderFromPath(aud.rel_path))
  })
  return Array.from(folders)
    .sort()
    .filter((f) => f !== '/')
})

async function loadAudio() {
  if (!projectPath.value) return
  isAudioLoading.value = true
  try {
    audioFiles.value = await invoke('get_audio_list', {
      projectPath: projectPath.value,
      targetLang: targetLang.value,
    })
  } catch (e) {
    showMsg('error', e.toString())
  } finally {
    isAudioLoading.value = false
  }
}

function matchesSearch(track, query) {
  return (
    track.rel_path.toLowerCase().includes(query) || track.mapped_text?.toLowerCase().includes(query)
  )
}

const filteredAudio = computed(() => {
  let result = audioFiles.value
  if (!showHiddenMedia.value) {
    result = result.filter(
      (aud) =>
        !hiddenAudio.value.includes(aud.rel_path) &&
        !hiddenFolders.value.includes(getFolderFromPath(aud.rel_path)),
    )
  }
  if (audioSelectedFolder.value) {
    result =
      audioSelectedFolder.value === '/'
        ? result.filter((aud) => !aud.rel_path.includes('/'))
        : result.filter((aud) => getFolderFromPath(aud.rel_path) === audioSelectedFolder.value)
  }
  if (audioSearch.value) {
    const q = audioSearch.value.toLowerCase()
    result = result.filter((track) => matchesSearch(track, q))
  }
  return result
})

const audioTotalPages = computed(
  () => Math.ceil(filteredAudio.value.length / audioItemsPerPage) || 1,
)
const paginatedAudio = computed(() => {
  const start = (audioCurrentPage.value - 1) * audioItemsPerPage
  return filteredAudio.value.slice(start, start + audioItemsPerPage)
})

// Keep the active audio element mounted when its card leaves the filtered page.
const renderedAudio = computed(() => {
  const page = paginatedAudio.value
  const track = current.value?.track
  return track && !page.includes(track) ? [...page, track] : page
})
const currentIndex = computed(() => filteredAudio.value.indexOf(current.value?.track))
watch(audioTotalPages, validateAudioPage)

async function skipTrack(direction) {
  const list = filteredAudio.value
  if (!list.length) return
  const index = currentIndex.value
  const next =
    index < 0
      ? direction > 0
        ? 0
        : list.length - 1
      : (index + direction + list.length) % list.length
  const track = list[next]
  audioCurrentPage.value = Math.floor(next / audioItemsPerPage) + 1
  await nextTick()
  const player = players.value.find((el) => el.dataset.path === track.rel_path)
  if (!player) return
  current.value?.player.pause()
  current.value = { player, track }
  player.currentTime = 0
  player.closest('.gallery-card')?.scrollIntoView({ block: 'nearest' })
  await playTrack(player)
}

async function playTrack(player) {
  try {
    await player.play()
  } catch (error) {
    if (error.name !== 'AbortError') showMsg('error', t('audio_play_failed'))
  }
}

function togglePlayback() {
  const { player } = current.value
  if (player.paused) playTrack(player)
  else player.pause()
}

function seekTrack(seconds) {
  current.value.player.currentTime = seconds
}

async function locateTrack() {
  const { track, player } = current.value
  const folder = getFolderFromPath(track.rel_path)
  if (audioSelectedFolder.value && audioSelectedFolder.value !== folder)
    audioSelectedFolder.value = folder
  if (!matchesSearch(track, audioSearch.value.toLowerCase())) audioSearch.value = ''
  if (hiddenAudio.value.includes(track.rel_path) || hiddenFolders.value.includes(folder)) {
    showHiddenMedia.value = true
  }
  // Let the filter watchers reset pagination before selecting the destination page.
  await nextTick()
  if (current.value?.player !== player || currentIndex.value < 0) return
  audioCurrentPage.value = Math.floor(currentIndex.value / audioItemsPerPage) + 1
  await nextTick()
  player.closest('.gallery-card')?.scrollIntoView({
    block: 'center',
    behavior: window.matchMedia('(prefers-reduced-motion: reduce)').matches ? 'instant' : 'smooth',
  })
}

// Новые отрендеренные плееры (пагинация/фильтр/смена страницы) получают текущую громкость.
watch(paginatedAudio, () => {
  nextTick(applyVolumeToAll)
})

function validateAudioPage() {
  let p = parseInt(audioCurrentPage.value)
  if (isNaN(p) || p < 1) p = 1
  if (p > audioTotalPages.value) p = audioTotalPages.value
  audioCurrentPage.value = p
}

function getAudioSrc(aud) {
  const path = aud.is_translated && aud.translated_path ? aud.translated_path : aud.original_path
  return convertFileSrc(path)
}

// Одновременно играет только один плеер: при старте паузим все остальные
function onAudioPlay(e, track) {
  if (e.target.paused) return
  if (current.value?.player !== e.target) current.value?.player.pause()
  current.value = { player: e.target, track }
  e.target.volume = audioVolume.value
  e.target.muted = audioVolume.value === 0
}

function toggleHideFolder(folder) {
  if (hiddenFolders.value.includes(folder))
    hiddenFolders.value = hiddenFolders.value.filter((f) => f !== folder)
  else hiddenFolders.value.push(folder)
}

function toggleHideAudio(relPath) {
  if (hiddenAudio.value.includes(relPath))
    hiddenAudio.value = hiddenAudio.value.filter((p) => p !== relPath)
  else hiddenAudio.value.push(relPath)
}

async function importAudioDialog(aud) {
  try {
    const selected = await openDialog({
      multiple: false,
      filters: [{ name: 'Audio', extensions: ['ogg', 'mp3', 'wav'] }],
    })
    if (selected) {
      const translated_path = await invoke('import_localized_audio', {
        projectPath: projectPath.value,
        targetLang: targetLang.value,
        relPath: aud.rel_path,
        sourceFilePath: selected,
      })
      aud.is_translated = true
      aud.translated_path = translated_path
      showMsg('success', t('audio_copied'))
    }
  } catch (e) {
    showMsg('error', e.toString())
  }
}

async function revertAudio(aud) {
  if (!confirm(t('confirm_audio_revert'))) return
  try {
    await invoke('delete_localized_audio', {
      projectPath: projectPath.value,
      targetLang: targetLang.value,
      relPath: aud.rel_path,
    })
    aud.is_translated = false
    aud.translated_path = null
    showMsg('success', t('audio_reverted'))
  } catch (e) {
    showMsg('error', e.toString())
  }
}

async function openImgFolder(path) {
  try {
    await invoke('open_in_explorer', { path })
  } catch (e) {
    showMsg('error', e.toString())
  }
}
</script>

<style scoped>
.audio-main {
  container-type: inline-size;
}
.audio-header {
  gap: 12px;
  flex-wrap: wrap;
}
.audio-header h2 {
  min-width: 0;
  max-width: 24%;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.gallery-actions {
  display: flex;
  align-items: center;
  gap: 12px;
  margin-left: auto;
}
.gallery-actions .search-input {
  width: clamp(145px, 20cqw, 250px);
  padding: 8px 15px;
}
.audio-volume-range {
  width: clamp(64px, 10cqw, 110px);
}
.gallery-card.current-track {
  border-color: var(--accent);
  box-shadow: inset 0 0 0 1px var(--accent);
}
@container (width > 920px) {
  .audio-header:has(.audio-transport) {
    /* Align with the window tabs, accounting for the folder sidebar on the left. */
    --player-width: clamp(300px, 100vw - 1100px, 640px);
    --edge: 25px;
    --gap: 12px;
    display: grid;
    padding-inline: var(--edge);
    gap: var(--gap);
    grid-template-columns:
      minmax(0, 1fr) var(--player-width)
      minmax(max-content, calc(50vw - var(--player-width) / 2 - var(--edge) - var(--gap)));
  }
  .audio-header:has(.toggle-hidden) {
    --player-width: clamp(300px, 100vw - 1400px, 640px);
  }
  .audio-header h2 {
    max-width: 100%;
  }
  .audio-header .audio-transport {
    width: 100%;
  }
}
@container (max-width: 920px) {
  .audio-header .audio-transport {
    order: 1;
    flex-basis: 100%;
  }
  .audio-header h2 {
    max-width: 36%;
  }
}
@container (max-width: 1160px) {
  .audio-header:has(.toggle-hidden) {
    display: flex;
  }
  .audio-header:has(.toggle-hidden) .audio-transport {
    order: 1;
    flex-basis: 100%;
  }
}
</style>
