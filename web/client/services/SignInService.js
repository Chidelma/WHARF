import { PageUtils } from '/shared/utils/PageUtils.js'
import { ReplyUtils } from '/shared/utils/ReplyUtils.js'

@Service
export default class SignInService {
  static _HOME = '/'

  /** @type {SessionClient} */
  @Needs
  sessionClient
  /** @type {DocumentTitle} */
  @Needs
  documentTitle
  canSignIn = false
  signedIn = false
  busy = false
  notice = ''
  /** @type {SignInRequest} */
  form = SignInService._emptyForm()

  @OnStart
  async initialize() {
    this.documentTitle.set("Computer login - Sluice")
    const session = await this.sessionClient.getSession()
    this.canSignIn = this._canSignInOf(session)
    this.signedIn = this._signedInOf(session)
  }

  /**
   * @param {Event} event
   * @param {keyof SignInRequest} field
   */
  typeField(event, field) {
    const input = /** @type {HTMLInputElement} */ (event.target)
    this.form = { ...this.form, [field]: input.value }
  }

  /** @param {Event | null} event */
  async enter(event) {
    this.busy = true
    const reply = await ReplyUtils.of(() => this.sessionClient.signIn(this.form))
    this.notice = reply.message
    this.busy = false
    this.form = { ...this.form, password: '' }
    this._openWhen(reply.ok)
  }

  /** @param {Event | null} event */
  async signOut(event) {
    const reply = await ReplyUtils.of(() => this.sessionClient.signOut())
    this.notice = reply.message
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
  _canSignInOf(session) {
    return session?.can_sign_in === true
  }

  /**
   * @param {SessionView | void} session
   * @returns {boolean}
   */
  _signedInOf(session) {
    return session?.machine === true
  }

  /** @returns {SignInRequest} */
  static _emptyForm() {
    return { name: '', password: '' }
  }
}
