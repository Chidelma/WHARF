import { ReplyUtils } from '/shared/utils/ReplyUtils.js'

@Service
export default class SettingsService {
  static _VAULTS = 'Vaults'
  static _WINDOWS_MARK = '\\'
  static _MARKS = ['/', SettingsService._WINDOWS_MARK]
  static _NOBODY = /** @type {PersonView} */ ({ id: '', name: '', admin: false, network: false })
  static _EMPTY = /** @type {PeopleReport} */ ({ vaults_folder: '', shared_folder: '', vaults_connected: false, people: [] })

  /** @type {PeopleClient} */
  @Needs
  peopleClient
  /** @type {ServerClient} */
  @Needs
  serverClient
  /** @type {DocumentTitle} */
  @Needs
  documentTitle
  ready = false
  busy = false
  vaultsFolder = ''
  sharedFolder = ''
  vaultsConnected = false
  /** @type {PersonView[]} */
  people = []
  /** @type {VaultPlace[]} */
  places = []
  place = ''
  vaultsNotice = ''
  peopleNotice = ''
  saved = ''
  /** @type {'' | 'admin' | 'password' | 'remove'} */
  question = ''
  /** @type {PersonView} */
  person = SettingsService._NOBODY
  password = ''

  @OnStart
  async initialize() {
    this.documentTitle.set("Settings - Sluice")
    this._show(await this.peopleClient.getReport())
    this.places = this._placesOf(await this.serverClient.getDrives())
    this.place = this._placeNow()
    this.ready = true
  }

  /** @param {Event} event */
  choosePlace(event) {
    const select = /** @type {HTMLSelectElement} */ (event.target)
    this.place = select.value
  }

  /** @param {Event | null} event */
  async savePlace(event) {
    const reply = await this._change(() => this.peopleClient.chooseVaults({ drive: this.place }))
    this.vaultsNotice = reply.message
  }

  /**
   * @param {Event | null} event
   * @param {'admin' | 'password' | 'remove'} question
   * @param {string} id
   */
  ask(event, question, id) {
    this._close()
    this.saved = ''
    this.person = this._personOf(id)
    this.question = question
  }

  /** @param {Event | null} event */
  cancel(event) {
    this._close()
  }

  /** @param {Event} event */
  typePassword(event) {
    const input = /** @type {HTMLInputElement} */ (event.target)
    this.password = input.value
  }

  /** @param {Event | null} event */
  async changeAdmin(event) {
    const { id, name, admin } = this.person
    const answers = [`${name} is an admin now.`, `${name} is not an admin any more.`]
    await this._answer(() => this.peopleClient.setAdmin(id, { admin: !admin }), answers[Number(admin)])
  }

  /** @param {Event | null} event */
  async setPassword(event) {
    const { id, name } = this.person
    await this._answer(() => this.peopleClient.setPassword(id, { password: this.password }), `${name} has a new password. Tell it to them in a safe way.`)
  }

  /** @param {Event | null} event */
  async removePerson(event) {
    const { id, name } = this.person
    await this._answer(() => this.peopleClient.removePerson(id), `${name} is removed. Their files are still in the Vaults folder.`)
  }

  /**
   * @param {() => Promise<PeopleReport | void>} work
   * @param {string} done
   */
  async _answer(work, done) {
    const reply = await this._change(work)
    this.peopleNotice = reply.message
    this._finishWhen(reply.ok, done)
  }

  /**
   * @param {boolean} ok
   * @param {string} done
   */
  _finishWhen(ok, done) {
    if (ok) this._finish(done)
  }

  /** @param {string} done */
  _finish(done) {
    this._close()
    this.saved = done
  }

  _close() {
    this.question = ''
    this.password = ''
    this.peopleNotice = ''
    this.person = SettingsService._NOBODY
  }

  /**
   * @param {() => Promise<PeopleReport | void>} work
   * @returns {Promise<ServerReply>}
   */
  async _change(work) {
    this.busy = true
    const reply = await ReplyUtils.of(async () => this._show(await work()))
    this.busy = false
    return reply
  }

  /** @param {PeopleReport | void} report */
  _show(report) {
    const { vaults_folder, shared_folder, vaults_connected, people } = this._reportOf(report)
    this.vaultsFolder = vaults_folder
    this.sharedFolder = shared_folder
    this.vaultsConnected = vaults_connected
    this.people = people
  }

  /**
   * @param {PeopleReport | void} report
   * @returns {PeopleReport}
   */
  _reportOf(report) {
    return report || SettingsService._EMPTY
  }

  /**
   * @param {string} id
   * @returns {PersonView}
   */
  _personOf(id) {
    return this.people.find((person) => person.id === id) ?? SettingsService._NOBODY
  }

  /**
   * @param {DriveView[] | void} drives
   * @returns {VaultPlace[]}
   */
  _placesOf(drives) {
    return this._listOf(drives).filter((drive) => drive.writable).map((drive) => SettingsService._placeOf(drive))
  }

  /**
   * @param {DriveView[] | void} drives
   * @returns {DriveView[]}
   */
  _listOf(drives) {
    return drives || []
  }

  /**
   * @param {DriveView} drive
   * @returns {VaultPlace}
   */
  static _placeOf(drive) {
    const mark = SettingsService._MARKS[Number(drive.path.includes(SettingsService._WINDOWS_MARK))]
    return { id: drive.id, name: drive.name, folder: [drive.path.replace(/[\\/]$/, ''), SettingsService._VAULTS].join(mark) }
  }

  /** @returns {string} */
  _placeNow() {
    const now = this.places.find((place) => place.folder === this.vaultsFolder)
    return [now, ...this.places].find(Boolean)?.id ?? ''
  }
}
