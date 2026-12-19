import { FocusUtils } from '/shared/utils/FocusUtils.js'
import { ReplyUtils } from '/shared/utils/ReplyUtils.js'

@Service
export default class MirrorService {
  static _STARTING = 'Checking the bucket. This can take a few seconds.'
  static _RESTORING = 'Starting the restore.'
  static _ARROW = ' → '
  static _RESTORE_STATE = 'restoring'
  static _STATE_TEXTS = {
    starting: 'Starting',
    syncing: 'Copying changes',
    restoring: 'Restoring',
    idle: 'Up to date',
    paused: 'Paused',
    drive_missing: 'Drive not connected',
    drive_unconfirmed: 'Check the drive',
    needs_approval: 'Waiting for your OK',
    failed: 'Stopped by a problem',
  }
  static _TONES = {
    starting: 'busy',
    syncing: 'busy',
    restoring: 'busy',
    idle: 'good',
    paused: 'quiet',
    drive_missing: 'warning',
    drive_unconfirmed: 'warning',
    needs_approval: 'warning',
    failed: 'error',
  }

  /** @type {ServerClient} */
  @Needs
  serverClient
  /** @type {MirrorClient} */
  @Needs
  mirrorClient
  applicationEventPublisher
  _returnPlace = ''
  /** @type {MirrorRow[]} */
  rows = []
  local = false
  starting = false
  busy = false
  notice = ''
  /** @type {MirrorForm} */
  form = { drive: '', bucket: '' }
  /** @type {MirrorChoice[]} */
  driveChoices = []
  /** @type {MirrorChoice[]} */
  bucketChoices = []
  stoppingId = ''
  stoppingTitle = ''
  restoringId = ''
  restoringTitle = ''
  restoreDrive = ''

  /** @param {AdminVisit} visit */
  @OnEvent
  async adminVisit(visit) {
    await this.load()
  }

  async load() {
    const [list, settings] = await Promise.all([this.serverClient.getMirrors(), this.serverClient.getBucketSettings()])
    this._show(list)
    this.local = this._localOf(settings)
  }

  /** @param {MirrorList} list */
  @OnEvent
  changed(list) {
    this._show(list)
  }

  /**
   * @param {Event | null} event
   * @param {string} driveId
   */
  async startMirror(event, driveId) {
    const [drives, buckets] = await Promise.all([this.serverClient.getDrives(), this.serverClient.getBuckets()])
    const sharedDrives = this._sharedOnly(this._listOf(drives))
    this.driveChoices = this._without(this._choicesOf(sharedDrives), this.rows.map((row) => row.driveId))
    this.bucketChoices = this._without(this._choicesOf(this._listOf(buckets)), this.rows.map((row) => row.bucketId))
    this.form = { drive: MirrorService._chosenDrive(driveId, this._firstId(this.driveChoices)), bucket: this._firstId(this.bucketChoices) }
    this._returnPlace = MirrorService._placeOf(driveId)
    this.notice = ''
    this.starting = true
    FocusUtils.intoDialog(event)
  }

  /** @param {Event | null} event */
  closeStart(event) {
    this.starting = false
    this.notice = ''
    FocusUtils.into(event, this._returnPlace)
  }

  /**
   * @param {Event} event
   * @param {keyof MirrorForm} field
   */
  choose(event, field) {
    const select = /** @type {HTMLSelectElement} */ (event.target)
    this.form = { ...this.form, [field]: select.value }
  }

  /** @param {Event | null} event */
  async start(event) {
    this.busy = true
    this.notice = MirrorService._STARTING
    const reply = await ReplyUtils.of(() => this.serverClient.addMirror(this.form))
    this.busy = false
    this._afterStart(reply, event)
    this._show(await this.serverClient.getMirrors())
  }

  /**
   * @param {Event | null} event
   * @param {string} id
   */
  async syncNow(event, id) {
    await this._act(() => this.serverClient.syncMirror(id))
  }

  /**
   * @param {Event | null} event
   * @param {string} id
   * @param {boolean} paused
   */
  async setPaused(event, id, paused) {
    await this._act(() => this.serverClient.pauseMirror(id, { paused }))
  }

  /**
   * @param {Event | null} event
   * @param {string} id
   */
  async allowDeletes(event, id) {
    await this._act(() => this.serverClient.allowMirrorDeletes(id))
  }

  /**
   * @param {Event | null} event
   * @param {string} id
   */
  async useDrive(event, id) {
    await this._act(() => this.serverClient.useMirrorDrive(id))
  }

  /**
   * @param {Event | null} event
   * @param {string} id
   * @param {string} title
   * @param {string} place
   */
  askStop(event, id, title, place) {
    this.stoppingId = id
    this.stoppingTitle = title
    this._returnPlace = MirrorService._placeOf(place)
    FocusUtils.intoDialog(event)
  }

  /** @param {Event | null} event */
  cancelStop(event) {
    this.stoppingId = ''
    this.stoppingTitle = ''
    FocusUtils.into(event, this._returnPlace)
  }

  /** @param {Event | null} event */
  async stop(event) {
    const id = this.stoppingId
    this.cancelStop(event)
    await this._act(() => this.serverClient.removeMirror(id))
  }

  /**
   * @param {Event | null} event
   * @param {string} id
   * @param {string} title
   * @param {string} place
   */
  async askRestore(event, id, title, place) {
    this._returnPlace = MirrorService._placeOf(place)
    const drives = await this.serverClient.getDrives()
    this.driveChoices = this._choicesOf(this._writableOnly(this._listOf(drives)))
    this.restoreDrive = this._firstId(this.driveChoices)
    this.restoringTitle = title
    this.notice = ''
    this.restoringId = id
    FocusUtils.intoDialog(event)
  }

  /** @param {Event} event */
  chooseRestoreDrive(event) {
    const select = /** @type {HTMLSelectElement} */ (event.target)
    this.restoreDrive = select.value
  }

  /** @param {Event | null} event */
  closeRestore(event) {
    this.restoringId = ''
    this.notice = ''
    FocusUtils.into(event, this._returnPlace)
  }

  /** @param {Event | null} event */
  async restore(event) {
    this.busy = true
    this.notice = MirrorService._RESTORING
    const id = this.restoringId
    const reply = await ReplyUtils.of(() => this.serverClient.restoreMirror(id, { drive: this.restoreDrive }))
    this.busy = false
    this._afterRestore(reply, event)
  }

  /** @param {() => Promise<MirrorList | void>} work */
  async _act(work) {
    const reply = await ReplyUtils.of(work)
    this.notice = reply.message
    this._show(await this.serverClient.getMirrors())
  }

  /**
   * @param {ServerReply} reply
   * @param {Event | null} event
   */
  _afterStart(reply, event) {
    if (!reply.ok) {
      this.notice = reply.message
      return
    }
    this.closeStart(event)
  }

  /**
   * @param {ServerReply} reply
   * @param {Event | null} event
   */
  _afterRestore(reply, event) {
    if (!reply.ok) {
      this.notice = reply.message
      return
    }
    this.closeRestore(event)
  }

  /** @param {MirrorList | void} list */
  _show(list) {
    this.rows = this._mirrorsOf(list).map((view) => this._rowOf(view))
    /** @type {MirrorMarks} */
    const marks = { rows: this.rows }
    this.applicationEventPublisher.publishEvent(marks, true)
  }

  /**
   * @param {string | undefined} driveId
   * @param {string} first
   * @returns {string}
   */
  static _chosenDrive(driveId, first) {
    return driveId ?? first
  }

  /**
   * @param {string | undefined} place
   * @returns {string}
   */
  static _placeOf(place) {
    return `[data-place="${place}"]`
  }

  /**
   * @param {MirrorView} view
   * @returns {MirrorRow}
   */
  _rowOf(view) {
    return {
      id: view.id,
      title: view.drive_name + MirrorService._ARROW + view.bucket_name,
      driveId: view.drive_id,
      driveName: view.drive_name,
      bucketId: view.bucket_id,
      bucketName: view.bucket_name,
      stateText: this._stateText(view),
      detailText: this._detailOf(view),
      tone: MirrorService._TONES[view.state],
      paused: view.paused,
      canApprove: view.state === 'needs_approval',
      canConfirm: view.state === 'drive_unconfirmed',
      canRestore: view.state === 'drive_missing',
    }
  }

  /**
   * @param {MirrorView} view
   * @returns {string}
   */
  _stateText(view) {
    const text = MirrorService._STATE_TEXTS[view.state]
    if (view.state === MirrorService._RESTORE_STATE) {
      return `${text} ${view.done} of ${view.total}`
    }
    return text
  }

  /**
   * @param {MirrorList | void} list
   * @returns {MirrorView[]}
   */
  _mirrorsOf(list) {
    return list ? list.mirrors : []
  }

  /**
   * @param {MirrorView} view
   * @returns {string}
   */
  _detailOf(view) {
    return [view.detail, ...view.problems].filter((text) => text !== '').join(' ')
  }

  /**
   * @template T
   * @param {T[] | void} items
   * @returns {T[]}
   */
  _listOf(items) {
    return items || []
  }

  /**
   * @param {DriveView[]} drives
   * @returns {DriveView[]}
   */
  _sharedOnly(drives) {
    return drives.filter((drive) => drive.shared)
  }

  /**
   * @param {DriveView[]} drives
   * @returns {DriveView[]}
   */
  _writableOnly(drives) {
    return drives.filter((drive) => drive.writable)
  }

  /**
   * @param {{ id: string, name: string }[]} items
   * @returns {MirrorChoice[]}
   */
  _choicesOf(items) {
    return items.map((item) => ({ id: item.id, name: item.name }))
  }

  /**
   * @param {MirrorChoice[]} choices
   * @param {string[]} usedIds
   * @returns {MirrorChoice[]}
   */
  _without(choices, usedIds) {
    return choices.filter((choice) => !usedIds.includes(choice.id))
  }

  /**
   * @param {BucketSettings | void} settings
   * @returns {boolean}
   */
  _localOf(settings) {
    return settings?.local === true
  }

  /**
   * @param {MirrorChoice[]} choices
   * @returns {string}
   */
  _firstId(choices) {
    return choices.length > 0 ? choices[0].id : ''
  }
}
