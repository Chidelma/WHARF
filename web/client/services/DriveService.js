import { ReplyUtils } from '/shared/utils/ReplyUtils.js'
import { SizeUtils } from '/shared/utils/SizeUtils.js'

@Service
export default class DriveService {
  static _MINE = 'mine'
  static _SHARED = 'shared'
  static _UNKNOWN_SPACE = 'Space unknown'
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
  /** @type {DriveChoice[]} */
  choices = []
  current = ''
  /** @type {DriveRow[]} */
  homes = []
  /** @type {DriveGroup[]} */
  groups = []
  hereTitle = ''
  /** @type {DriveRow[]} */
  whole = []
  /** @type {StorageRow[]} */
  storage = []
  trashId = ''
  trashName = ''
  /** @type {SpaceView | void} */
  _space = undefined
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
    this.#greetWhenAdmin()
    this.#openFirst()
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

  /** @param {Event} event */
  chooseDrive(event) {
    const select = /** @type {HTMLSelectElement} */ (event.target)
    this.#choose(select.value)
    this.#openOrExplain(this.#rowsHere()[0])
  }

  /** @param {JobsSettled} settled */
  @OnEvent
  async settled(settled) {
    await this.#loadSpace()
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
  async placeShown(shown) {
    this.showHelp = false
    const rows = this.rows.filter((row) => row.id === shown.place.drive)
    rows.forEach((row) => this.#follow(row))
    await this.#loadSpace()
  }

  /** @returns {'admin' | 'person'} */
  #visitorOf() {
    return this._drives.some((drive) => drive.vault) ? DriveService._PERSON : DriveService._ADMIN
  }

  #greetWhenAdmin() {
    if (this.visitor === DriveService._ADMIN) this.#greetAdmin()
  }

  #openFirst() {
    this.rows.filter((row) => row.shared).slice(0, 1).forEach((row) => this.#open(row))
  }

  /** @param {DriveRow} row */
  #openOrExplain(row) {
    if (row.shared) this.#open(row)
    else this.explain(null, row.id)
  }

  /** @param {DriveRow} row */
  #open({ id, name, shared, writable }) {
    /** @type {DriveShared} */
    const place = { id, name, shared, writable }
    this.applicationEventPublisher.publishEvent(place, true)
  }

  /** @param {DriveRow} row */
  #follow(row) {
    this.#choose(row.drive)
    const [trash] = [...[row, ...this.homes].filter((place) => place.place !== DriveService._SHARED), row]
    this.trashId = trash.id
    this.trashName = trash.name
  }

  /** @param {string} drive */
  #choose(drive) {
    this._space = [undefined, this._space][Number(drive === this.current)]
    this.current = drive
    this.#build()
  }

  /** @returns {DriveRow[]} */
  #rowsHere() {
    return this.#rowsOn(this.current)
  }

  /**
   * @param {string} drive
   * @returns {DriveRow[]}
   */
  #rowsOn(drive) {
    return this.rows.filter((row) => row.drive === drive)
  }

  async #loadSpace() {
    await Promise.all(this.homes.filter(DriveService._isMine).map((row) => this.#askSpace(row.id)))
    this.#build()
  }

  /** @param {string} id */
  async #askSpace(id) {
    await ReplyUtils.of(async () => {
      this._space = await this.serverClient.getSpace(id)
    })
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
    this.choices = this.#choicesOf()
    this.current = this.#keyNow()
    this.homes = this.#rowsHere().filter((row) => row.place !== '')
    this.groups = this.#groupsOf()
    this.hereTitle = this.#hereTitleOf()
    this.whole = this.#rowsHere().filter((row) => row.place === '')
    this.canSignIn = this.#mayJoin()
    this.storage = this.#storageOf()
  }

  /** @returns {boolean} */
  #mayJoin() {
    return [this.rows.some((row) => row.open), !this.rows.some(DriveService._isMine)].every(Boolean)
  }

  /** @returns {string} */
  #keyNow() {
    const now = this.choices.find((choice) => choice.id === this.current)
    return [now, ...this.choices].find(Boolean)?.id ?? ''
  }

  /** @returns {DriveGroup[]} */
  #groupsOf() {
    const groups = { admin: () => [{ id: this.current, title: '', rows: this.homes }], person: () => this.#everyGroup() }
    return groups[this.#visitorOf()]()
  }

  /** @returns {string} */
  #hereTitleOf() {
    return this.groups.filter((group) => group.id === this.current).map((group) => group.title).join('')
  }

  /** @returns {DriveGroup[]} */
  #everyGroup() {
    return this.choices.map((choice) => ({ id: choice.id, title: this.#titleOf(choice), rows: this.#rowsOn(choice.id) }))
  }

  /**
   * @param {DriveChoice} choice
   * @returns {string}
   */
  #titleOf(choice) {
    return this.choices.length > 1 ? choice.name : ''
  }

  /** @returns {DriveChoice[]} */
  #choicesOf() {
    const names = new Map(this.rows.map((row) => [row.drive, row.driveName]))
    return [...names].map(([id, name]) => ({ id, name }))
  }

  /** @returns {StorageRow[]} */
  #storageOf() {
    const own = this.#ownStorage(this._space)
    const whole = this.#rowsHere().map((row) => ({ usedBytes: row.usedBytes, totalBytes: row.totalBytes, text: row.spaceText }))
    return [...own, ...whole].filter((row) => row.totalBytes > 0).slice(0, 1)
  }

  /**
   * @param {SpaceView | void} space
   * @returns {StorageRow[]}
   */
  #ownStorage(space) {
    const limit = this.#bytesOf(space?.person_bytes)
    const used = this.#bytesOf(space?.used_bytes)
    return [{ usedBytes: Math.min(used, limit), totalBytes: limit, text: `${SizeUtils.of(used)} of ${SizeUtils.of(limit)} used` }]
  }

  /**
   * @param {DriveView[] | void} drives
   * @returns {DriveView[]}
   */
  #listOf(drives) {
    return drives || []
  }

  /**
   * @param {DriveRow} drive
   * @returns {boolean}
   */
  static _isMine(drive) {
    return drive.place === DriveService._MINE
  }

  /**
   * @param {DriveView} drive
   * @returns {string}
   */
  static _placeOf(drive) {
    return drive.place ?? ''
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
   * @param {DriveView} drive
   * @returns {DriveRow}
   */
  #rowOf(drive) {
    const total = this.#bytesOf(drive.total_bytes)
    const mirror = this.#mirrorOf(drive.id)
    return {
      id: drive.id,
      name: drive.name,
      path: drive.path,
      drive: drive.drive,
      driveName: drive.drive_name,
      place: DriveService._placeOf(drive),
      open: drive.open === true,
      shared: drive.shared,
      writable: drive.writable,
      spaceText: this.#spaceText(drive),
      usedBytes: total - this.#bytesOf(drive.free_bytes),
      totalBytes: total,
      mirrored: mirror.id !== '',
      canMirror: DriveService._canMirror(drive, mirror),
      mirror,
    }
  }

  /**
   * @param {number | null | undefined} bytes
   * @returns {number}
   */
  #bytesOf(bytes) {
    return bytes ?? 0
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
