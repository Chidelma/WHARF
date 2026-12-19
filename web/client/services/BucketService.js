import { FocusUtils } from '/shared/utils/FocusUtils.js'
import { PlaceUtils } from '/shared/utils/PlaceUtils.js'
import { ReplyUtils } from '/shared/utils/ReplyUtils.js'

@Service
export default class BucketService {
  static _CHECKING = 'Checking the bucket. This can take a few seconds.'
  static _ADD_BUTTON = '.finder-add[aria-label="Connect a bucket"]'
  static _DEFAULT_PROFILE = 'default'
  static _NO_MIRROR = /** @type {MirrorRow} */ ({ id: '', title: '', driveId: '', driveName: '', bucketId: '', bucketName: '', stateText: '', detailText: '', tone: '', paused: false, canApprove: false, canConfirm: false, canRestore: false })

  /** @type {ServerClient} */
  @Needs
  serverClient
  /** @type {BucketRow[]} */
  rows = []
  /** @type {BucketView[]} */
  _buckets = []
  /** @type {MirrorRow[]} */
  _mirrors = []
  local = false
  /** @type {string[]} */
  profiles = []
  credentialsFile = ''
  /** @type {ProfileProblem[]} */
  problems = []
  checking = false
  adding = false
  busy = false
  notice = ''
  /** @type {BucketForm} */
  form = BucketService._emptyForm()
  removingId = ''
  removingName = ''

  /** @param {AdminVisit} visit */
  @OnEvent
  async adminVisit(visit) {
    await this.load()
  }

  async load() {
    const [buckets, settings] = await Promise.all([this.serverClient.getBuckets(), this.serverClient.getBucketSettings()])
    this._buckets = this._listOf(buckets)
    this.rows = this._rowsOf(this._buckets)
    this.local = this._localOf(settings)
    this.profiles = BucketService._ordered(this._profilesOf(settings))
    this.credentialsFile = this._fileOf(settings)
    this.problems = this._problemsOf(settings)
  }

  /** @param {MirrorMarks} marks */
  @OnEvent
  mirrorMarks(marks) {
    this._mirrors = marks.rows
    this.rows = this._rowsOf(this._buckets)
  }

  /** @param {Event | null} event */
  async refresh(event) {
    this.checking = true
    await ReplyUtils.of(() => this.serverClient.refreshBuckets())
    await this.load()
    this.checking = false
  }

  /** @param {Event | null} event */
  async checkAgain(event) {
    await this.refresh(event)
    this._resetForm()
  }

  /** @param {Event | null} event */
  startAdd(event) {
    this._resetForm()
    this.adding = true
    FocusUtils.intoDialog(event)
  }

  /** @param {Event | null} event */
  closeAdd(event) {
    this._resetForm()
    this.adding = false
    FocusUtils.into(event, BucketService._ADD_BUTTON)
  }

  /**
   * @param {Event} event
   * @param {keyof BucketForm} field
   */
  typeField(event, field) {
    const input = /** @type {HTMLInputElement} */ (event.target)
    this.form = { ...this.form, [field]: input.value }
  }

  /** @param {Event | null} event */
  async add(event) {
    this.busy = true
    this.notice = BucketService._CHECKING
    const reply = await ReplyUtils.of(() => this.serverClient.addBucket(this.form))
    this.busy = false
    await this._afterAdd(reply, event)
  }

  /**
   * @param {Event | null} event
   * @param {string} id
   * @param {string} name
   */
  askRemove(event, id, name) {
    this.removingId = id
    this.removingName = name
    FocusUtils.intoDialog(event)
  }

  /** @param {Event | null} event */
  cancelRemove(event) {
    this.removingId = ''
    this.removingName = ''
    FocusUtils.into(event, BucketService._ADD_BUTTON)
  }

  /** @param {Event | null} event */
  async remove(event) {
    const id = this.removingId
    this.cancelRemove(event)
    await ReplyUtils.of(() => this.serverClient.removeBucket(id))
    await this.load()
  }

  /**
   * @param {ServerReply} reply
   * @param {Event | null} event
   */
  async _afterAdd(reply, event) {
    if (!reply.ok) {
      this.notice = reply.message
      return
    }
    this.closeAdd(event)
    await this.load()
  }

  _resetForm() {
    this.form = { ...BucketService._emptyForm(), profile: this.profiles[0] ?? '' }
    this.notice = ''
  }

  /** @returns {BucketForm} */
  static _emptyForm() {
    return { name: '', endpoint: '', region: '', bucket: '', profile: '' }
  }

  /**
   * @param {BucketView[] | void} buckets
   * @returns {BucketView[]}
   */
  _listOf(buckets) {
    return buckets || []
  }

  /**
   * @param {BucketView[]} buckets
   * @returns {BucketRow[]}
   */
  _rowsOf(buckets) {
    return buckets.map((bucket) => this._rowOf(bucket))
  }

  /**
   * @param {string} bucketId
   * @returns {MirrorRow}
   */
  _mirrorOf(bucketId) {
    return this._mirrors.find((mirror) => mirror.bucketId === bucketId) ?? BucketService._NO_MIRROR
  }

  /**
   * @param {string} name
   * @param {MirrorRow} mirror
   * @returns {string}
   */
  _labelOf(name, mirror) {
    return mirror.id === '' ? name : `${name} (Mirror of ${mirror.driveName})`
  }

  /**
   * @param {BucketView} bucket
   * @returns {BucketRow}
   */
  _rowOf(bucket) {
    const mirror = this._mirrorOf(bucket.id)
    return {
      id: bucket.id,
      name: bucket.name,
      label: this._labelOf(bucket.name, mirror),
      detailText: this._detailOf(bucket),
      removable: !bucket.automatic,
      mirrored: mirror.id !== '',
      mirror,
    }
  }

  /**
   * @param {BucketView} bucket
   * @returns {string}
   */
  _detailOf(bucket) {
    const host = PlaceUtils.hostOf(bucket.endpoint)
    return bucket.automatic ? `AWS profile ${bucket.profile} · ${host}` : `${bucket.bucket} · ${host}`
  }

  /**
   * @param {BucketSettings | void} settings
   * @returns {boolean}
   */
  _localOf(settings) {
    return settings?.local === true
  }

  /**
   * @param {BucketSettings | void} settings
   * @returns {string[]}
   */
  _profilesOf(settings) {
    return settings?.profiles ?? []
  }

  /**
   * @param {BucketSettings | void} settings
   * @returns {ProfileProblem[]}
   */
  _problemsOf(settings) {
    return settings?.problems ?? []
  }

  /**
   * @param {BucketSettings | void} settings
   * @returns {string}
   */
  _fileOf(settings) {
    return settings?.credentials_file ?? ''
  }

  /**
   * @param {string[]} profiles
   * @returns {string[]}
   */
  static _ordered(profiles) {
    return [...profiles].sort((first, second) => BucketService._rank(second) - BucketService._rank(first))
  }

  /**
   * @param {string} profile
   * @returns {number}
   */
  static _rank(profile) {
    return Number(profile === BucketService._DEFAULT_PROFILE)
  }
}
