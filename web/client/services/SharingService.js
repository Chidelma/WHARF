import { ReplyUtils } from '/shared/utils/ReplyUtils.js'
import { ShareUtils } from '/shared/utils/ShareUtils.js'

@Service
export default class SharingService {
  static _EMPTY = /** @type {SharingView} */ ({ everyone: null, people: {}, names: [] })
  static _SLASH = '/'

  /** @type {ServerClient} */
  @Needs
  serverClient
  /** @type {ApplicationEventPublisher} */
  @Needs
  applicationEventPublisher
  showing = false
  busy = false
  name = ''
  notice = ''
  everyone = ''
  /** @type {SharingRow[]} */
  people = []
  _drive = ''
  _path = ''

  /**
   * @param {Event | null} event
   * @param {string} drive
   * @param {ItemRow} item
   */
  async open(event, drive, item) {
    this._drive = drive
    this._path = item.path
    this.name = item.name
    this._show(SharingService._EMPTY)
    this.showing = true
    await this._run(() => this.serverClient.getSharing(drive, item.path))
  }

  /** @param {Event} event */
  chooseEveryone(event) {
    this.everyone = SharingService._valueOf(event)
  }

  /**
   * @param {Event} event
   * @param {string} name
   */
  choosePerson(event, name) {
    const level = SharingService._valueOf(event)
    this.people = this.people.map((row) => [row, { name, level }][Number(row.name === name)])
  }

  /** @param {Event | null} event */
  async save(event) {
    const request = { path: this._path, everyone: SharingService._rightOf(this.everyone), people: ShareUtils.peopleOf(this.people) }
    const reply = await this._run(() => this.serverClient.saveSharing(this._drive, request))
    this._finishWhen(reply.ok)
  }

  /** @param {Event | null} event */
  close(event) {
    this.showing = false
  }

  /** @param {boolean} saved */
  _finishWhen(saved) {
    if (saved) this._finish()
  }

  _finish() {
    this.showing = false
    /** @type {FolderChange} */
    const change = { path: this._path.split(SharingService._SLASH).slice(0, -1).join(SharingService._SLASH) }
    this.applicationEventPublisher.publishEvent(change, false)
  }

  /**
   * @param {() => Promise<SharingView | void>} work
   * @returns {Promise<ServerReply>}
   */
  async _run(work) {
    this.busy = true
    const reply = await ReplyUtils.of(async () => this._show(SharingService._viewOf(await work())))
    this.notice = reply.message
    this.busy = false
    return reply
  }

  /** @param {SharingView} view */
  _show(view) {
    this.everyone = SharingService._levelOf(view)
    this.people = ShareUtils.rowsOf(view)
  }

  /**
   * @param {SharingView | void} view
   * @returns {SharingView}
   */
  static _viewOf(view) {
    return view || SharingService._EMPTY
  }

  /**
   * @param {SharingView} view
   * @returns {string}
   */
  static _levelOf(view) {
    return view.everyone ?? ''
  }

  /**
   * @param {string} level
   * @returns {string | null}
   */
  static _rightOf(level) {
    return level || null
  }

  /**
   * @param {Event} event
   * @returns {string}
   */
  static _valueOf(event) {
    return /** @type {HTMLSelectElement} */ (event.target).value
  }
}
