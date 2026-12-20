import { FocusUtils } from '/shared/utils/FocusUtils.js'

@Service
export default class PopupService {
  static _CLOSED = ''
  static _ITEM = 'item'
  static _FOLDER = 'folder'
  static _MENU_WIDTH = 240
  static _MENU_HEIGHT = 474
  static _EDGE = 8
  static _MENU = '.finder-context'
  static _ITEMS = '.finder-context-item:not(:disabled)'
  static _NO_ROW = /** @type {ItemRow} */ ({ name: '', path: '', folder: false, opens: false, downloadUrl: '', canVersion: false })
  static _CHOSEN = '.finder-browser [aria-selected="true"]'
  static _ICONS = ':is(button, a)[aria-label]'
  static _LABEL = 'aria-label'
  static _TOUCH = 'touch'
  static _KEYBOARD = ':focus-visible'
  static _ROOM = 128
  static _HEIGHT = 48
  static _GAP = 6

  applicationEventPublisher
  kind = ''
  place = ''
  onItem = false
  onFolderItem = false
  opens = false
  itemName = ''
  itemPath = ''
  downloadUrl = ''
  canVersion = false
  /** @type {Window | null} */
  _page = null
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

  /**
   * @param {MouseEvent} event
   * @param {ItemRow} row
   */
  openOnItem(event, row) {
    this._take(true, row)
    this._open(event, PopupService._ITEM)
    /** @type {MenuTarget} */
    const target = { name: row.name }
    this.applicationEventPublisher.publishEvent(target, false)
  }

  /** @param {MouseEvent} event */
  openOnFolder(event) {
    this._take(false, PopupService._NO_ROW)
    this._open(event, PopupService._FOLDER)
  }

  /** @param {Event | null} event */
  close(event) {
    this.kind = PopupService._CLOSED
  }

  /** @param {KeyboardEvent} event */
  dismiss(event) {
    this.close(event)
    FocusUtils.now(/** @type {Window} */ (this._page), PopupService._CHOSEN)
  }

  /** @param {KeyboardEvent} event */
  next(event) {
    PopupService._move(event, 1)
  }

  /** @param {KeyboardEvent} event */
  previous(event) {
    PopupService._move(event, -1)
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
    return event.pointerType === PopupService._TOUCH ? null : icon
  }

  /**
   * @param {HTMLElement | null} icon
   * @returns {HTMLElement | null}
   */
  _whenKeyboard(icon) {
    return icon?.matches(PopupService._KEYBOARD) ? icon : null
  }

  /**
   * @param {Event} event
   * @returns {HTMLElement | null}
   */
  _iconOf(event) {
    const target = /** @type {Element | null} */ (event.target)
    const icon = /** @type {HTMLElement | null | undefined} */ (target?.closest?.(PopupService._ICONS))
    return icon?.innerText.includes(PopupService._textOf(icon)) === false ? icon : null
  }

  /**
   * @param {HTMLElement | null} icon
   * @returns {Hint | null}
   */
  _hintOf(icon) {
    return icon && PopupService._placed(icon, icon.getBoundingClientRect())
  }

  /**
   * @param {HTMLElement} icon
   * @param {DOMRect} box
   * @returns {Hint}
   */
  static _placed(icon, box) {
    const page = icon.ownerDocument.documentElement
    const side = PopupService._sideOf(box, page.clientWidth)
    const edge = PopupService._edgeOf(box, page.clientHeight)
    const across = { start: box.left, middle: box.left + box.width / 2, end: box.right }[side]
    const down = { below: box.bottom + PopupService._GAP, above: box.top - PopupService._GAP }[edge]
    return { text: PopupService._textOf(icon), side, edge, style: `left: ${across}px; top: ${down}px` }
  }

  /**
   * @param {HTMLElement} icon
   * @returns {string}
   */
  static _textOf(icon) {
    return icon.getAttribute(PopupService._LABEL) ?? ''
  }

  /**
   * @param {DOMRect} box
   * @param {number} width
   * @returns {Hint['side']}
   */
  static _sideOf(box, width) {
    /** @type {[Hint['side'], boolean][]} */
    const sides = [['start', box.left < PopupService._ROOM], ['end', box.right > width - PopupService._ROOM]]
    const near = sides.find(([, isNear]) => isNear)
    return near?.[0] ?? 'middle'
  }

  /**
   * @param {DOMRect} box
   * @param {number} height
   * @returns {Hint['edge']}
   */
  static _edgeOf(box, height) {
    return box.bottom > height - PopupService._HEIGHT ? 'above' : 'below'
  }

  /**
   * @param {boolean} onItem
   * @param {ItemRow} row
   */
  _take(onItem, row) {
    this.onItem = onItem
    this.onFolderItem = row.folder
    this.opens = row.opens
    this.itemName = row.name
    this.itemPath = row.path
    this.downloadUrl = row.downloadUrl
    this.canVersion = row.canVersion
  }

  /**
   * @param {MouseEvent} event
   * @param {string} kind
   */
  _open(event, kind) {
    this.kind = kind
    this._page = /** @type {Window} */ (event.view)
    this.place = PopupService._placeOf(PopupService._pointOf(event))
    FocusUtils.soon(/** @type {Window} */ (event.view), PopupService._ITEMS)
  }

  /**
   * @param {MouseEvent} event
   * @returns {MenuPoint}
   */
  static _pointOf(event) {
    const view = /** @type {Window} */ (event.view)
    const size = { width: view.innerWidth, height: view.innerHeight }
    if (event.clientX + event.clientY > 0) return { x: event.clientX, y: event.clientY, ...size }
    const box = /** @type {Element} */ (event.target).getBoundingClientRect()
    return { x: box.left, y: box.bottom, ...size }
  }

  /**
   * @param {MenuPoint} point
   * @returns {string}
   */
  static _placeOf(point) {
    const left = PopupService._inside(point.x, point.width - PopupService._MENU_WIDTH)
    const top = PopupService._inside(point.y, point.height - PopupService._MENU_HEIGHT)
    return `left: ${left}px; top: ${top}px`
  }

  /**
   * @param {number} value
   * @param {number} room
   * @returns {number}
   */
  static _inside(value, room) {
    return Math.max(PopupService._EDGE, Math.min(value, room - PopupService._EDGE))
  }

  /**
   * @param {KeyboardEvent} event
   * @param {number} step
   */
  static _move(event, step) {
    const item = /** @type {HTMLElement} */ (event.target)
    const menu = /** @type {Element} */ (item.closest(PopupService._MENU))
    const items = /** @type {HTMLElement[]} */ (Array.from(menu.querySelectorAll(PopupService._ITEMS)))
    const index = items.indexOf(item)
    items[(index + step + items.length) % items.length].focus()
  }
}
