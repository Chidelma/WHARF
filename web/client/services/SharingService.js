import { FocusUtils } from '/shared/utils/FocusUtils.js'
import { ReplyUtils } from '/shared/utils/ReplyUtils.js'
import { ShareUtils } from '/shared/utils/ShareUtils.js'

@Service
export default class SharingService {
  static _EMPTY = /** @type {SharingView} */ ({ everyone: null, people: {}, names: [], mixed: false })
  static _SLASH = '/'
  static _CHOSEN = '.finder-browser [aria-selected="true"]'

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
  mixed = false
  /** @type {SharingRow[]} */
  people = []
  _drive = ''
  /** @type {string[]} */
  _paths = []

  /**
   * @param {Event | null} event
   * @param {string} drive
   * @param {string[]} paths
   * @param {string} name
   */
  async open(event, drive, paths, name) {
    this._drive = drive
    this._paths = paths
    this.name = name
    this._show(SharingService._EMPTY)
    this.showing = true
    FocusUtils.intoDialog(event)
    await this._run(() => this.serverClient.lookSharing(drive, { paths }))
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
    const request = { paths: this._paths, everyone: SharingService._rightOf(this.everyone), people: ShareUtils.peopleOf(this.people) }
    const reply = await this._run(() => this.serverClient.saveSharing(this._drive, request))
    this._finishWhen(reply.ok, event)
  }

  /** @param {Event | null} event */
  close(event) {
    this.showing = false
    FocusUtils.into(event, SharingService._CHOSEN)
  }

  /**
   * @param {boolean} saved
   * @param {Event | null} event
   */
  _finishWhen(saved, event) {
    if (saved) this._finish(event)
  }

  /** @param {Event | null} event */
  _finish(event) {
    this.showing = false
    FocusUtils.into(event, SharingService._CHOSEN)
    /** @type {FolderChange} */
    const change = { path: this._paths[0].split(SharingService._SLASH).slice(0, -1).join(SharingService._SLASH) }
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
    this.mixed = view.mixed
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
