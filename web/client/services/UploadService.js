import { ReplyUtils } from '/shared/utils/ReplyUtils.js'
import { UploadUtils } from '/shared/utils/UploadUtils.js'

@Service
export default class UploadService {
  static _ANY_FILE = ''
  static _METHOD = 'PUT'
  static _HEADERS = 'content-type: application/octet-stream'
  static _MOST_TRIES = 3

  /** @type {TacFiles} */
  @Needs
  files
  /** @type {ServerClient} */
  @Needs
  serverClient
  /** @type {ApplicationEventPublisher} */
  @Needs
  applicationEventPublisher
  asking = false
  clashName = ''
  applyToAll = false
  waitingText = ''
  notice = ''
  /** @type {UploadTask[]} */
  _waiting = []
  /** @type {UploadTask | null} */
  _current = null
  /** @type {FolderWatch | null} */
  _place = null
  _version = ''
  _remembered = ''
  _rule = ''
  _refusal = ''
  _tries = 0
  _finished = 0

  /** @param {Event | null} event */
  choose(event) {
    this._version = ''
    this.files.pick(UploadService._ANY_FILE, true)
  }

  /**
   * @param {Event | null} event
   * @param {string} name
   */
  chooseVersion(event, name) {
    this._version = name
    this.files.pick(UploadService._ANY_FILE, false)
  }

  /** @param {FolderWatch} watch */
  @OnEvent
  folderWatched(watch) {
    this._place = watch
  }

  /** @param {FileDropped} dropped */
  @OnEvent
  async dropped(dropped) {
    this._queue(UploadUtils.taskOf(dropped, UploadUtils.targetOf(dropped.zone)))
    await this._startWhenIdle()
  }

  /** @param {FilePicked} picked */
  @OnEvent
  async picked(picked) {
    this._queue(UploadUtils.named(UploadUtils.taskOf(picked, UploadUtils.placeTarget(this._place)), this._version))
    await this._startWhenIdle()
  }

  /** @param {BrowserCallFailed} failure */
  @OnEvent
  callFailed(failure) {
    this.notice = UploadUtils.failureNotice(failure, this.notice)
  }

  /** @param {UploadFinished} finished */
  @OnEvent
  async uploadFinished(finished) {
    const outcome = UploadUtils.outcomeOf(finished, this._tries, UploadService._MOST_TRIES)
    await this._outcomes()[outcome](finished)
  }

  /**
   * @param {Event | null} event
   * @param {'replace' | 'keep_both' | 'skip'} rule
   */
  chooseClash(event, rule) {
    this._remembered = UploadUtils.remembered(rule, this.applyToAll)
    this.asking = false
    this._send(rule)
  }

  /** @param {Event | null} event */
  async stopAll(event) {
    this._releaseWaiting()
    this._waiting = []
    this.asking = false
    await this._finishCurrent()
  }

  /** @param {Event | null} event */
  toggleApplyToAll(event) {
    this.applyToAll = !this.applyToAll
  }

  /** @param {Event | null} event */
  dismissNotice(event) {
    this.notice = ''
  }

  _releaseWaiting() {
    this._waiting.forEach((task) => this.files.release(task.id))
  }

  /** @param {UploadTask} task */
  _queue(task) {
    this._waiting = [...this._waiting, task]
    this._showWaiting()
  }

  _showWaiting() {
    this.waitingText = UploadUtils.waitingText(this._waiting.length)
  }

  async _startWhenIdle() {
    if (this._current === null) {
      await this._next()
    }
  }

  async _next() {
    this._current = UploadUtils.firstOf(this._waiting)
    this._waiting = this._waiting.slice(1)
    this._showWaiting()
    await [() => this._check(), async () => this._rest()][Number(this._current === null)]()
  }

  _rest() {
    this._remembered = ''
    this.applyToAll = false
    /** @type {JobsSettled} */
    const settled = { finished: this._finished }
    this._finished = 0
    this.applicationEventPublisher.publishEvent(settled, false)
  }

  async _check() {
    const task = /** @type {UploadTask} */ (this._current)
    /** @type {UploadState | void} */
    let state
    const reply = await ReplyUtils.of(async () => {
      state = await this.serverClient.checkUpload(task.drive, UploadUtils.startOf(task))
    })
    const step = UploadUtils.stepOf(state, this._remembered)
    this._refusal = reply.message
    this._tries = 0
    await this._steps()[step.action](step.rule)
  }

  /** @returns {Record<UploadStep['action'], (rule: string) => Promise<void> | void>} */
  _steps() {
    return {
      fail: () => this._fail(UploadUtils.uncheckedText(this._task().name, this._refusal)),
      ask: () => this._ask(),
      send: (rule) => this._send(rule),
    }
  }

  /** @returns {Record<'done' | 'retry' | 'failed', (finished: UploadFinished) => Promise<void> | void>} */
  _outcomes() {
    return {
      done: () => this._finishCurrent(),
      retry: () => this._send(this._rule),
      failed: (finished) => this._fail(UploadUtils.problemOf(this._task().name, finished)),
    }
  }

  _ask() {
    this.clashName = this._task().name
    this.asking = true
  }

  /** @param {string} rule */
  _send(rule) {
    const task = this._task()
    this._rule = rule
    this._tries += 1
    this.files.upload(task.id, UploadService._METHOD, UploadUtils.addressOf(task, rule), UploadService._HEADERS)
  }

  /** @param {string} text */
  async _fail(text) {
    this.notice = text
    await this._finishCurrent()
  }

  async _finishCurrent() {
    this.files.release(this._task().id)
    this._current = null
    this._finished += 1
    await this._next()
  }

  /** @returns {UploadTask} */
  _task() {
    return /** @type {UploadTask} */ (this._current)
  }
}
