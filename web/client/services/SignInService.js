import { PageUtils } from '/shared/utils/PageUtils.js'
import { ReplyUtils } from '/shared/utils/ReplyUtils.js'

@Service
export default class SignInService {
  static _HOME = '/'
  static _CLOSED = 'New accounts cannot be made yet. Ask the person who runs this server'
  static _DIFFERENT = 'The two passwords are not the same.'

  /** @type {SessionClient} */
  @Needs
  sessionClient
  /** @type {DocumentTitle} */
  @Needs
  documentTitle
  joining = false
  vaultsReady = false
  admin = false
  closed = ''
  busy = false
  notice = ''
  /** @type {SignInForm} */
  form = SignInService._emptyForm()

  @OnStart
  async initialize() {
    this.documentTitle.set("Sign in - Sluice")
    const session = await this.sessionClient.getSession()
    this.vaultsReady = this._readyOf(session)
    this.closed = this._problemOf(session)
    this.admin = this._adminOf(session)
  }

  /**
   * @param {Event} event
   * @param {keyof SignInForm} field
   */
  typeField(event, field) {
    const input = /** @type {HTMLInputElement} */ (event.target)
    this.form = { ...this.form, [field]: input.value }
  }

  /**
   * @param {Event | null} event
   * @param {boolean} joining
   */
  choose(event, joining) {
    this.joining = joining
    this.notice = ''
    this.form = { ...SignInService._emptyForm(), name: this.form.name }
  }

  /** @param {Event | null} event */
  async enter(event) {
    await this._send((body) => this.sessionClient.signIn(body))
  }

  /** @param {Event | null} event */
  async join(event) {
    this.notice = this._mistake()
    await this._joinWhenRight()
  }

  async _joinWhenRight() {
    if (this.notice === '') await this._send((body) => this.sessionClient.join(body))
  }

  /** @returns {string} */
  _mistake() {
    return this.form.password === this.form.again ? '' : SignInService._DIFFERENT
  }

  /** @param {(body: SignInRequest) => Promise<void>} work */
  async _send(work) {
    this.busy = true
    const reply = await ReplyUtils.of(() => work({ name: this.form.name, password: this.form.password }))
    this.notice = reply.message
    this.busy = false
    this._openWhen(reply.ok)
  }

  /** @param {boolean} ok */
  _openWhen(ok) {
    if (ok) PageUtils.open(SignInService._HOME)
  }

  /**
   * @param {SessionView | void} session
   * @returns {boolean}
   */
  _readyOf(session) {
    return session?.vaults_ready === true
  }

  /**
   * @param {SessionView | void} session
   * @returns {boolean}
   */
  _adminOf(session) {
    return session?.admin === true
  }

  /**
   * @param {SessionView | void} session
   * @returns {string}
   */
  _problemOf(session) {
    return ReplyUtils.sentence(session?.problem || SignInService._CLOSED)
  }

  /** @returns {SignInForm} */
  static _emptyForm() {
    return { name: '', password: '', again: '' }
  }
}
