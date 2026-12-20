import { FocusUtils } from '/shared/utils/FocusUtils.js'
import { JobUtils } from '/shared/utils/JobUtils.js'
import { PlaceUtils } from '/shared/utils/PlaceUtils.js'
import { ReplyUtils } from '/shared/utils/ReplyUtils.js'
import { TrashUtils } from '/shared/utils/TrashUtils.js'

@Service
export default class ActionService {
  static _NEW_FOLDER_NAME = 'untitled folder'
  static _CLOSED = ''
  static _FOLDER_DIALOG = 'folder'
  static _COPY = 'copy'
  static _TRASH = /** @type {'trash'} */ ('trash')
  static _MOVE = 'move'
  static _ROUTES = { 'true-0': '_sendSame', 'true-2': '_sendSame', 'false-0': '_sendBetween', 'false-1': '_sendAcross', 'false-2': '_sendNowhere' }
  static _DRIVE_HINT = "Replaced items go to the drive's Trash."
  static _BUCKET_HINT = 'Replaced items in a bucket are overwritten and cannot be restored.'
  static _HINTS = [ActionService._DRIVE_HINT, ActionService._BUCKET_HINT]
  static _NAME_FIELD = '.finder-dialog input'
  static _CHOSEN = '.finder-browser [aria-selected="true"]'
  static _KEPT = 'Items were copied. Moving between a drive and a bucket keeps the originals.'

  /** @type {ServerClient} */
  @Needs
  serverClient
  /** @type {JobClient} */
  @Needs
  jobClient
  dialog = ''
  nameText = ''
  notice = ''
  /** @type {string[]} */
  clashNames = []
  canPaste = false
  /** @type {JobRow[]} */
  jobRows = []
  runningCount = 0
  showJobs = false
  dragging = false
  showTrash = false
  trashName = ''
  canEmpty = false
  askingEmpty = false
  /** @type {TrashRow[]} */
  trashRows = []
  _drive = ''
  _folder = ''
  _renaming = ''
  /** @type {HeldItems | null} */
  _held = null
  /** @type {HeldItems | null} */
  _dragged = null
  applicationEventPublisher
  clashHint = ''
  /** @type {(rule: 'replace' | 'keep_both' | 'skip') => Promise<void>} */
  _retry = async () => {}

  /**
   * @param {Event | null} event
   * @param {string} drive
   * @param {string} folder
   */
  startNewFolder(event, drive, folder) {
    this._aim(drive, folder)
    this._openDialog(ActionService._FOLDER_DIALOG, ActionService._NEW_FOLDER_NAME)
    FocusUtils.selectInto(event, ActionService._NAME_FIELD)
  }

  /**
   * @param {Event | null} event
   * @param {string} drive
   * @param {string[]} paths
   */
  startRename(event, drive, paths) {
    this._aim(drive, '')
    this._renaming = this._firstOf(paths)
    this._openDialog(this._renameDialog(), this._lastPart(this._renaming))
    FocusUtils.selectInto(event, ActionService._NAME_FIELD)
  }

  /** @param {Event} event */
  typeName(event) {
    this.nameText = /** @type {HTMLInputElement} */ (event.target).value
  }

  /** @param {Event | null} event */
  async confirmName(event) {
    const reply = await ReplyUtils.of(() => this._sendName())
    this._closeWhen(reply, event)
  }

  /** @param {Event | null} event */
  closeDialog(event) {
    this.dialog = ActionService._CLOSED
    this._waiting = null
    FocusUtils.into(event, ActionService._CHOSEN)
  }

  /**
   * @param {Event | null} event
   * @param {string} drive
   * @param {string[]} paths
   */
  async trash(event, drive, paths) {
    const reply = await ReplyUtils.of(() => this.serverClient.trash(drive, { paths }))
    this._report(reply)
  }

  /**
   * @param {Event | null} event
   * @param {string} drive
   * @param {string[]} paths
   */
  copy(event, drive, paths) {
    this._hold({ drive, paths, action: ActionService._COPY })
  }

  /**
   * @param {Event | null} event
   * @param {string} drive
   * @param {string[]} paths
   */
  cut(event, drive, paths) {
    this._hold({ drive, paths, action: ActionService._MOVE })
  }

  /**
   * @param {Event | null} event
   * @param {string} drive
   * @param {string} folder
   */
  async paste(event, drive, folder) {
    await this._transferWhen(this._held, drive, folder)
  }

  /**
   * @param {DragEvent} event
   * @param {string} drive
   * @param {string[]} selected
   * @param {string} path
   */
  dragStart(event, drive, selected, path) {
    this._dragged = { drive, paths: this._dragPaths(selected, path), action: ActionService._MOVE }
    event.dataTransfer?.setData('text/plain', path)
  }

  /**
   * @param {DragEvent} event
   * @param {string} drive
   * @param {string} folder
   */
  async drop(event, drive, folder) {
    const dragged = this._asAction(this._dragged, this._actionFor(event.altKey))
    this._dragged = null
    this.dragging = false
    await this._transferWhen(dragged, drive, folder)
  }

  /**
   * @param {Event | null} event
   * @param {'replace' | 'keep_both' | 'skip'} rule
   */
  async chooseClash(event, rule) {
    this.dialog = ActionService._CLOSED
    await this._retry(rule)
  }

  /**
   * @param {KeyboardEvent} event
   * @param {string} drive
   * @param {string} folder
   * @param {string[]} paths
   */
  async keyOn(event, drive, folder, paths) {
    await this._runCommand(event, drive, folder, paths)
  }

  /** @param {Event | null} event */
  allowDrop(event) {
    this.dragging = this._dragged !== null
  }

  /** @param {Event | null} event */
  toggleJobs(event) {
    this.showJobs = !this.showJobs
  }

  /**
   * @param {Event | null} event
   * @param {number} id
   */
  async cancelJob(event, id) {
    this._report(await ReplyUtils.of(() => this.serverClient.cancelJob(id)))
  }

  /** @param {Event | null} event */
  async clearJobs(event) {
    this._report(await ReplyUtils.of(() => this.serverClient.clearJobs()))
  }

  /**
   * @param {Event | null} event
   * @param {string} drive
   * @param {string} name
   */
  async openTrash(event, drive, name) {
    this._aim(drive, '')
    this.trashName = name
    this.canEmpty = PlaceUtils.isMine(drive)
    this.askingEmpty = false
    /** @type {PanelOpened} */
    const opened = { panel: ActionService._TRASH }
    this.applicationEventPublisher.publishEvent(opened, false)
    await this._loadTrash()
  }

  /** @param {PanelOpened} opened */
  @OnEvent
  panelOpened(opened) {
    this.showTrash = opened.panel === ActionService._TRASH
  }

  /** @param {Event | null} event */
  closeTrash(event) {
    this.showTrash = false
  }

  /**
   * @param {Event | null} event
   * @param {string} id
   */
  async restore(event, id) {
    const reply = await ReplyUtils.of(() => this.serverClient.restore(this._drive, { ids: [id] }))
    this._report(reply)
    await this._loadTrash()
  }

  /**
   * @param {Event | null} event
   * @param {boolean} asking
   */
  askEmpty(event, asking) {
    this.askingEmpty = asking
  }

  /** @param {Event | null} event */
  async emptyTrash(event) {
    this._report(await ReplyUtils.of(() => this.serverClient.emptyTrash(this._drive)))
    this.askingEmpty = false
    await this._loadTrash()
    this._tellSettled(0)
  }

  /** @param {Event | null} event */
  dismissNotice(event) {
    this.notice = ''
  }

  /** @param {JobList} list */
  @OnEvent
  listed(list) {
    const before = this.runningCount
    this.jobRows = JobUtils.rowsOf(list.jobs)
    this.runningCount = JobUtils.runningCount(this.jobRows)
    this._settleAfter(before)
  }

  /** @param {number} before */
  _settleAfter(before) {
    if (before === 0 || this.runningCount > 0) return
    this._tellSettled(before)
  }

  /** @param {number} finished */
  _tellSettled(finished) {
    /** @type {JobsSettled} */
    const settled = { finished }
    this.applicationEventPublisher.publishEvent(settled, false)
  }

  /**
   * @param {string} drive
   * @param {string} folder
   */
  _aim(drive, folder) {
    this._drive = drive
    this._folder = folder
  }

  /**
   * @param {string} dialog
   * @param {string} name
   */
  _openDialog(dialog, name) {
    this.dialog = dialog
    this.nameText = name
    this.notice = ''
  }

  /** @returns {string} */
  _renameDialog() {
    return this._renaming === '' ? ActionService._CLOSED : 'rename'
  }

  /** @returns {Promise<unknown>} */
  _sendName() {
    return this.dialog === ActionService._FOLDER_DIALOG ? this._sendFolder() : this._sendRename()
  }

  /** @returns {Promise<unknown>} */
  _sendFolder() {
    return this.serverClient.newFolder(this._drive, { path: this._folder, name: this.nameText.trim() })
  }

  /** @returns {Promise<unknown>} */
  _sendRename() {
    return this.serverClient.rename(this._drive, { path: this._renaming, name: this.nameText.trim() })
  }

  /** @param {ServerReply} reply */
  /**
   * @param {ServerReply} reply
   * @param {Event | null} event
   */
  _closeWhen(reply, event) {
    this.notice = reply.message
    if (reply.ok) this.closeDialog(event)
  }

  /** @param {ServerReply} reply */
  _report(reply) {
    this.notice = reply.message
  }

  /** @param {HeldItems} held */
  _hold(held) {
    this._held = held
    this.canPaste = held.paths.length > 0
  }

  /**
   * @param {string[]} selected
   * @param {string} path
   * @returns {string[]}
   */
  _dragPaths(selected, path) {
    return selected.includes(path) ? selected : [path]
  }

  /**
   * @param {boolean} copying
   * @returns {'move' | 'copy'}
   */
  _actionFor(copying) {
    return [ActionService._MOVE, ActionService._COPY][Number(copying)]
  }

  /**
   * @param {HeldItems | null} held
   * @param {'move' | 'copy'} action
   * @returns {HeldItems | null}
   */
  _asAction(held, action) {
    return held && { ...held, action }
  }

  /**
   * @param {string[]} paths
   * @returns {string}
   */
  _firstOf(paths) {
    return paths[0] ?? ''
  }

  /**
   * @param {string} path
   * @returns {string}
   */
  _lastPart(path) {
    return path.split('/').pop() ?? ''
  }

  /**
   * @param {HeldItems | null} held
   * @param {string} drive
   * @param {string} folder
   */
  async _transferWhen(held, drive, folder) {
    if (held) await this._sendHeld(held, drive, folder)
  }

  /**
   * @param {HeldItems} held
   * @param {string} drive
   * @param {string} folder
   */
  async _sendHeld(held, drive, folder) {
    const route = ActionService._ROUTES[`${held.drive === drive}-${PlaceUtils.bucketsIn(held.drive, drive)}`]
    await this[route](held, drive, folder)
  }

  /**
   * @param {HeldItems} held
   * @param {string} drive
   * @param {string} folder
   */
  async _sendSame(held, drive, folder) {
    await this._transfer(drive, this._requestOf(held, folder))
  }

  /**
   * @param {HeldItems} held
   * @param {string} drive
   * @param {string} folder
   */
  async _sendBetween(held, drive, folder) {
    await this._transfer(drive, { ...this._requestOf(held, folder), from: held.drive })
  }

  async _sendNowhere() {}

  /**
   * @param {HeldItems} held
   * @param {string} drive
   * @param {string} folder
   */
  async _sendAcross(held, drive, folder) {
    /** @type {CopyRequest} */
    const request = { from: held.drive, paths: held.paths, to: drive, folder, clash: 'ask' }
    await this._copy(request)
    this._noteKept(held.action)
  }

  /** @param {CopyRequest} request */
  async _copy(request) {
    this._aim(request.to, request.folder)
    const reply = await ReplyUtils.of(() => this.serverClient.copy(request))
    this.clashHint = ActionService._HINTS[Number(PlaceUtils.isBucket(request.to))]
    this._afterSend(reply, (rule) => this._copy({ ...request, clash: rule }))
  }

  /** @param {'move' | 'copy'} action */
  _noteKept(action) {
    if (action === ActionService._MOVE && this.notice === '' && this.dialog === ActionService._CLOSED) this.notice = ActionService._KEPT
  }

  /**
   * @param {HeldItems} held
   * @param {string} folder
   * @returns {TransferRequest}
   */
  _requestOf(held, folder) {
    return { action: held.action, paths: held.paths, to: folder, clash: 'ask' }
  }

  /**
   * @param {string} drive
   * @param {TransferRequest} request
   */
  async _transfer(drive, request) {
    this._aim(drive, request.to)
    const reply = await ReplyUtils.of(() => this.serverClient.transfer(drive, request))
    this.clashHint = ActionService._DRIVE_HINT
    this._afterSend(reply, (rule) => this._transfer(drive, { ...request, clash: rule }))
  }

  /**
   * @param {ServerReply} reply
   * @param {(rule: 'replace' | 'keep_both' | 'skip') => Promise<void>} retry
   */
  _afterSend(reply, retry) {
    if (reply.clashes.length > 0) return this._askClash(reply.clashes, retry)
    this._report(reply)
    this.showJobs = reply.ok
  }

  /**
   * @param {string[]} names
   * @param {(rule: 'replace' | 'keep_both' | 'skip') => Promise<void>} retry
   */
  _askClash(names, retry) {
    this.clashNames = names
    this._retry = retry
    this.dialog = 'clash'
  }

  /**
   * @param {KeyboardEvent} event
   * @returns {string}
   */
  _commandOf(event) {
    return [event.key, `held-${event.key.toLowerCase()}`][Number(this._isHeld(event))]
  }

  /**
   * @param {KeyboardEvent} event
   * @returns {boolean}
   */
  _isHeld(event) {
    return event.metaKey || event.ctrlKey
  }

  /**
   * @param {KeyboardEvent} event
   * @param {string} drive
   * @param {string} folder
   * @param {string[]} paths
   */
  async _runCommand(event, drive, folder, paths) {
    const commands = {
      F2: () => this.startRename(event, drive, paths),
      Delete: () => this.trash(null, drive, paths),
      'held-backspace': () => this.trash(null, drive, paths),
      'held-c': () => this.copy(null, drive, paths),
      'held-x': () => this.cut(null, drive, paths),
      'held-v': () => this.paste(null, drive, folder),
    }
    await commands[this._commandOf(event)]?.()
  }

  async _loadTrash() {
    const records = await this.serverClient.getTrash(this._drive)
    this.trashRows = TrashUtils.rowsOf(records ?? [])
  }
}
