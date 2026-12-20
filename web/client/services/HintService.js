@Service
export default class HintService {
  static _ICONS = ':is(button, a, w-icon-btn)[aria-label]'
  static _LABEL = 'aria-label'
  static _TOUCH = 'touch'
  static _KEYBOARD = ':focus-visible'
  static _ROOM = 128
  static _HEIGHT = 48
  static _GAP = 6

  /** @type {Hint | null} */
  hint = null

  /** @param {PointerEvent} event */
  point(event) {
    this.hint = this._hintOf(this._unlessTouched(event, this._iconOf(event)))
  }

  /** @param {FocusEvent} event */
  focus(event) {
    this.hint = this._hintOf(this._whenKeyboard(this._iconOf(event)))
  }

  /** @param {PointerEvent} event */
  leave(event) {
    this._hideWhen(event.relatedTarget === null)
  }

  /** @param {Event | null} event */
  hide(event) {
    this.hint = null
  }

  /** @param {boolean} gone */
  _hideWhen(gone) {
    if (gone) this.hint = null
  }

  /**
   * @param {PointerEvent} event
   * @param {HTMLElement | null} icon
   * @returns {HTMLElement | null}
   */
  _unlessTouched(event, icon) {
    return event.pointerType === HintService._TOUCH ? null : icon
  }

  /**
   * @param {HTMLElement | null} icon
   * @returns {HTMLElement | null}
   */
  _whenKeyboard(icon) {
    return icon?.matches(HintService._KEYBOARD) ? icon : null
  }

  /**
   * @param {Event} event
   * @returns {HTMLElement | null}
   */
  _iconOf(event) {
    const target = /** @type {Element | null} */ (event.target)
    const icon = /** @type {HTMLElement | null | undefined} */ (target?.closest?.(HintService._ICONS))
    return icon?.innerText.includes(HintService._textOf(icon)) === false ? icon : null
  }

  /**
   * @param {HTMLElement | null} icon
   * @returns {Hint | null}
   */
  _hintOf(icon) {
    return icon && HintService._placed(icon, icon.getBoundingClientRect())
  }

  /**
   * @param {HTMLElement} icon
   * @param {DOMRect} box
   * @returns {Hint}
   */
  static _placed(icon, box) {
    const page = icon.ownerDocument.documentElement
    const side = HintService._sideOf(box, page.clientWidth)
    const edge = HintService._edgeOf(box, page.clientHeight)
    const across = { start: box.left, middle: box.left + box.width / 2, end: box.right }[side]
    const down = { below: box.bottom + HintService._GAP, above: box.top - HintService._GAP }[edge]
    return { text: HintService._textOf(icon), side, edge, style: `left: ${across}px; top: ${down}px` }
  }

  /**
   * @param {HTMLElement} icon
   * @returns {string}
   */
  static _textOf(icon) {
    return icon.getAttribute(HintService._LABEL) ?? ''
  }

  /**
   * @param {DOMRect} box
   * @param {number} width
   * @returns {Hint['side']}
   */
  static _sideOf(box, width) {
    /** @type {[Hint['side'], boolean][]} */
    const sides = [['start', box.left < HintService._ROOM], ['end', box.right > width - HintService._ROOM]]
    const near = sides.find(([, isNear]) => isNear)
    return near?.[0] ?? 'middle'
  }

  /**
   * @param {DOMRect} box
   * @param {number} height
   * @returns {Hint['edge']}
   */
  static _edgeOf(box, height) {
    return box.bottom > height - HintService._HEIGHT ? 'above' : 'below'
  }
}
