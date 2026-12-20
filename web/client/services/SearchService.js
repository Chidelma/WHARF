import { ItemUtils } from '/shared/utils/ItemUtils.js'
import { KindUtils } from '/shared/utils/KindUtils.js'

@Service
export default class SearchService {
  static _SECOND_MS = 1000
  static _RECENT = /** @type {'recent'} */ ('recent')
  static _SLASH = '/'

  /** @type {SearchClient} */
  @Needs
  searchClient
  /** @type {ServerClient} */
  @Needs
  serverClient
  /** @type {ApplicationEventPublisher} */
  @Needs
  applicationEventPublisher
  text = ''
  active = false
  searching = false
  scope = 'folder'
  kind = 'any'
  date = 'any'
  size = 'any'
  summary = ''
  folderText = ''
  /** @type {SearchRow[]} */
  results = []
  /** @type {FolderWatch | null} */
  _place = null
  _query = ''
  _showHidden = false
  showRecent = false
  recentLoading = false
  /** @type {RecentRow[]} */
  recentRows = []

  /** @param {Event} event */
  typed(event) {
    this.text = /** @type {HTMLInputElement} */ (event.target).value
    this._start()
  }

  /** @param {Event | null} event */
  clear(event) {
    this.text = ''
    this._start()
  }

  /**
   * @param {Event | null} event
   * @param {string} scope
   */
  chooseScope(event, scope) {
    this.scope = scope
    this._start()
  }

  /** @param {Event} event */
  chooseKind(event) {
    this.kind = SearchService._choiceOf(event)
    this._start()
  }

  /** @param {Event} event */
  chooseDate(event) {
    this.date = SearchService._choiceOf(event)
    this._start()
  }

  /** @param {Event} event */
  chooseSize(event) {
    this.size = SearchService._choiceOf(event)
    this._start()
  }

  /** @param {FolderWatch} watch */
  @OnEvent
  folderWatched(watch) {
    this._place = watch
    this.folderText = SearchService._scopeText(watch.path.split(SearchService._SLASH).at(-1))
    this._stopWhenActive()
  }

  /** @param {ViewChoice} choice */
  @OnEvent
  viewChosen(choice) {
    this._showHidden = choice.showHidden
  }

  /** @param {SearchHit} hit */
  @OnEvent
  found(hit) {
    this._takeWhenCurrent(hit)
  }

  /**
   * @param {Event | null} event
   * @param {string} drive
   */
  async openRecent(event, drive) {
    /** @type {PanelOpened} */
    const opened = { panel: SearchService._RECENT }
    this.applicationEventPublisher.publishEvent(opened, false)
    this.recentLoading = true
    this.recentRows = this._recentRowsOf(await this.serverClient.getRecent(drive))
    this.recentLoading = false
  }

  /** @param {Event | null} event */
  closeRecent(event) {
    this.showRecent = false
  }

  /** @param {PanelOpened} opened */
  @OnEvent
  panelOpened(opened) {
    this.showRecent = opened.panel === SearchService._RECENT
  }

  _start() {
    const filters = SearchService._filtersOf(this.kind, this.date, this.size, Math.floor(Date.now() / SearchService._SECOND_MS))
    /** @type {SearchRequest} */
    const request = SearchService._requestOf(this._place, this.scope, this.text, filters)
    this._query = request.query
    this.active = request.query !== ''
    this.searching = this.active
    this.results = []
    this.summary = ''
    this.applicationEventPublisher.publishEvent(request, false)
  }

  _stopWhenActive() {
    if (this.active) {
      this.clear(null)
    }
  }

  /** @param {SearchHit} hit */
  _takeWhenCurrent(hit) {
    if (hit.query === this._query) {
      this._take(hit)
    }
  }

  /** @param {SearchHit} hit */
  _take(hit) {
    const drive = SearchService._driveOf(this._place)
    this.results = [...this.results, ...SearchService._rowsOf(hit, drive, this._showHidden)]
    this.searching = !hit.done
    this.summary = SearchService._summaryOf(this.results.length, hit)
  }

  /**
   * @param {RecentFile[] | void} files
   * @returns {RecentRow[]}
   */
  _recentRowsOf(files) {
    return (files || []).map(SearchService._recentRowOf)
  }

  /**
   * @param {RecentFile} file
   * @returns {RecentRow}
   */
  static _recentRowOf(file) {
    const folders = file.folder.split(SearchService._SLASH).filter(Boolean)
    return {
      id: [file.drive, ...folders, file.item.name].join(SearchService._SLASH),
      drive: file.drive,
      place: file.place,
      folder: file.folder,
      name: file.item.name,
      whereText: [file.place, ...folders].join(' › '),
      changedText: new Date(Number(file.item.modified_seconds) * SearchService._SECOND_MS).toLocaleString(),
    }
  }

  /**
   * @param {Event} event
   * @returns {string}
   */
  static _choiceOf(event) {
    return /** @type {HTMLSelectElement} */ (event.target).value
  }

  /**
   * @param {string} kind
   * @param {string} date
   * @param {string} size
   * @param {number} nowSeconds
   * @returns {SearchFilters}
   */
  static _filtersOf(kind, date, size, nowSeconds) {
    const sizes = SearchService._sizes()[size]
    return {
      kind: SearchService._kindParts()[kind].kind,
      extensions: KindUtils.extensionsOf(SearchService._kindParts()[kind].icons),
      after: SearchService._afterOf(SearchService._days()[date], nowSeconds),
      min_bytes: sizes[0],
      max_bytes: sizes[1],
    }
  }

  /**
   * @param {FolderWatch | null} place
   * @param {string} scope
   * @param {string} query
   * @param {SearchFilters} filters
   * @returns {SearchRequest}
   */
  static _requestOf(place, scope, query, filters) {
    const known = SearchService._knownPlace(place)
    const paths = [known.path, '']
    return { drive: known.drive, path: paths[Number(scope === 'drive')], query: query.trim(), ...filters }
  }

  /**
   * @param {FolderWatch | null} place
   * @returns {string}
   */
  static _driveOf(place) {
    return SearchService._knownPlace(place).drive
  }

  /**
   * @param {SearchHit} hit
   * @param {string} drive
   * @param {boolean} showHidden
   * @returns {SearchRow[]}
   */
  static _rowsOf(hit, drive, showHidden) {
    const items = [hit.item].filter(Boolean)
    const shown = items.filter((item) => SearchService._visible(/** @type {ItemView} */ (item), showHidden))
    return shown.map((item) => SearchService._rowOf(/** @type {ItemView} */ (item), hit.folder, drive))
  }

  /**
   * @param {number} count
   * @param {SearchHit} hit
   * @returns {string}
   */
  static _summaryOf(count, hit) {
    const states = [SearchService._searchingText(count, hit.scanned), SearchService._foundText(count, hit.truncated)]
    return states[Number(hit.done)]
  }

  /**
   * @param {string} name
   * @returns {string}
   */
  static _scopeText(name) {
    return [`"${name}"`, 'this drive'][Number(name === '')]
  }

  /** @returns {Record<string, { kind: string, icons: string[] }>} */
  static _kindParts() {
    const file = 'file'
    return {
      any: { kind: '', icons: [] },
      folder: { kind: 'folder', icons: [] },
      image: { kind: file, icons: ['image'] },
      video: { kind: file, icons: ['video'] },
      audio: { kind: file, icons: ['audio'] },
      document: { kind: file, icons: ['pdf', 'text'] },
      code: { kind: file, icons: ['code'] },
      archive: { kind: file, icons: ['archive'] },
    }
  }

  /** @returns {Record<string, number>} */
  static _days() {
    return { any: 0, today: 1, week: 7, month: 30, year: 365 }
  }

  /** @returns {Record<string, number[]>} */
  static _sizes() {
    const megabyte = 1048576
    const bigLine = 100 * megabyte
    return { any: [0, 0], small: [0, megabyte], medium: [megabyte, bigLine], large: [bigLine, 0] }
  }

  /**
   * @param {number} days
   * @param {number} nowSeconds
   * @returns {number}
   */
  static _afterOf(days, nowSeconds) {
    const secondsPerDay = 86400
    return [0, nowSeconds - days * secondsPerDay][Number(days > 0)]
  }

  /**
   * @param {FolderWatch | null} place
   * @returns {FolderWatch}
   */
  static _knownPlace(place) {
    return place ?? { drive: '', path: '' }
  }

  /**
   * @param {ItemView} item
   * @param {boolean} showHidden
   * @returns {boolean}
   */
  static _visible(item, showHidden) {
    return showHidden || !item.hidden
  }

  /**
   * @param {ItemView} item
   * @param {string} folder
   * @param {string} drive
   * @returns {SearchRow}
   */
  static _rowOf(item, folder, drive) {
    const places = [folder, 'Top of the drive']
    return { row: ItemUtils.rowOf(item, folder, drive), parent: folder, where: places[Number(folder === '')] }
  }

  /**
   * @param {number} count
   * @param {number} scanned
   * @returns {string}
   */
  static _searchingText(count, scanned) {
    return `Searching... ${SearchService._countOf(count)} found in ${scanned.toLocaleString()} items`
  }

  /**
   * @param {number} count
   * @param {boolean} truncated
   * @returns {string}
   */
  static _foundText(count, truncated) {
    const endings = ['', '. The search stopped early: add words or filters to find more.']
    return `${SearchService._countOf(count)} found${endings[Number(truncated)]}`
  }

  /**
   * @param {number} count
   * @returns {string}
   */
  static _countOf(count) {
    return [`${count.toLocaleString()} items`, '1 item'][Number(count === 1)]
  }
}
