import { strict as assert } from 'node:assert'
import test from 'node:test'
import { sourceLiterals } from '../src/sourceLiterals.js'

test('pick a quest caption without the other arguments or comments', () => {
  const line = `$ create_new_quest("Q6", "Meet Emily outside (morning)", "outside") # "ignore"`
  const [parts] = sourceLiterals([line])
  assert.equal(parts.map((p) => p.raw).join(''), line)
  assert.deepEqual(
    parts.filter((p) => p.value).map((p) => p.value),
    ['Q6', 'Meet Emily outside (morning)', 'outside'],
  )
})

test('decode escaped text while preserving raw strings and tags', () => {
  const line = String.raw`label("She said \"Hi\"\n[who]", r"\n", u'\u0410', "{b}#1{/b}", b"skip", f"{expr}", "")`
  const [parts] = sourceLiterals([line])
  assert.deepEqual(
    parts.filter((p) => p.value).map((p) => p.value),
    ['She said "Hi"\n[who]', '\\n', 'А', '{b}#1{/b}'],
  )
})

test('keep multiline positions, indentation, and closing-line arguments', () => {
  const lines = ['# "comment"', '    call_it("""First', '    second""", "Next")', '']
  const rows = sourceLiterals(lines)
  assert.deepEqual(
    rows.map((row) => row.map((p) => p.raw).join('')),
    lines,
  )
  assert.deepEqual(
    rows
      .flat()
      .filter((p) => p.value)
      .map((p) => [p.start, p.value]),
    [
      [2, 'First\n    second'],
      [2, 'First\n    second'],
      [3, 'Next'],
    ],
  )
})

test('source picks keep file context, sort by line and protect existing translations', async () => {
  globalThis.localStorage = { getItem: () => null, setItem() {} }
  const { currentFilePath, editorDirty, parsedBlocks } = await import('../src/store.js')
  const { addSourceStrings } = await import('../src/actions.js')
  currentFilePath.value = 'quests.rpy'
  parsedBlocks.value = [{ original: 'Status', translation: 'Статус', line_number: 4 }]
  const item = { text: 'Meet Emily outside (morning)', ln: 3, kind: 'ui' }
  assert.equal(
    addSourceStrings([
      { text: 'Done', ln: 5, kind: 'dialogue' },
      item,
      item,
      { ...item, text: 'Status' },
    ]),
    2,
  )
  assert.equal(editorDirty.value, true)
  assert.equal(addSourceStrings([item]), 0)
  const [picked, existing, last] = parsedBlocks.value
  assert.equal(picked.file_path, 'quests.rpy')
  assert.equal(picked.line_number, 3)
  assert.equal(picked.block_type, 'ui')
  assert.equal(last.block_type, 'dialogue')
  assert.equal(existing.translation, 'Статус')
  assert.match(picked.id, /^manual_source_/)
  currentFilePath.value = 'other.rpy'
  parsedBlocks.value = []
  assert.equal(addSourceStrings([item]), 1)
  assert.notEqual(parsedBlocks.value[0].id, picked.id)
})
