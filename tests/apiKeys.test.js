import test from 'node:test'
import assert from 'node:assert/strict'
import { migrateApiKey, defaultApiUrl } from '../src/apiKeys.js'

function legacyStorage() {
  const values = new Map([['renforge_api_key', 'test-only']])
  return { getItem: (name) => values.get(name) ?? null, removeItem: (name) => values.delete(name) }
}

test('migrate the old key once and remove it only after the native save', async () => {
  const storage = legacyStorage()
  await migrateApiKey(storage, async (command, args) => {
    assert.equal(command, 'set_api_key')
    assert.equal(args.baseUrl, defaultApiUrl)
    assert.equal(args.key, storage.getItem('renforge_api_key'))
  })
  assert.equal(storage.getItem('renforge_api_key'), null)
  await migrateApiKey(storage, () => assert.fail('unexpected second migration'))
})

test('failed credential store writes allow a later retry', async () => {
  const storage = legacyStorage()
  await assert.rejects(
    migrateApiKey(storage, async () => {
      throw new Error('unavailable')
    }),
  )
  assert.equal(storage.getItem('renforge_api_key'), 'test-only')
})
