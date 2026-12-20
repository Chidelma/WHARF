import { ReplyUtils } from '/shared/utils/ReplyUtils.js'
import { RuleUtils } from '/shared/utils/RuleUtils.js'
import { SizeUtils } from '/shared/utils/SizeUtils.js'

@Service
export default class AppService {
  static _SECOND = 1000
  static _AND = ', '
  static _NO_KEY = /** @type {AppKey} */ ({ name: '', access_key: '', secret_key: '' })
  static _NO_FORM = /** @type {AppForm} */ ({ name: '', drive: '', file: '', space: '', groups: [] })
  static _NO_GROUP = /** @type {GroupForm} */ ({ name: '', addresses: '' })
  static _EMPTY = /** @type {AppReport} */ ({ address: '', port: 0, guarded: true, drives: [], groups: [], apps: [] })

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
  /** @type {GroupView[]} */
  _groups = []
  /** @type {GroupRow[]} */
  groupRows = []
  /** @type {GroupChoice[]} */
  choices = []
  /** @type {AppForm} */
  form = AppService._NO_FORM
  /** @type {GroupForm} */
  group = AppService._NO_GROUP
  /** @type {AppKey} */
  key = AppService._NO_KEY
  /** @type {'' | 'add' | 'limits' | 'key' | 'groups' | 'remove' | 'saveGroup' | 'removeGroup'} */
  question = ''
  asked = ''
  askedGroup = ''
  notice = ''
  saved = ''
  groupSaved = ''

  @OnStart
  async initialize() {
    this._show(await this.appClient.getReport())
    this.ready = true
  }

  /**
   * @param {Event | null} event
   * @param {'add' | 'limits' | 'key' | 'groups' | 'remove'} question
   * @param {string} name
   */
  ask(event, question, name) {
    this._start()
    this.question = question
    this.asked = name
    this.form = this._formOf(name)
    this._offerGroups()
  }

  /**
   * @param {Event | null} event
   * @param {'saveGroup' | 'removeGroup'} question
   * @param {string} name
   */
  askGroup(event, question, name) {
    this._start()
    this.question = question
    this.askedGroup = name
    this.group = { name, addresses: RuleUtils.addressesOf(this._rulesOf(name)).join('\n') }
  }

  /**
   * @param {Event | null} event
   * @param {string} name
   */
  pick(event, name) {
    const others = this.form.groups.filter((group) => group !== name)
    const groups = [[...others, name], others][Number(this.form.groups.includes(name))]
    this.form = { ...this.form, groups }
    this._offerGroups()
  }

  /**
   * @param {Event} event
   * @param {keyof GroupForm} field
   */
  typeGroup(event, field) {
    const input = /** @type {HTMLInputElement} */ (event.target)
    this.group = { ...this.group, [field]: input.value }
  }

  /** @param {Event | null} event */
  async saveGroup(event) {
    const name = this.group.name.trim()
    const rules = RuleUtils.rulesOf(this.group.addresses)
    await this._changeGroup(() => this.appClient.saveGroup(name, { rules }), `The security group ${name} is saved.`)
  }

  /** @param {Event | null} event */
  async removeGroup(event) {
    const name = this.askedGroup
    await this._changeGroup(() => this.appClient.removeGroup(name), `The security group ${name} is removed.`)
  }

  /** @param {Event | null} event */
  async saveGroups(event) {
    const { groups } = this.form
    await this._change(() => this.appClient.setGroups(this.asked, { groups }), `The security groups of ${this.asked} are saved.`)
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
    const { name, drive, groups } = this.form
    await this._takeKey(() => this.appClient.add({ name: name.trim(), drive, groups }))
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
   * @param {() => Promise<AppReport | void>} work
   * @param {string} done
   */
  async _changeGroup(work, done) {
    await this._change(work, done)
    this.groupSaved = this.saved
    this.saved = ''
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
    this.groupSaved = ''
    this.key = AppService._NO_KEY
  }

  _close() {
    this.question = ''
    this.asked = ''
    this.askedGroup = ''
    this.notice = ''
    this.form = AppService._NO_FORM
    this.group = AppService._NO_GROUP
  }

  _offerGroups() {
    this.choices = this._groups.map(({ name }) => ({ name, picked: this.form.groups.includes(name) }))
  }

  /** @param {AppReport | void} report */
  _show(report) {
    const { address, port, guarded, drives, groups, apps } = this._reportOf(report)
    this.address = address
    this.port = port
    this._groups = groups
    this.groupRows = groups.map((group) => this._groupRowOf(group))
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
    return { name: '', drive: this._firstDrive(), groups: this._groupNamesOf(app), file: SizeUtils.gigabytesOf(app?.file_bytes), space: SizeUtils.gigabytesOf(app?.space_bytes) }
  }

  /**
   * @param {string} name
   * @returns {GroupRule[]}
   */
  _rulesOf(name) {
    return this._groups.find((group) => group.name === name)?.rules ?? []
  }

  /**
   * @param {GroupView} group
   * @returns {GroupRow}
   */
  _groupRowOf({ name, rules, apps }) {
    return { name, addresses: this._listOf(RuleUtils.addressesOf(rules), 'no address'), apps: this._listOf(apps, 'no app') }
  }

  /**
   * @param {string[]} names
   * @param {string} nothing
   * @returns {string}
   */
  _listOf(names, nothing) {
    return names.join(AppService._AND) || nothing
  }

  /**
   * @param {AppView | undefined} app
   * @returns {string[]}
   */
  _groupNamesOf(app) {
    return app?.groups ?? []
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
    return { name: app.name, accessKey: app.access_key, state: this._stateOf(app), limits: this._limitsOf(app), groups: this._groupsOf(app), refused: this._refusedOf(app) }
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
  _groupsOf({ groups }) {
    return groups.length === 0 ? 'No security group, so every request is refused' : `Security groups: ${groups.join(AppService._AND)}`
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
