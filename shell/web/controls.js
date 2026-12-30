// The game once more in words, unseen: for screen readers. The keyboard stays on the canvas, whose Tab is the game's.
const canvas = document.getElementById('picture'), box = document.getElementById('controls')
const told = document.createElement('div')
Object.assign(told.style, { position: 'fixed', width: '1px', height: '1px', overflow: 'hidden', clipPath: 'inset(50%)' })
told.setAttribute('role', 'status')
told.setAttribute('aria-atomic', 'false')
box.before(told)

let last = '', press = () => {}
box.addEventListener('click', (event) => {
  const button = event.target.closest('button')
  if (button && button.ariaDisabled !== 'true') press([...box.children].indexOf(button))
})

/** `controls`: one a line, left top width height kind name, kind 0 off, 1 on, 2 a link; `said`: one thing a line, a line that changes is read out; `size`: CSS pixels for a pixel of the picture; `use` presses the control of a line. */
export function show(controls, said, size, use) {
  press = use
  const now = `${size}\n${controls}\n\n${said}`
  if (now === last) return
  last = now
  const lines = controls ? controls.split('\n') : []
  // Buttons are kept and renamed, so a screen reader does not lose its place.
  while (box.children.length > lines.length) {
    if (box.lastChild === document.activeElement) canvas.focus()
    box.lastChild.remove()
  }
  lines.forEach((line, i) => {
    const [left, top, width, height, kind, ...name] = line.split(' ')
    const button = box.children[i] ?? box.appendChild(Object.assign(document.createElement('button'), { type: 'button', tabIndex: -1 }))
    Object.assign(button.style, { left: `${left * size}px`, top: `${top * size}px`, width: `${width * size}px`, height: `${height * size}px` })
    write(button, name.join(' '))
    button.ariaDisabled = kind === '0' ? 'true' : 'false'
    if (kind === '2') button.setAttribute('role', 'link')
    else button.removeAttribute('role')
  })
  said.split('\n').forEach((line, i) => write(told.children[i] ?? told.appendChild(document.createElement('p')), line))
  while (told.children.length > said.split('\n').length) told.lastChild.remove()
}

function write(element, text) {
  if (element.textContent !== text) element.textContent = text
}
