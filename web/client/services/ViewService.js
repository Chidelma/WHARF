@Service
export default class ViewService {
  static _CLOSED = ''
  static _ICONS = 'icons'
  static _GRID_MODES = ['icons', 'list', 'tiles', 'content']
  /** @type {Record<ViewChoice['mode'], string>} */
  static _MODE_ICONS = {
    icons: 'M3 3h8v8H3zm10 0h8v8h-8zM3 13h8v8H3zm10 0h8v8h-8z',
    list: 'M3 4h3v3H3zm5 0h13v3H8zm-5 6.5h3v3H3zm5 0h13v3H8zM3 17h3v3H3zm5 0h13v3H8z',
    details: 'M3 4h18v3H3zm0 6.5h18v3H3zM3 17h18v3H3z',
    tiles: 'M3 4h7v7H3zm9 1h9v2h-9zm0 3h6v2h-6zm-9 5h7v7H3zm9 1h9v2h-9zm0 3h6v2h-6z',
    content: 'M3 4h5v7H3zm7 0h11v2H10zm0 4h8v2h-8zm-7 5h5v7H3zm7 0h11v2H10zm0 4h8v2h-8z',
    columns: 'M3 3h5v18H3zm6.5 0h5v18h-5zM16 3h5v18h-5z',
    gallery: 'M3 3h18v12H3zm0 14h5v4H3zm6.5 0h5v4h-5zM16 17h5v4h-5z',
  }
  static _SORT_KEYS = ['name', 'modified', 'kind', 'size']
  static _LEAST_WIDTH = 48
  static _MOST_WIDTH = 1200
  static _WIDTH_STEP = 16
  static _NO_GROUP = ''
  static _WIDTH_BOXES = ':scope > [data-width-key]'
  static _OFFLINE_TEXT = 'Server not reachable'

  /** @type {ServerClient} */
  @Needs
  serverClient
  /** @type {DocumentTitle} */
  @Needs
  documentTitle
  applicationEventPublisher
  showPlaces = true
  sidebarOpen = true
  serverText = ''
  /** @type {ViewChoice['mode']} */
  mode = 'details'
  icons = ViewService._MODE_ICONS
  icon = ViewService._MODE_ICONS.details
  iconSize = 'medium'
  /** @type {ViewChoice['sortKey']} */
  sortKey = 'name'
  sortUp = true
  /** @type {ViewChoice['groupKey']} */
  groupKey = 'none'
  showHidden = false
  showPane = true
  isGrid = false
  menu = ''
  /** @type {Record<string, string>} */
  sortState = ViewService._statesOf('name', true)
  /** @type {Record<string, number>} */
  widths = {}
  /** @type {Record<string, string>} */
  widthStyles = {}
  /** @type {WidthGrab | null} */
  _grab = null

  @OnStart
  async initialize() {
    this.documentTitle.set("Sluice")
    this.serverText = this._versionOf(await this.serverClient.getHealth())
  }

  /** @param {PlaceShown} shown */
  @OnEvent
  placeShown(shown) {
    this.showPlaces = false
  }

  /** @param {ShareHelp} help */
  @OnEvent
  shareHelp(help) {
    this.showPlaces = false
  }

  /** @param {PanelOpened} opened */
  @OnEvent
  panelOpened(opened) {
    this.showPlaces = false
  }

  /** @param {Event | null} event */
  openPlaces(event) {
    this.showPlaces = true
  }

  /** @param {Event | null} event */
  toggleSidebar(event) {
    this.sidebarOpen = !this.sidebarOpen
  }

  /**
   * @param {PointerEvent} event
   * @param {string} key
   */
  grab(event, key) {
    /** @type {HTMLElement} */ (event.target).setPointerCapture(event.pointerId)
    this._grab = ViewService._grabOf(event, key)
  }

  /** @param {PointerEvent} event */
  drag(event) {
    this._showWidths(this._draggedWidths(event))
  }

  /** @param {PointerEvent} event */
  drop(event) {
    this._grab = null
  }

  /**
   * @param {KeyboardEvent | FocusEvent} event
   * @param {string} key
   * @param {number} direction
   */
  nudge(event, key, direction) {
    const measured = ViewService._grabOf(event, key)
    const grab = { ...measured, width: this._storedWidth(key, measured.width) }
    this._showWidths(ViewService._resized(grab, direction * ViewService._WIDTH_STEP, this.widths))
  }

  /**
   * @param {MouseEvent} event
   * @param {string} key
   */
  resetWidths(event, key) {
    const grab = ViewService._grabOf(event, key)
    const gone = [...Object.keys(grab.widths), grab.group]
    this._showWidths(Object.fromEntries(ViewService._keptEntries(gone, this.widths)))
  }

  /**
   * @param {Event | null} event
   * @param {ViewChoice['mode']} mode
   */
  showMode(event, mode) {
    this.mode = mode
    this._changed()
  }

  /**
   * @param {Event | null} event
   * @param {string} size
   */
  showIcons(event, size) {
    this.iconSize = size
    this.mode = ViewService._ICONS
    this._changed()
  }

  /**
   * @param {Event | null} event
   * @param {ViewChoice['sortKey']} key
   */
  sortBy(event, key) {
    this.sortUp = this._upAfter(key)
    this.sortKey = key
    this._changed()
  }

  /**
   * @param {Event | null} event
   * @param {ViewChoice['sortKey']} key
   */
  chooseSort(event, key) {
    this.sortKey = key
    this._changed()
  }

  /**
   * @param {Event | null} event
   * @param {boolean} up
   */
  sortDirection(event, up) {
    this.sortUp = up
    this._changed()
  }

  /**
   * @param {Event | null} event
   * @param {ViewChoice['groupKey']} key
   */
  groupBy(event, key) {
    this.groupKey = key
    this._changed()
  }

  /** @param {Event | null} event */
  toggleHidden(event) {
    this.showHidden = !this.showHidden
    this._changed()
  }

  /** @param {Event | null} event */
  togglePane(event) {
    this.showPane = !this.showPane
    this.menu = ViewService._CLOSED
  }

  /**
   * @param {Event | null} event
   * @param {string} name
   */
  toggleMenu(event, name) {
    this.menu = this._menuAfterToggle(name)
  }

  /**
   * @param {Event | null} event
   * @param {string} name
   */
  closeMenu(event, name) {
    this.menu = this._menuAfterClose(name)
  }

  /**
   * @param {HealthReport | void} report
   * @returns {string}
   */
  _versionOf(report) {
    return report ? `Server ${report.version}` : ViewService._OFFLINE_TEXT
  }

  /**
   * @param {PointerEvent} event
   * @returns {Record<string, number>}
   */
  _draggedWidths(event) {
    return this._grab === null ? this.widths : ViewService._resized(this._grab, event.clientX - this._grab.x, this.widths)
  }

  /**
   * @param {string} key
   * @param {number} measured
   * @returns {number}
   */
  _storedWidth(key, measured) {
    return this.widths[key] ?? measured
  }

  /** @param {Record<string, number>} widths */
  _showWidths(widths) {
    this.widths = widths
    this.widthStyles = Object.fromEntries(Object.entries(widths).map(ViewService._styleEntry))
  }

  /**
   * @param {PointerEvent | KeyboardEvent | MouseEvent} event
   * @param {string} key
   * @returns {WidthGrab}
   */
  static _grabOf(event, key) {
    const box = /** @type {HTMLElement} */ (/** @type {HTMLElement} */ (event.target).parentElement)
    const row = /** @type {HTMLElement} */ (box.parentElement)
    return {
      key,
      x: ViewService._xOf(event),
      width: Math.round(box.getBoundingClientRect().width),
      group: ViewService._groupOf(row),
      widths: ViewService._widthsIn(row),
    }
  }

  /**
   * @param {[string, number]} entry
   * @returns {[string, string]}
   */
  static _styleEntry([key, width]) {
    return [key, `width: ${width}px`]
  }

  /**
   * @param {string[]} gone
   * @param {Record<string, number>} widths
   * @returns {[string, number][]}
   */
  static _keptEntries(gone, widths) {
    return Object.entries(widths).filter(([key]) => !gone.includes(key))
  }

  /**
   * @param {WidthGrab} grab
   * @param {number} change
   * @param {Record<string, number>} widths
   * @returns {Record<string, number>}
   */
  static _resized(grab, change, widths) {
    const next = { ...widths, ...grab.widths, [grab.key]: ViewService._clamped(grab.width + change) }
    return { ...next, [grab.group]: ViewService._sumOf(Object.keys(grab.widths), next) }
  }

  /**
   * @param {number} width
   * @returns {number}
   */
  static _clamped(width) {
    return Math.min(Math.max(Math.round(width), ViewService._LEAST_WIDTH), ViewService._MOST_WIDTH)
  }

  /**
   * @param {string[]} keys
   * @param {Record<string, number>} widths
   * @returns {number}
   */
  static _sumOf(keys, widths) {
    let total = 0
    for (const key of keys) {
      total += widths[key]
    }
    return total
  }

  /**
   * @param {PointerEvent | KeyboardEvent | MouseEvent} event
   * @returns {number}
   */
  static _xOf(event) {
    return /** @type {MouseEvent} */ (event).clientX ?? 0
  }

  /**
   * @param {HTMLElement} row
   * @returns {string}
   */
  static _groupOf(row) {
    return row.dataset.widthGroup ?? ViewService._NO_GROUP
  }

  /**
   * @param {HTMLElement} row
   * @returns {Record<string, number>}
   */
  static _widthsIn(row) {
    /** @type {Record<string, number>} */
    const widths = {}
    for (const box of row.querySelectorAll(ViewService._WIDTH_BOXES)) {
      widths[String(/** @type {HTMLElement} */ (box).dataset.widthKey)] = Math.round(box.getBoundingClientRect().width)
    }
    return widths
  }

  _changed() {
    this.menu = ViewService._CLOSED
    this.icon = this.icons[this.mode]
    this.isGrid = ViewService._GRID_MODES.includes(this.mode)
    this.sortState = ViewService._statesOf(this.sortKey, this.sortUp)
    /** @type {ViewChoice} */
    const choice = { mode: this.mode, sortKey: this.sortKey, sortUp: this.sortUp, groupKey: this.groupKey, showHidden: this.showHidden }
    this.applicationEventPublisher.publishEvent(choice, true)
  }

  /**
   * @param {string} key
   * @returns {boolean}
   */
  _upAfter(key) {
    return key === this.sortKey ? !this.sortUp : true
  }

  /**
   * @param {string} name
   * @returns {string}
   */
  _menuAfterToggle(name) {
    return name === this.menu ? ViewService._CLOSED : name
  }

  /**
   * @param {string} name
   * @returns {string}
   */
  _menuAfterClose(name) {
    return name === this.menu ? ViewService._CLOSED : this.menu
  }

  /**
   * @param {string} key
   * @param {boolean} up
   * @returns {Record<string, string>}
   */
  static _statesOf(key, up) {
    const direction = ['descending', 'ascending'][Number(up)]
    const unsorted = Object.fromEntries(ViewService._SORT_KEYS.map((name) => [name, 'none']))
    return { ...unsorted, [key]: direction }
  }
}
