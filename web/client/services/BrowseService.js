import { ColumnUtils } from '/shared/utils/ColumnUtils.js'
import { FocusUtils } from '/shared/utils/FocusUtils.js'
import { GroupUtils } from '/shared/utils/GroupUtils.js'
import { ItemUtils } from '/shared/utils/ItemUtils.js'
import { PlaceUtils } from '/shared/utils/PlaceUtils.js'
import { PreviewUtils } from '/shared/utils/PreviewUtils.js'
import { ReplyUtils } from '/shared/utils/ReplyUtils.js'
import { RowUtils } from '/shared/utils/RowUtils.js'
import { ShareUtils } from '/shared/utils/ShareUtils.js'
import { SizeUtils } from '/shared/utils/SizeUtils.js'
import { UploadUtils } from '/shared/utils/UploadUtils.js'

@Service
export default class BrowseService {
  static _CANNOT_OPEN = 'This folder cannot be opened. It may have been moved or deleted, or its drive is no longer shared.'
  static _COLUMNS = 'columns'
  static _CHOSEN = '.finder-browser [aria-selected="true"]'
  static _NAME_SEPARATOR = '/'

  /** @type {ServerClient} */
  @Needs
  serverClient
  /** @type {FolderClient} */
  @Needs
  folderClient
  applicationEventPublisher
  /** @type {Place | null} */
  _place = null
  driveId = ''
  driveName = ''
  /** @type {ItemRow[]} */
  rows = []
  /** @type {ItemGroup[]} */
  groups = []
  /** @type {FolderColumn[]} */
  columns = []
  /** @type {FolderColumn[]} */
  _ancestors = []
  /** @type {FolderView | void} */
  _folder = undefined
  /** @type {ViewChoice} */
  _choice = { mode: 'details', sortKey: 'name', sortUp: true, groupKey: 'none', showHidden: false }
  /** @type {Crumb[]} */
  crumbs = []
  /** @type {ItemRow | null} */
  selected = null
  _selectedName = ''
  /** @type {string[]} */
  selectedPaths = []
  hasSelection = false
  manySelected = false
  selectionTitle = ''
  shareName = ''
  selectionParts = ''
  selectionSize = ''
  _anchor = ''
  writable = false
  /** @type {Record<string, boolean>} */
  _writableDrives = {}
  isBucket = false
  isMine = false
  rightText = ''
  path = ''
  dropZone = ''
  zipUrl = ''
  zipManyAddress = ''
  chosenNamesText = ''
  canZipMany = false
  _inArchive = false
  /** @type {string[]} */
  _selectedNames = []
  message = ''
  /** @type {string} */
  _reason = ''
  countText = ''
  _plainCount = ''
  canGoBack = false
  canGoForward = false
  /** @type {Place[]} */
  _backStack = []
  /** @type {Place[]} */
  _forwardStack = []

  /**
   * @param {Event | null} event
   * @param {string} drive
   * @param {string} driveName
   * @param {boolean} writable
   */
  async openDrive(event, drive, driveName, writable) {
    this._writableDrives = { ...this._writableDrives, [drive]: writable }
    await this._go({ drive, driveName, path: '' })
  }

  /** @param {DriveShared} change */
  @OnEvent
  async driveShared(change) {
    await this._openWhenShared(change)
    await this._reloadWhen(this._hasLost(change))
  }

  /**
   * @param {DriveShared} change
   * @returns {boolean}
   */
  _hasLost(change) {
    return !change.shared && change.id === this.driveId
  }

  /** @param {DriveShared} change */
  async _openWhenShared(change) {
    if (change.shared) await this.openDrive(null, change.id, change.name, change.writable)
  }

  /**
   * @param {Event | null} event
   * @param {string} path
   */
  async openPath(event, path) {
    await this._goWhenAny(ItemUtils.at(this._place, path))
  }

  /**
   * @param {Event | null} event
   * @param {string} parent
   * @param {string} name
   * @param {boolean} folder
   */
  async openFound(event, parent, name, folder) {
    await this.openPath(null, parent)
    await this.openItem(null, name, folder)
  }

  /**
   * @param {Event | null} event
   * @param {RecentRow} file
   */
  async openRecent(event, file) {
    await this.openDrive(null, file.drive, file.place, true)
    await this.openFound(null, file.folder, file.name, false)
  }

  /**
   * @param {Event | null} event
   * @param {string} name
   * @param {boolean} folder
   */
  async openItem(event, name, folder) {
    await this._openUnlessCheck(this._isCheck(event), name, folder)
  }

  /**
   * @param {boolean} onCheck
   * @param {string} name
   * @param {boolean} folder
   */
  async _openUnlessCheck(onCheck, name, folder) {
    if (!onCheck) await this._open(name, folder)
  }

  /**
   * @param {string} name
   * @param {boolean} folder
   */
  async _open(name, folder) {
    this._choose([name])
    this._previewUnless(folder)
    await this._goWhenAny(ItemUtils.folderTarget(this._place, name, folder))
  }

  /**
   * @param {KeyboardEvent} event
   * @param {string} name
   * @param {boolean} folder
   */
  async keyOn(event, name, folder) {
    this._previewOnSpace(event)
    this._selectAllOn(event)
    this._clearOnEscape(event)
    await this._goWhenAny(ItemUtils.enterTarget(event.key, this._place, name, folder))
  }

  /** @param {boolean} folder */
  _previewUnless(folder) {
    if (!folder) this._askPreview(false)
  }

  /** @param {KeyboardEvent} event */
  _previewOnSpace(event) {
    if (event.key === ' ') {
      event.preventDefault()
      this._askPreview(true)
    }
  }

  /** @param {boolean} toggle */
  _askPreview(toggle) {
    /** @type {PreviewRequest} */
    const request = { drive: this.driveId, row: this.selected, toggle }
    this.applicationEventPublisher.publishEvent(request, false)
  }

  async back() {
    const target = this._backStack.pop()
    this._forwardStack = ItemUtils.pushed(this._forwardStack, this._placeWhen(target))
    await this._showWhenAny(target)
  }

  async forward() {
    const target = this._forwardStack.pop()
    this._backStack = ItemUtils.pushed(this._backStack, this._placeWhen(target))
    await this._showWhenAny(target)
  }

  /**
   * @param {Event | null} event
   * @param {string} name
   */
  select(event, name) {
    this._take(this._afterClick(this._selection(), name, this._order(), event))
    FocusUtils.into(event, BrowseService._CHOSEN)
  }

  /** @param {Event | null} event */
  selectAll(event) {
    this._take(this._allOf(this._order()))
    FocusUtils.into(event, BrowseService._CHOSEN)
  }

  /** @param {Event | null} event */
  clearSelection(event) {
    this._take(this._noneChosen())
  }

  /** @param {KeyboardEvent} event */
  _selectAllOn(event) {
    if (this._isSelectAll(event)) {
      event.preventDefault()
      this.selectAll(event)
    }
  }

  /** @param {KeyboardEvent} event */
  _clearOnEscape(event) {
    if (event.key === this._escapeKey()) this.clearSelection(event)
  }

  /** @returns {Selection} */
  _selection() {
    return { names: this._selectedNames, anchor: this._anchor }
  }

  /** @returns {string[]} */
  _order() {
    return this._orderOf(this.groups)
  }

  /** @param {Selection} selection */
  _take(selection) {
    this._choose(selection.names)
    this._anchor = selection.anchor
  }

  /** @param {string[]} names */
  _choose(names) {
    this._selectedNames = names
    this._anchor = this._anchorOf(this._anchor, names)
    this._selectedName = names.at(-1) ?? ''
    this.selected = ItemUtils.find(this.rows, this._selectedName)
    this.selectedPaths = ItemUtils.pathsOf(this.path, names)
    this.hasSelection = names.length > 0
    this.manySelected = names.length > 1
    this.rows = ItemUtils.marked(this.rows, names)
    this.countText = this._statusText(names.length, this.rows.length, this._plainCount)
    this.selectionTitle = this._titleOf(names.length)
    this.shareName = this._shareNameOf(names)
    this.selectionParts = this._partsText(this.rows, names)
    this.selectionSize = this._sizeTextOf(this.rows, names)
    this.chosenNamesText = names.join(BrowseService._NAME_SEPARATOR)
    this.canZipMany = this._zipsMany()
    this.groups = GroupUtils.groupsOf(this.rows, this._choice.groupKey, Date.now() / 1000)
    this.columns = ColumnUtils.withCurrent(this._ancestors, this.path, this._columnTitle(), this.rows)
  }

  /**
   * @param {Event | null} event
   * @param {string} columnPath
   * @param {string} name
   * @param {boolean} folder
   */
  async pickInColumn(event, columnPath, name, folder) {
    await this._goUnlessHere(ColumnUtils.targetOf(columnPath, name, folder))
    this._choose(ColumnUtils.filesOf(name, folder))
  }

  /** @param {ViewChoice} choice */
  @OnEvent
  async viewChosen(choice) {
    this._choice = choice
    this._arrange()
    await this._loadColumns()
  }

  /** @param {TabOpened} tab */
  @OnEvent
  async tabOpened(tab) {
    this._backStack = tab.back
    this._forwardStack = tab.forward
    await this._show(tab.place)
  }

  /** @param {MenuTarget} target */
  @OnEvent
  menuOpened(target) {
    this._choose(ItemUtils.menuNames(this._selectedNames, target.name))
  }

  /** @param {FolderChange} change */
  @OnEvent
  async changed(change) {
    await this._reloadWhen(ItemUtils.isShowing(this._place, change.path))
  }

  /** @param {JobsSettled} settled */
  @OnEvent
  async settled(settled) {
    await this._reloadWhen([this.isBucket, PlaceUtils.isShared(this.driveId)].some(Boolean))
  }

  /**
   * @param {Place | undefined} target
   * @returns {Place | null}
   */
  _placeWhen(target) {
    return target ? this._place : null
  }

  /** @param {Place | null} target */
  async _goWhenAny(target) {
    if (target) await this._go(target)
  }

  /** @param {Place | undefined} target */
  async _showWhenAny(target) {
    if (target) await this._show(target)
  }

  /** @param {boolean} showing */
  async _reloadWhen(showing) {
    if (showing) await this._load()
  }

  /** @param {Place} target */
  async _go(target) {
    this._backStack = ItemUtils.pushed(this._backStack, this._place)
    this._forwardStack = []
    await this._show(target)
  }

  /** @param {Place} target */
  async _show(target) {
    this._place = target
    this.driveId = target.drive
    this.driveName = target.driveName
    this.isBucket = PlaceUtils.isBucket(target.drive)
    this.isMine = PlaceUtils.isMine(target.drive)
    this.crumbs = ItemUtils.crumbsOf(target.path)
    this.canGoBack = this._backStack.length > 0
    this.canGoForward = this._forwardStack.length > 0
    this.path = target.path
    this.dropZone = UploadUtils.zoneOf(target.drive, target.path)
    this.zipUrl = PreviewUtils.zipUrl(target.drive, target.path)
    this.zipManyAddress = this._zipAddressOf(target.drive)
    this._choose([])
    await this._load()
    /** @type {FolderWatch} */
    const watch = { drive: target.drive, path: target.path }
    this.applicationEventPublisher.publishEvent(watch, true)
    /** @type {PlaceShown} */
    const shown = { place: target, back: [...this._backStack], forward: [...this._forwardStack] }
    this.applicationEventPublisher.publishEvent(shown, true)
  }

  async _load() {
    this._reason = BrowseService._CANNOT_OPEN
    const place = /** @type {Place} */ (this._place)
    this._folder = await this._folderAt(place.drive, place.path)
    this.message = this._messageOf(this._folder)
    this.writable = this._canWrite(place.drive, this._folder)
    this._inArchive = this._isArchive(this._folder)
    this.rightText = ShareUtils.rightText(place, this.writable)
    this._arrange()
    await this._loadColumns()
  }

  /**
   * @param {string} drive
   * @param {string} path
   * @returns {Promise<FolderView | void>}
   */
  async _folderAt(drive, path) {
    try {
      return await this.serverClient.getItems(drive, path)
    } catch (error) {
      this._reason = ReplyUtils.refusalOf(error, BrowseService._CANNOT_OPEN)
      return undefined
    }
  }

  _arrange() {
    this.rows = ShareUtils.marked(RowUtils.arranged(this._itemsOf(this._folder), this.path, this._choice, this.driveId), this._folder)
    this._plainCount = ItemUtils.countText(this.rows.length)
    this._choose(ItemUtils.present(this._selectedNames, this.rows))
  }

  async _loadColumns() {
    const paths = this._columnPaths()
    const folders = await Promise.all(paths.map((path) => this._folderAt(this.driveId, path)))
    this._ancestors = ColumnUtils.columnsOf(folders, /** @type {Place} */ (this._place), this._choice)
    this._choose(this._selectedNames)
  }

  /** @returns {string[]} */
  _columnPaths() {
    return this._choice.mode === BrowseService._COLUMNS ? ColumnUtils.ancestorsOf(this.path) : []
  }

  /** @returns {string} */
  _columnTitle() {
    return [this.driveName, ...this.crumbs.map((crumb) => crumb.name)].at(-1)
  }

  /** @param {string} target */
  async _goUnlessHere(target) {
    await this._goWhenAny(this._placeUnlessHere(target))
  }

  /**
   * @param {string} target
   * @returns {Place | null}
   */
  _placeUnlessHere(target) {
    return target === this.path ? null : ItemUtils.at(this._place, target)
  }

  /**
   * @param {string} drive
   * @param {FolderView | void} folder
   * @returns {boolean}
   */
  _canWrite(drive, folder) {
    return [this._writableDrives[drive], folder, folder?.read_only !== true].every(Boolean)
  }

  /**
   * @param {FolderView | void} folder
   * @returns {ItemView[]}
   */
  _itemsOf(folder) {
    return folder ? folder.items : []
  }

  /**
   * @param {FolderView | void} folder
   * @returns {string}
   */
  _messageOf(folder) {
    return folder ? '' : this._reason
  }

  /**
   * @param {Selection} selection
   * @param {string} name
   * @param {string[]} order
   * @param {Event | null} event
   * @returns {Selection}
   */
  _afterClick(selection, name, order, event) {
    const choices = [
      this._only(selection, name),
      this._toggled(selection, name),
      this._range(selection, name, order),
      this._addedRange(selection, name, order),
    ]
    return choices[this._wayOf(event)]
  }

  /**
   * @param {string[]} order
   * @returns {Selection}
   */
  _allOf(order) {
    return { names: [...order], anchor: this._firstOf(order) }
  }

  /** @returns {Selection} */
  _noneChosen() {
    return { names: [], anchor: '' }
  }

  /**
   * @param {ItemGroup[]} groups
   * @returns {string[]}
   */
  _orderOf(groups) {
    return groups.flatMap((group) => this._namesOf(group))
  }

  /**
   * @param {string} anchor
   * @param {string[]} names
   * @returns {string}
   */
  _anchorOf(anchor, names) {
    return this._keptAnchor(anchor, names, this._lastOf(names))
  }

  /**
   * @param {Event | null} event
   * @returns {boolean}
   */
  _isCheck(event) {
    return this._closest(event, this._check())
  }

  /**
   * @param {KeyboardEvent} event
   * @returns {boolean}
   */
  _isSelectAll(event) {
    return [this._isAllKey(event), this._isHeld(event)].every(Boolean)
  }

  /**
   * @param {number} count
   * @param {number} total
   * @param {string} plain
   * @returns {string}
   */
  _statusText(count, total, plain) {
    return this._statusWhen(count, total, plain)
  }

  /**
   * @param {number} count
   * @returns {string}
   */
  _titleOf(count) {
    return `${count} items selected`
  }

  /**
   * @param {string[]} names
   * @returns {string}
   */
  _shareNameOf(names) {
    const choices = [names.slice(0, 1).join(''), `${names.length} items`]
    return choices[Number(names.length > 1)]
  }

  /**
   * @param {ItemRow[]} rows
   * @param {string[]} names
   * @returns {string}
   */
  _partsText(rows, names) {
    const chosen = this._chosenRows(rows, names)
    const files = this._filesOf(chosen)
    const parts = [
      { count: files.length, one: 'file', many: 'files' },
      { count: chosen.length - files.length, one: 'folder', many: 'folders' },
    ]
    return this._wordsOf(this._presentParts(parts)).join(', ')
  }

  /**
   * @param {ItemRow[]} rows
   * @param {string[]} names
   * @returns {string}
   */
  _sizeTextOf(rows, names) {
    const files = this._filesOf(this._chosenRows(rows, names))
    return this._sizeWhenAny(files.length, this._bytesOf(files))
  }

  /**
   * @param {string} anchor
   * @param {string[]} names
   * @param {string} last
   * @returns {string}
   */
  _keptAnchor(anchor, names, last) {
    return names.includes(anchor) ? anchor : last
  }

  /**
   * @param {number} count
   * @param {number} total
   * @param {string} plain
   * @returns {string}
   */
  _statusWhen(count, total, plain) {
    return count > 0 ? `${count} of ${total} selected` : plain
  }

  /** @returns {string} */
  _check() {
    return '.finder-check'
  }

  /** @returns {string} */
  _escapeKey() {
    return 'Escape'
  }

  /**
   * @param {KeyboardEvent} event
   * @returns {boolean}
   */
  _isHeld(event) {
    return [event.metaKey, event.ctrlKey].some(Boolean)
  }

  /** @returns {string} */
  _allKey() {
    return 'a'
  }


  /**
   * @param {Event | null} event
   * @returns {number}
   */
  _wayOf(event) {
    const keys = /** @type {MouseEvent | null} */ (event)
    return Number(this._adding(event)) + 2 * Number(Boolean(keys?.shiftKey))
  }

  /**
   * @param {Event | null} event
   * @returns {boolean}
   */
  _adding(event) {
    const keys = /** @type {MouseEvent | null} */ (event)
    return [keys?.metaKey, keys?.ctrlKey, this._isCheck(event)].some(Boolean)
  }

  /**
   * @param {Selection} selection
   * @param {string} name
   * @returns {Selection}
   */
  _only(selection, name) {
    return { names: [name], anchor: name }
  }

  /**
   * @param {Selection} selection
   * @param {string} name
   * @returns {Selection}
   */
  _toggled(selection, name) {
    return { names: this._flipped(selection.names, name), anchor: name }
  }

  /**
   * @param {Selection} selection
   * @param {string} name
   * @param {string[]} order
   * @returns {Selection}
   */
  _range(selection, name, order) {
    const anchor = this._startOf(order, selection.anchor, name)
    return { names: this._between(order, anchor, name), anchor }
  }

  /**
   * @param {Selection} selection
   * @param {string} name
   * @param {string[]} order
   * @returns {Selection}
   */
  _addedRange(selection, name, order) {
    const range = this._range(selection, name, order)
    return { names: this._joined(selection.names, range.names), anchor: range.anchor }
  }

  /**
   * @param {string[]} names
   * @param {string} name
   * @returns {string[]}
   */
  _flipped(names, name) {
    return names.includes(name) ? names.filter((other) => other !== name) : [...names, name]
  }

  /**
   * @param {string[]} order
   * @param {string} anchor
   * @param {string} name
   * @returns {string}
   */
  _startOf(order, anchor, name) {
    return order.includes(anchor) ? anchor : name
  }

  /**
   * @param {string[]} order
   * @param {string} anchor
   * @param {string} name
   * @returns {string[]}
   */
  _between(order, anchor, name) {
    const from = order.indexOf(anchor)
    const to = order.indexOf(name)
    const names = order.slice(Math.min(from, to), Math.max(from, to) + 1)
    return this._endingWith(names, name)
  }

  /**
   * @param {string[]} names
   * @param {string} name
   * @returns {string[]}
   */
  _endingWith(names, name) {
    return names.at(-1) === name ? names : names.reverse()
  }

  /**
   * @param {string[]} names
   * @param {string[]} added
   * @returns {string[]}
   */
  _joined(names, added) {
    return [...names.filter((name) => !added.includes(name)), ...added]
  }

  /**
   * @param {ItemGroup} group
   * @returns {string[]}
   */
  _namesOf(group) {
    return group.rows.map((row) => row.name)
  }

  /**
   * @param {string[]} order
   * @returns {string}
   */
  _firstOf(order) {
    return order.length > 0 ? order[0] : ''
  }

  /**
   * @param {string[]} names
   * @returns {string}
   */
  _lastOf(names) {
    return names.length > 0 ? names[names.length - 1] : ''
  }

  /**
   * @param {Event | null} event
   * @param {string} place
   * @returns {boolean}
   */
  _closest(event, place) {
    const target = /** @type {Element | null | undefined} */ (event?.target)
    return Boolean(target?.closest?.(place))
  }

  /**
   * @param {KeyboardEvent} event
   * @returns {boolean}
   */
  _isAllKey(event) {
    return String(event.key).toLowerCase() === this._allKey()
  }

  /**
   * @param {ItemRow[]} rows
   * @param {string[]} names
   * @returns {ItemRow[]}
   */
  _chosenRows(rows, names) {
    return rows.filter((row) => names.includes(row.name))
  }

  /**
   * @param {ItemRow[]} rows
   * @returns {ItemRow[]}
   */
  _filesOf(rows) {
    return rows.filter((row) => !row.folder)
  }

  /**
   * @param {ItemRow[]} files
   * @returns {number}
   */
  _bytesOf(files) {
    let total = 0
    for (const file of files) total += file.sizeBytes
    return total
  }

  /**
   * @param {number} count
   * @param {number} bytes
   * @returns {string}
   */
  _sizeWhenAny(count, bytes) {
    return count > 0 ? SizeUtils.of(bytes) : ''
  }

  /**
   * @param {SelectionPart[]} parts
   * @returns {SelectionPart[]}
   */
  _presentParts(parts) {
    return parts.filter((part) => part.count > 0)
  }

  /**
   * @param {SelectionPart[]} parts
   * @returns {string[]}
   */
  _wordsOf(parts) {
    return parts.map((part) => this._wordOf(part))
  }

  /**
   * @param {SelectionPart} part
   * @returns {string}
   */
  _wordOf(part) {
    return part.count === 1 ? `1 ${part.one}` : `${part.count} ${part.many}`
  }

  /**
   * @param {string} drive
   * @returns {string}
   */
  _zipAddressOf(drive) {
    return `/api/drives/${encodeURIComponent(drive)}/zip`
  }

  /**
   * @param {FolderView | void} folder
   * @returns {boolean}
   */
  _isArchive(folder) {
    return folder?.archive === true
  }

  /** @returns {boolean} */
  _zipsMany() {
    return [this.manySelected, !this.isBucket, !this._inArchive].every(Boolean)
  }
}
