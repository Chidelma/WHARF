import { ReplyUtils } from '/shared/utils/ReplyUtils.js'
import { SizeUtils } from '/shared/utils/SizeUtils.js'

@Service
export default class SettingsService {
  static _LIMITS_SAVED = 'The limits are saved.'
  static _NOBODY = /** @type {PersonView} */ ({ id: '', name: '', admin: false, network: false })
  static _EMPTY = /** @type {PeopleReport} */ ({ drives: [], limits: {}, people: [] })

  /** @type {PeopleClient} */
  @Needs
  peopleClient
  /** @type {DocumentTitle} */
  @Needs
  documentTitle
  ready = false
  busy = false
  /** @type {PeopleDrive[]} */
  drives = []
  /** @type {LimitForm} */
  limits = { file: '', person: '' }
  /** @type {PersonView[]} */
  people = []
  askedDrive = ''
  driveNotice = ''
  limitNotice = ''
  limitsSaved = ''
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
    this.ready = true
  }

  /**
   * @param {Event | null} event
   * @param {string} id
   */
  askDrive(event, id) {
    this.askedDrive = id
    this.driveNotice = ''
  }

  /**
   * @param {Event | null} event
   * @param {string} id
   * @param {boolean} open
   */
  async setDrive(event, id, open) {
    const reply = await this._change(() => this.peopleClient.setDrive(id, { open }))
    this.driveNotice = reply.message
    this.askedDrive = ''
  }

  /**
   * @param {Event} event
   * @param {keyof LimitForm} field
   */
  typeLimit(event, field) {
    const input = /** @type {HTMLInputElement} */ (event.target)
    this.limits = { ...this.limits, [field]: input.value }
    this.limitsSaved = ''
  }

  /** @param {Event | null} event */
  async saveLimits(event) {
    const limits = { file_bytes: SizeUtils.bytesOf(this.limits.file), person_bytes: SizeUtils.bytesOf(this.limits.person) }
    const reply = await this._change(() => this.peopleClient.setLimits(limits))
    this.limitNotice = reply.message
    this.limitsSaved = ['', SettingsService._LIMITS_SAVED][Number(reply.ok)]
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
    const { drives, limits, people } = this._reportOf(report)
    this.drives = drives
    this.limits = { file: SizeUtils.gigabytesOf(limits.file_bytes), person: SizeUtils.gigabytesOf(limits.person_bytes) }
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
}
