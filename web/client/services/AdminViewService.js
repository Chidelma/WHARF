import { PageUtils } from '/shared/utils/PageUtils.js'
import { ReplyUtils } from '/shared/utils/ReplyUtils.js'

@Service
export default class AdminViewService {
  static _HOME = '/'

  /** @type {SessionClient} */
  @Needs
  sessionClient
  canOpen = false
  canLeave = false
  notice = ''

  @OnStart
  async initialize() {
    const session = await this.sessionClient.getSession()
    this.canOpen = this._canOpenOf(session)
    this.canLeave = this._canLeaveOf(session)
  }

  /** @param {Event | null} event */
  async leave(event) {
    const reply = await ReplyUtils.of(() => this.sessionClient.signOut())
    this.notice = reply.message
    this._openWhen(reply.ok)
  }

  /** @param {boolean} ok */
  _openWhen(ok) {
    if (ok) PageUtils.open(AdminViewService._HOME)
  }

  /**
   * @param {SessionView | void} session
   * @returns {boolean}
   */
  _canOpenOf(session) {
    return session?.can_sign_in === true && session.admin === false
  }

  /**
   * @param {SessionView | void} session
   * @returns {boolean}
   */
  _canLeaveOf(session) {
    return session?.machine === true && session.name !== ''
  }
}
