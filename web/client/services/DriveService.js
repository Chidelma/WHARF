import { ReplyUtils } from '/shared/utils/ReplyUtils.js'
import { SizeUtils } from '/shared/utils/SizeUtils.js'

@Service
export default class DriveService {
  static _HOME = 'home'
  static _MINE = 'mine'
  static _KINDS = ['internal', 'external', 'network']
  static _KIND_NAMES = { internal: 'Internal', external: 'External', network: 'Network' }
  static _UNKNOWN_SPACE = 'Space unknown'
  static _NOT_SHARED = 'Not shared'
  static _SHARED = ''
  static _PERSON = /** @type {'person'} */ ('person')
  static _ADMIN = /** @type {'admin'} */ ('admin')
  static _NO_MIRROR = /** @type {MirrorRow} */ ({ id: '', title: '', driveId: '', driveName: '', bucketId: '', bucketName: '', stateText: '', detailText: '', tone: '', paused: false, canApprove: false, canConfirm: false, canRestore: false })
  static _READ_ONLY = /** @type {ShareRequest['access']} */ ('read-only')
  static _READ_WRITE = /** @type {ShareRequest['access']} */ ('read-write')

  /** @type {ServerClient} */
  @Needs
  serverClient
  applicationEventPublisher
  /** @type {DriveRow[]} */
  rows = []
  /** @type {DriveGroup[]} */
  groups = []
  /** @type {DriveRow[]} */
  homes = []
  /** @type {DriveRow[]} */
  storage = []
  canSignIn = false
  /** @type {DriveView[]} */
  _drives = []
  /** @type {MirrorRow[]} */
  _mirrors = []
  showHelp = false
  /** @type {DriveRow | null} */
  help = null
  /** @type {ShareRequest['access']} */
  access = DriveService._READ_ONLY
  busy = false
  notice = ''
  /** @type {'' | 'admin' | 'person'} */
  visitor = ''

  @OnStart
  async initialize() {
    await this.load()
    this.visitor = this.#visitorOf()
    this.#greet()
  }

  async load() {
    this._drives = this.#listOf(await this.serverClient.getDrives())
    this.#build()
  }

  /** @param {MirrorMarks} marks */
  @OnEvent
  mirrorMarks(marks) {
    this._mirrors = marks.rows
    this.#build()
  }

  /**
   * @param {Event | null} event
   * @param {string} id
   */
  explain(event, id) {
    this.#showHelpFor(id)
    this.notice = ''
    this.showHelp = true
    /** @type {ShareHelp} */
    const help = { id }
    this.applicationEventPublisher.publishEvent(help, false)
  }

  /**
   * @param {Event | null} event
   * @param {ShareRequest['access']} access
   */
  chooseAccess(event, access) {
    this.access = access
  }

  /** @param {Event | null} event */
  async share(event) {
    await this.#save((id) => this.serverClient.shareDrive(id, { access: this.access }))
  }

  /** @param {Event | null} event */
  async stopSharing(event) {
    await this.#save((id) => this.serverClient.stopSharing(id))
  }

  /** @param {Event | null} event */
  closeHelp(event) {
    this.showHelp = false
  }

  /** @param {PlaceShown} shown */
  @OnEvent
  placeShown(shown) {
    this.showHelp = false
  }

  /** @returns {'admin' | 'person'} */
  #visitorOf() {
    return this._drives.some((drive) => drive.vault) ? DriveService._PERSON : DriveService._ADMIN
  }

  #greet() {
    if (this.visitor === DriveService._PERSON) this.#openVault()
    else this.#greetAdmin()
  }

  #openVault() {
    const { id, name, shared, writable } = this._drives[0]
    /** @type {DriveShared} */
    const vault = { id, name, shared, writable }
    this.applicationEventPublisher.publishEvent(vault, true)
  }

  #greetAdmin() {
    /** @type {AdminVisit} */
    const visit = { admin: true }
    this.applicationEventPublisher.publishEvent(visit, true)
  }

  /** @param {(id: string) => Promise<void>} work */
  async #save(work) {
    const id = /** @type {DriveRow} */ (this.help).id
    this.busy = true
    const reply = await ReplyUtils.of(() => work(id))
    this.notice = reply.message
    await this.load()
    this.busy = false
    this.#tellWhen(reply.ok, id)
  }

  /**
   * @param {boolean} saved
   * @param {string} id
   */
  #tellWhen(saved, id) {
    if (saved) this.#tell(id)
  }

  /** @param {string} id */
  #tell(id) {
    this.#showHelpFor(id)
    const row = this.#driveOf(id)
    /** @type {DriveShared} */
    const change = { id, name: row.name, shared: row.shared, writable: row.writable }
    this.applicationEventPublisher.publishEvent(change, false)
  }

  /** @param {string} id */
  #showHelpFor(id) {
    this.help = this.#driveOf(id)
    this.access = this.help.writable ? DriveService._READ_WRITE : DriveService._READ_ONLY
  }

  /**
   * @param {string} id
   * @returns {DriveRow}
   */
  #driveOf(id) {
    return /** @type {DriveRow} */ (this.rows.find((row) => row.id === id))
  }

  #build() {
    this.rows = this._drives.map((drive) => this.#rowOf(drive))
    this.homes = this.rows.filter((row) => row.home)
    this.canSignIn = this.homes.length > 0 && !this._drives.some(DriveService._isMine)
    this.storage = this.homes.slice(0, 1).filter((row) => row.totalBytes > 0)
    this.groups = DriveService._KINDS.map((kind) => this.#groupOf(kind)).filter(DriveService._filled)
  }

  /**
   * @param {DriveView[] | void} drives
   * @returns {DriveView[]}
   */
  #listOf(drives) {
    return drives || []
  }

  /**
   * @param {string} kind
   * @returns {DriveGroup}
   */
  #groupOf(kind) {
    return { title: DriveService._KIND_NAMES[kind], rows: this.rows.filter((row) => row.kind === kind) }
  }

  /**
   * @param {DriveView} drive
   * @returns {boolean}
   */
  static _isMine(drive) {
    return drive.place === DriveService._MINE
  }

  /**
   * @param {DriveGroup} group
   * @returns {boolean}
   */
  static _filled(group) {
    return group.rows.length > 0
  }

  /**
   * @param {string} driveId
   * @returns {MirrorRow}
   */
  #mirrorOf(driveId) {
    return this._mirrors.find((mirror) => mirror.driveId === driveId) ?? DriveService._NO_MIRROR
  }

  /**
   * @param {DriveView} drive
   * @param {MirrorRow} mirror
   * @returns {boolean}
   */
  static _canMirror(drive, mirror) {
    return [drive.shared, !drive.place, mirror.id === ''].every(Boolean)
  }

  /**
   * @param {string} name
   * @param {MirrorRow} mirror
   * @returns {string}
   */
  #labelOf(name, mirror) {
    return mirror.id === '' ? name : `${name} (Mirrored - ${mirror.bucketName})`
  }

  /**
   * @param {DriveView} drive
   * @returns {DriveRow}
   */
  #rowOf(drive) {
    const total = this.#bytesOf(drive.total_bytes)
    const mirror = this.#mirrorOf(drive.id)
    return {
      id: drive.id,
      name: drive.name,
      label: this.#labelOf(drive.name, mirror),
      kind: this.#kindOf(drive),
      path: drive.path,
      shared: drive.shared,
      writable: drive.writable,
      detailText: this.#noteOf(drive.shared),
      spaceText: this.#spaceText(drive),
      usedBytes: total - this.#bytesOf(drive.free_bytes),
      totalBytes: total,
      home: drive.place !== undefined,
      mirrored: mirror.id !== '',
      canMirror: DriveService._canMirror(drive, mirror),
      mirror,
    }
  }

  /**
   * @param {DriveView} drive
   * @returns {string}
   */
  #kindOf(drive) {
    return drive.place ? DriveService._HOME : drive.kind
  }

  /**
   * @param {number | null} bytes
   * @returns {number}
   */
  #bytesOf(bytes) {
    return bytes ?? 0
  }

  /**
   * @param {boolean} shared
   * @returns {string}
   */
  #noteOf(shared) {
    return shared ? DriveService._SHARED : DriveService._NOT_SHARED
  }

  /**
   * @param {DriveView} drive
   * @returns {string}
   */
  #spaceText(drive) {
    return drive.total_bytes === null ? DriveService._UNKNOWN_SPACE : this.#freeText(drive)
  }

  /**
   * @param {DriveView} drive
   * @returns {string}
   */
  #freeText(drive) {
    const free = SizeUtils.of(this.#bytesOf(drive.free_bytes))
    return `${free} free of ${SizeUtils.of(this.#bytesOf(drive.total_bytes))}`
  }
}
