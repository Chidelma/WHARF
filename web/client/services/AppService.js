import { AddressUtils } from '/shared/utils/AddressUtils.js'
import { ReplyUtils } from '/shared/utils/ReplyUtils.js'
import { SizeUtils } from '/shared/utils/SizeUtils.js'

@Service
export default class AppService {
  static _SECOND = 1000
  static _AND = ', '
  static _NO_KEY = /** @type {AppKey} */ ({ name: '', access_key: '', secret_key: '' })
  static _NO_FORM = /** @type {AppForm} */ ({ name: '', drive: '', file: '', space: '', addresses: '' })
  static _EMPTY = /** @type {AppReport} */ ({ address: '', port: 0, guarded: true, drives: [], apps: [] })

  /** @type {AppClient} */
  @Needs
  appClient
  ready = false
  busy = false
  address = ''
  port = 0
  guarded = true
  /** @type {AppDrive[]} */
  drives = []
  /** @type {AppRow[]} */
  rows = []
  /** @type {AppView[]} */
  _apps = []
  /** @type {AppForm} */
  form = AppService._NO_FORM
  /** @type {AppKey} */
  key = AppService._NO_KEY
  /** @type {'' | 'add' | 'addresses' | 'limits' | 'key' | 'remove'} */
  question = ''
  asked = ''
  notice = ''
  saved = ''

  @OnStart
  async initialize() {
    this._show(await this.appClient.getReport())
    this.ready = true
  }

  /**
   * @param {Event | null} event
   * @param {'add' | 'addresses' | 'limits' | 'key' | 'remove'} question
   * @param {string} name
   */
  ask(event, question, name) {
    this._start()
    this.question = question
    this.asked = name
    this.form = this._formOf(name)
  }

  /** @param {Event | null} event */
  cancel(event) {
    this._close()
  }

  /** @param {Event | null} event */
  hideKey(event) {
    this.key = AppService._NO_KEY
  }

  /**
   * @param {Event} event
   * @param {keyof AppForm} field
   */
  type(event, field) {
    const input = /** @type {HTMLInputElement} */ (event.target)
    this.form = { ...this.form, [field]: input.value }
  }

  /** @param {Event | null} event */
  async add(event) {
    const { name, drive, addresses } = this.form
    const allow = AddressUtils.listOf(addresses)
    await this._takeKey(() => this.appClient.add({ name: name.trim(), drive, allow }))
  }

  /** @param {Event | null} event */
  async saveAddresses(event) {
    const allow = AddressUtils.listOf(this.form.addresses)
    await this._change(() => this.appClient.setAllow(this.asked, { allow }), `The addresses of ${this.asked} are saved.`)
  }

  /** @param {Event | null} event */
  async renewKey(event) {
    await this._takeKey(() => this.appClient.renewKey(this.asked))
  }

  /** @param {Event | null} event */
  async saveLimits(event) {
    const limits = { file_bytes: SizeUtils.bytesOf(this.form.file), space_bytes: SizeUtils.bytesOf(this.form.space) }
    await this._change(() => this.appClient.setLimits(this.asked, limits), `The limits of ${this.asked} are saved.`)
  }

  /** @param {Event | null} event */
  async remove(event) {
    await this._change(() => this.appClient.remove(this.asked), `${this.asked} is removed. Its key does not work any more, and its files are still in the folder Apps/${this.asked}.`)
  }

  /** @param {() => Promise<AppKey | void>} work */
  async _takeKey(work) {
    await this._answer(async () => {
      const key = await work()
      this._show(await this.appClient.getReport())
      this.key = this._keyOf(key)
    }, '')
  }

  /**
   * @param {() => Promise<AppReport | void>} work
   * @param {string} done
   */
  async _change(work, done) {
    await this._answer(async () => this._show(await work()), done)
  }

  /**
   * @param {() => Promise<void>} work
   * @param {string} done
   */
  async _answer(work, done) {
    this.busy = true
    const reply = await ReplyUtils.of(work)
    this.busy = false
    this.notice = reply.message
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

  _start() {
    this._close()
    this.saved = ''
    this.key = AppService._NO_KEY
  }

  _close() {
    this.question = ''
    this.asked = ''
    this.notice = ''
    this.form = AppService._NO_FORM
  }

  /** @param {AppReport | void} report */
  _show(report) {
    const { address, port, guarded, drives, apps } = this._reportOf(report)
    this.address = address
    this.port = port
    this.guarded = guarded
    this.drives = drives
    this._apps = apps
    this.rows = apps.map((app) => this._rowOf(app))
  }

  /**
   * @param {AppReport | void} report
   * @returns {AppReport}
   */
  _reportOf(report) {
    return report || AppService._EMPTY
  }

  /**
   * @param {AppKey | void} key
   * @returns {AppKey}
   */
  _keyOf(key) {
    return key || AppService._NO_KEY
  }

  /**
   * @param {string} name
   * @returns {AppForm}
   */
  _formOf(name) {
    const app = this._apps.find((known) => known.name === name)
    const addresses = AddressUtils.shownOf(this._allowOf(app)).join('\n')
    return { name: '', drive: this._firstDrive(), addresses, file: SizeUtils.gigabytesOf(app?.file_bytes), space: SizeUtils.gigabytesOf(app?.space_bytes) }
  }

  /**
   * @param {AppView | undefined} app
   * @returns {string[]}
   */
  _allowOf(app) {
    return app?.allow ?? []
  }

  /** @returns {string} */
  _firstDrive() {
    return this.drives[0]?.id ?? ''
  }

  /**
   * @param {AppView} app
   * @returns {AppRow}
   */
  _rowOf(app) {
    return { name: app.name, accessKey: app.access_key, state: this._stateOf(app), limits: this._limitsOf(app), addresses: this._addressesOf(app), refused: this._refusedOf(app) }
  }

  /**
   * @param {AppView} app
   * @returns {string}
   */
  _stateOf(app) {
    const ready = ['view only now', 'ready'][Number(app.writable)]
    const state = ['drive not connected now', ready][Number(app.connected)]
    return `Folder Apps/${app.name} on ${app.drive_name}, ${state}`
  }

  /**
   * @param {AppView} app
   * @returns {string}
   */
  _addressesOf({ allow }) {
    const shown = AddressUtils.shownOf(allow).join(AppService._AND)
    return allow.length === 0 ? 'No address yet, so every request is refused' : `Allows ${shown} to port ${this.port}`
  }

  /**
   * @param {AppView} app
   * @returns {string}
   */
  _refusedOf({ refused }) {
    return refused ? `Refused the address ${refused.address} at ${new Date(refused.at * AppService._SECOND).toLocaleString()}` : ''
  }

  /**
   * @param {AppView} app
   * @returns {string}
   */
  _limitsOf(app) {
    return `Largest file: ${this._limitOf(app.file_bytes)}. Space: ${this._limitOf(app.space_bytes)}.`
  }

  /**
   * @param {number | null | undefined} bytes
   * @returns {string}
   */
  _limitOf(bytes) {
    return bytes ? SizeUtils.of(bytes) : 'no limit'
  }
}
