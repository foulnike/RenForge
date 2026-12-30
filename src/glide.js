// One moving highlight per group. Measure in local coordinates so page transitions
// and scrolling do not affect the target position.
const groups = new WeakMap()

function measure(group, active = group.querySelector(':scope > .active')) {
  groups.get(group).active = active
  if (!active) {
    group.removeAttribute('data-glide')
    return
  }
  if (!active.offsetWidth) return
  const { offsetLeft, offsetTop, offsetWidth, offsetHeight } = active
  group.style.setProperty('--glide-x', offsetLeft + 'px')
  group.style.setProperty('--glide-y', offsetTop + 'px')
  group.style.setProperty('--glide-width', offsetWidth + 'px')
  group.style.setProperty('--glide-height', offsetHeight + 'px')
  group.setAttribute('data-glide', '')
}

export default {
  mounted(group) {
    group.style.position = 'relative'
    const observer = new ResizeObserver(() => {
      if (groups.has(group)) measure(group)
    })
    groups.set(group, { observer })
    observer.observe(group)
    for (const button of group.children) observer.observe(button)
    measure(group)
  },
  updated(group) {
    const state = groups.get(group)
    const active = group.querySelector(':scope > .active')
    if (active !== state.active) measure(group, active)
  },
  unmounted(group) {
    groups.get(group).observer.disconnect()
    groups.delete(group)
  },
}
