<template>
  <div class="audio-transport">
    <button
      :disabled="!canSkip"
      :title="t('audio_prev')"
      :aria-label="t('audio_prev')"
      @click="emit('skip', -1)"
    >
      <Icon name="previous" />
    </button>
    <button class="play" :title="playLabel" :aria-label="playLabel" @click="emit('toggle')">
      <Icon :name="playing ? 'pause' : 'play'" :size="17" />
    </button>
    <button
      :disabled="!canSkip"
      :title="t('audio_next')"
      :aria-label="t('audio_next')"
      @click="emit('skip', 1)"
    >
      <Icon name="next" />
    </button>
    <div class="timeline">
      <div class="track-meta">
        <button
          class="filename"
          :title="t('audio_locate') + ' · ' + path"
          aria-live="polite"
          @click="emit('locate')"
        >
          {{ getFileName(path) }}
        </button>
        <span class="clock"
          >{{ formatTime(position) }} / {{ duration ? formatTime(duration) : '–:––' }}</span
        >
      </div>
      <input
        type="range"
        min="0"
        :max="duration"
        step="0.1"
        :value="position"
        :disabled="!duration"
        :aria-label="t('audio_seek')"
        :aria-valuetext="formatTime(position)"
        @input="emit('seek', $event.target.valueAsNumber)"
      />
    </div>
  </div>
</template>

<script setup>
import { computed, ref, watch } from 'vue'
import { t } from '../locales.js'
import { getFileName } from '../store.js'
import Icon from './Icon.vue'

const props = defineProps({
  player: { type: HTMLAudioElement, required: true },
  path: { type: String, required: true },
  canSkip: Boolean,
})
const emit = defineEmits(['skip', 'toggle', 'locate', 'seek'])
const duration = ref(0)
const position = ref(0)
const playing = ref(false)
const playLabel = computed(() => t(playing.value ? 'audio_pause' : 'audio_play'))

// Keep frequent timeline updates local to the transport, not the entire gallery.
watch(
  () => props.player,
  (player, _, onCleanup) => {
    function sync() {
      duration.value = Number.isFinite(player.duration) ? player.duration : 0
      position.value = player.currentTime
      playing.value = !player.paused && !player.ended
    }
    const events = [
      'play',
      'pause',
      'timeupdate',
      'durationchange',
      'seeking',
      'ended',
      'emptied',
      'error',
    ]
    for (const name of events) player.addEventListener(name, sync)
    sync()
    onCleanup(() => {
      for (const name of events) player.removeEventListener(name, sync)
    })
  },
  { immediate: true },
)

function formatTime(seconds) {
  return Math.floor(seconds / 60) + ':' + String(Math.floor(seconds % 60)).padStart(2, '0')
}
</script>

<style scoped>
.audio-transport {
  display: flex;
  align-items: center;
  flex: 1 1 310px;
  gap: 3px;
  min-width: 0;
  max-width: 640px;
  margin-inline: auto;
}
.audio-transport > button {
  display: grid;
  place-items: center;
  background: transparent;
  color: var(--text-secondary);
  border: none;
  border-radius: 50%;
  width: 28px;
  height: 28px;
  padding: 0;
  cursor: pointer;
  flex: none;
}
.audio-transport > button:hover:enabled {
  color: var(--text-main);
  background: var(--btn-sec-hover);
}
button:disabled {
  opacity: 0.4;
  cursor: default;
}
.audio-transport > .play {
  background: var(--accent);
  color: var(--accent-contrast);
  width: 32px;
  height: 32px;
}
.audio-transport > .play:hover:enabled {
  background: var(--accent-hover);
  color: var(--accent-contrast);
}
.timeline {
  flex: 1;
  min-width: 0;
  margin-inline: 8px;
}
.track-meta {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 8px;
  font-size: 12px;
}
.filename {
  min-width: 0;
  padding: 0;
  border: none;
  background: transparent;
  color: inherit;
  cursor: pointer;
  font: inherit;
  font-weight: 600;
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
}
.filename:is(:hover, :focus-visible) {
  color: var(--accent);
  text-decoration: underline;
}
.clock {
  flex: none;
  color: var(--text-secondary);
  font-size: 11px;
  font-variant-numeric: tabular-nums;
}
input {
  display: block;
  width: 100%;
  height: 16px;
  margin: 3px 0 0;
  accent-color: var(--accent);
  cursor: pointer;
}
</style>
