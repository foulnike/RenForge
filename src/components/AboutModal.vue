<template>
  <div class="modal-overlay" @click.self="close">
    <div class="modal-content about-modal">
      <div class="modal-header">
        <h2><img :src="appLogo" class="about-logo" alt="" /> {{ t('about_title') }}</h2>
        <button class="icon-close-btn" @click="close" :title="t('close')">
          <Icon name="x" :size="18" />
        </button>
      </div>

      <div class="about-body">
        <div class="about-app">
          <div class="about-app-head">
            <div class="about-app-name">
              <span class="logo-ren">Ren</span><span class="logo-forge">Forge</span>
              <span class="about-ver">v{{ APP_VERSION }}</span>
            </div>
            <button
              class="btn btn-secondary about-update-btn"
              @click="checkUpdates"
              :disabled="checking"
            >
              {{ checking ? t('app_update_checking') : t('app_update_check') }}
            </button>
          </div>
          <div class="about-app-sub">
            <a :href="repo" @click.prevent="openLink(repo)">GitHub</a>
            <span>© foulnike</span>
            <a :href="license" @click.prevent="openLink(license)">GPL-3.0</a>
            <a :href="'mailto:' + email" @click.prevent="openLink('mailto:' + email)">{{
              email
            }}</a>
          </div>
        </div>

        <div class="about-links">
          <a v-for="[key, url] in links" :key="key" :href="url" @click.prevent="openLink(url)">
            {{ t(key) }}
            <svg
              width="14"
              height="14"
              viewBox="0 0 16 16"
              fill="none"
              stroke="currentColor"
              stroke-width="1.5"
              stroke-linecap="round"
              stroke-linejoin="round"
              aria-hidden="true"
            >
              <path d="M4 12 12 4M4 4h8v8" />
            </svg>
          </a>
        </div>

        <details>
          <summary>{{ t('about_notices') }}</summary>
          <pre class="about-notices">{{ notices }}</pre>
        </details>
      </div>

      <div class="about-footer">
        <button class="btn btn-secondary" @click="openFolder">
          <Icon name="file" :size="14" /> {{ t('about_open_licenses') }}
        </button>
        <button class="btn btn-primary" @click="close">{{ t('close') }}</button>
      </div>
    </div>
  </div>
</template>

<script setup>
import { ref } from 'vue'
import { openUrl } from '@tauri-apps/plugin-opener'
import { version as APP_VERSION } from '../../package.json'
import notices from '../../src-tauri/licenses/THIRD_PARTY_NOTICES.txt?raw'
import { invoke } from '@tauri-apps/api/core'
import { resolveResource } from '@tauri-apps/api/path'
import { showAboutModal, showMsg } from '../store.js'
import { t } from '../locales.js'
import Icon from './Icon.vue'
import appLogo from '../assets/app-logo.png'
import { checkForAppUpdate } from '../updater.js'

const repo = 'https://github.com/foulnike/RenForge'
const email = 'foulnike@protonmail.com'
const main = repo + '/blob/main/'
const license = main + 'LICENSE'
const links = [
  ['about_docs', main + 'docs/README.md'],
  ['about_releases', repo + '/releases'],
  ['about_discussions', repo + '/discussions'],
  ['about_issues', repo + '/issues'],
  ['about_privacy', main + 'docs/PRIVACY.md'],
  ['about_terms', main + 'docs/TERMS.md'],
  ['about_security', main + 'SECURITY.md'],
  ['about_third_party', main + 'docs/THIRD-PARTY.md'],
]
const checking = ref(false)

async function openLink(url) {
  try {
    await openUrl(url)
  } catch (error) {
    showMsg('error', String(error))
  }
}

async function openFolder() {
  try {
    const dir = await resolveResource('licenses')
    await invoke('open_in_explorer', { path: dir })
  } catch (e) {
    showMsg('error', e && e.toString ? e.toString() : String(e))
  }
}

async function checkUpdates() {
  checking.value = true
  try {
    const update = await checkForAppUpdate({ interactive: true })
    if (!update) showMsg('success', t('app_update_latest'), 4000)
  } catch (e) {
    showMsg('error', t('app_update_failed'), 6000)
  } finally {
    checking.value = false
  }
}

function close() {
  showAboutModal.value = false
}
</script>

<style scoped>
.about-modal {
  width: 600px;
  max-width: 92vw;
  display: flex;
  flex-direction: column;
  max-height: 86vh;
}
.about-logo {
  width: 22px;
  height: 22px;
  border-radius: 5px;
  vertical-align: middle;
  margin-right: 4px;
}
.about-body {
  padding: 18px 20px;
  display: flex;
  flex-direction: column;
  gap: 14px;
  overflow-y: auto;
}
.about-app {
  display: flex;
  flex-direction: column;
  gap: 4px;
}
.about-app-head {
  display: flex;
  align-items: center;
  gap: 14px;
  justify-content: space-between;
  flex-wrap: wrap;
  min-height: 30px;
}
.about-app-name {
  display: inline-flex;
  align-items: center;
  height: 30px;
  font-size: 22px;
  line-height: 30px;
  font-weight: 800;
  letter-spacing: -0.02em;
}
.about-update-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  height: 30px;
  box-sizing: border-box;
  padding: 0 14px;
  white-space: nowrap;
}
.about-ver {
  margin-left: 5px;
  font-size: 13px;
  line-height: 1;
  font-weight: 700;
  color: var(--accent);
  align-self: center;
}
.about-app-sub {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 6px 14px;
  color: var(--text-secondary);
  font-size: 13px;
}
.about-app-sub a {
  color: var(--accent);
  text-decoration: none;
}
.about-app-sub a:hover {
  text-decoration: underline;
}
.about-links {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(min(230px, 100%), 1fr));
  gap: 8px;
}
.about-links a {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding: 10px 12px;
  color: var(--text-main);
  background: var(--bg-panel);
  border: 1px solid var(--border-main);
  border-radius: 8px;
  font-size: 13px;
  text-decoration: none;
}
.about-links svg {
  color: var(--text-muted);
  flex-shrink: 0;
}
.about-links a:is(:hover, :focus-visible) {
  border-color: var(--accent);
}
.about-links a:is(:hover, :focus-visible) svg,
summary:hover {
  color: var(--accent);
}
summary {
  color: var(--text-secondary);
  font-size: 13px;
  cursor: pointer;
}
.about-notices {
  margin: 10px 0 0;
  white-space: pre-wrap;
  word-break: break-word;
  font-family: ui-monospace, 'Cascadia Code', Consolas, monospace;
  font-size: 12px;
  line-height: 1.55;
  color: var(--code-text);
  background: var(--code-bg);
  border: 1px solid var(--border-input);
  border-radius: var(--radius-md, 8px);
  padding: 12px 14px;
}
.about-footer {
  flex-wrap: wrap;
  justify-content: space-between;
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 13px 20px;
  border-top: 1px solid var(--border-main);
  background: var(--bg-panel);
  border-bottom-left-radius: inherit;
  border-bottom-right-radius: inherit;
}
</style>
