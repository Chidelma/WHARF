import { ReplyUtils } from '/shared/utils/ReplyUtils.js'

@Service
export default class KeyService {
  static _SECOND = 1000
  static _FOR_APPS = 'apps'
  static _REACH = new Map([[KeyService._FOR_APPS, 'Apps and security groups only'], ['everything', 'Everything in Settings']])
  static _NO_FORM = /** @type {KeyRequest} */ ({ name: '', scope: KeyService._FOR_APPS })
  static _NO_KEY = /** @type {NewKey} */ ({ name: '', key: '' })

  /** @type {KeyClient} */
  @Needs
  keyClient
  ready = false
  busy = false
  adding = false
  asked = ''
  notice = ''
  saved = ''
  /** @type {KeyRow[]} */
  rows = []
  form = KeyService._NO_FORM
  fresh = KeyService._NO_KEY

  @OnStart
  async initialize() {
    await this._answer(async () => this._show(await this.keyClient.list()))
    this.ready = true
  }

  /** @param {Event | null} event */
  askNew(event) {
    this._start()
    this.adding = true
  }

  /**
   * @param {Event | null} event
   * @param {string} name
   */
  askRemove(event, name) {
    this._start()
    this.asked = name
  }

  /** @param {Event | null} event */
  cancel(event) {
    this._close()
  }

  /**
   * @param {Event} event
   * @param {keyof KeyRequest} field
   */
  type(event, field) {
    const input = /** @type {HTMLInputElement} */ (event.target)
    this.form = { ...this.form, [field]: input.value }
  }

  /** @param {Event | null} event */
  async add(event) {
    const request = { ...this.form, name: this.form.name.trim() }
    await this._answer(async () => {
      const fresh = await this.keyClient.add(request)
      this._show(await this.keyClient.list())
      this._close()
      this.fresh = this._keyOf(fresh)
    })
  }

  /** @param {Event | null} event */
  async remove(event) {
    const name = this.asked
    await this._answer(async () => {
      this._show(await this.keyClient.remove(name))
      this._close()
      this.saved = `The key ${name} is removed and does not work any more.`
    })
  }

  _start() {
    this._close()
    this.saved = ''
    this.fresh = KeyService._NO_KEY
  }

  _close() {
    this.adding = false
    this.asked = ''
    this.notice = ''
    this.form = KeyService._NO_FORM
  }

  /** @param {() => Promise<void>} work */
  async _answer(work) {
    this.busy = true
    const reply = await ReplyUtils.of(work)
    this.busy = false
    this.notice = reply.message
  }

  /** @param {KeyView[] | void} keys */
  _show(keys) {
    this.rows = (keys ?? []).map((key) => this._rowOf(key))
  }

  /**
   * @param {KeyView} key
   * @returns {KeyRow}
   */
  _rowOf({ name, scope, made_at }) {
    const day = new Date(made_at * KeyService._SECOND).toLocaleDateString()
    return { name, about: `${KeyService._REACH.get(scope)}, made on ${day}` }
  }

  /**
   * @param {NewKey | void} key
   * @returns {NewKey}
   */
  _keyOf(key) {
    return key ?? KeyService._NO_KEY
  }
}
