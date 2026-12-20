import { PageUtils } from '/shared/utils/PageUtils.js'
import { ReplyUtils } from '/shared/utils/ReplyUtils.js'

@Service
export default class AccountService {
  static _SIGN_IN = '/signin'
  static _DIFFERENT = 'The two new passwords are not the same.'
  static _SAVED = 'Your password is changed. Other devices must sign in again.'

  /** @type {SessionClient} */
  @Needs
  sessionClient
  /** @type {DocumentTitle} */
  @Needs
  documentTitle
  name = ''
  network = false
  busy = false
  notice = ''
  saved = ''
  /** @type {PasswordForm} */
  form = AccountService._emptyForm()

  @OnStart
  async initialize() {
    this.documentTitle.set("Your account - Sluice")
    const session = await this.sessionClient.getSession()
    this.network = this._networkOf(session)
    this.name = this._nameOf(session)
  }

  /**
   * @param {Event} event
   * @param {keyof PasswordForm} field
   */
  typeField(event, field) {
    const input = /** @type {HTMLInputElement} */ (event.target)
    this.form = { ...this.form, [field]: input.value }
  }

  /** @param {Event | null} event */
  async changePassword(event) {
    this.saved = ''
    this.notice = this._mistake()
    await this._changeWhenRight()
  }

  /** @param {Event | null} event */
  async signOut(event) {
    const reply = await ReplyUtils.of(() => this.sessionClient.signOut())
    this.notice = reply.message
    this._leaveWhen(reply.ok)
  }

  async _changeWhenRight() {
    if (this.notice === '') await this._change()
  }

  async _change() {
    this.busy = true
    const reply = await ReplyUtils.of(() => this.sessionClient.changePassword({ old_password: this.form.old, new_password: this.form.fresh }))
    this.notice = reply.message
    this.busy = false
    this._showSaved(reply.ok)
  }

  /** @param {boolean} ok */
  _showSaved(ok) {
    if (ok) this._clearForm()
  }

  _clearForm() {
    this.saved = AccountService._SAVED
    this.form = AccountService._emptyForm()
  }

  /** @param {boolean} ok */
  _leaveWhen(ok) {
    if (ok) PageUtils.open(AccountService._SIGN_IN)
  }

  /** @returns {string} */
  _mistake() {
    return this.form.fresh === this.form.again ? '' : AccountService._DIFFERENT
  }

  /**
   * @param {SessionView | void} session
   * @returns {string}
   */
  _nameOf(session) {
    return session?.name ?? ''
  }

  /**
   * @param {SessionView | void} session
   * @returns {boolean}
   */
  _networkOf(session) {
    return session?.network === true
  }

  /** @returns {PasswordForm} */
  static _emptyForm() {
    return { old: '', fresh: '', again: '' }
  }
}
