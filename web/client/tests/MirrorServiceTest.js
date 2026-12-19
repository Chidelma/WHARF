@Test(MirrorTestSetup, {"partition":"tests"})
export default class MirrorServiceTest {
  /** @type {ServerClient} */
  @Fake
  serverClient
  /** @type {MirrorClient} */
  @Fake
  mirrorClient
  /** @type {ApplicationEventPublisher} */
  @Fake
  applicationEventPublisher
  /** @type {string[]} */
  calls = []
  /** @type {MirrorMarks[]} */
  marks = []

  static VIEW = {
    id: 'pair-1', drive_id: 'd1', drive_path: '/Volumes/ANVIL', drive_name: 'ANVIL', bucket_id: 'bucket-a1', bucket_name: 'Backup',
    bucket_text: 'files at https://s3.example.com', state: 'idle', detail: '', done: 0, total: 0, paused: false,
    last_synced_seconds: 100, uploaded: 2, deleted: 0, matched: 0, failed: 0, problems: [], clashes: [],
  }
  static DRIVES = [
    { id: 'd1', name: 'ANVIL', shared: true, writable: true },
    { id: 'd2', name: 'HANGAR', shared: true, writable: false },
    { id: 'd3', name: 'Other', shared: false, writable: false },
  ]
  static BUCKETS = [{ id: 'bucket-a1', name: 'Backup' }, { id: 'bucket-b2', name: 'Cloud' }]
  static REFUSED = { status: 400, body: { message: 'the bucket files already holds files; choose an empty bucket' } }

  /**
   * @param {object} change
   * @returns {object}
   */
  view(change) {
    return { ...MirrorServiceTest.VIEW, ...change }
  }

  /**
   * @param {object[]} views
   * @param {boolean} local
   */
  async loaded(views, local) {
    this.calls = []
    this.marks = []
    this.applicationEventPublisher = { publishEvent: (type, marks) => this.marks.push(marks) }
    this.mirrorClient = {}
    const list = { mirrors: views }
    this.serverClient = {
      getMirrors: async () => list,
      getBucketSettings: async () => ({ local }),
      getDrives: async () => MirrorServiceTest.DRIVES,
      getBuckets: async () => MirrorServiceTest.BUCKETS,
      addMirror: async (form) => { this.calls.push(`add ${form.drive} ${form.bucket}`) },
      removeMirror: async (id) => { this.calls.push(`remove ${id}`) },
      syncMirror: async (id) => { this.calls.push(`sync ${id}`) },
      pauseMirror: async (id, body) => { this.calls.push(`pause ${id} ${body.paused}`) },
      allowMirrorDeletes: async (id) => { this.calls.push(`allow ${id}`) },
      useMirrorDrive: async (id) => { this.calls.push(`use ${id}`) },
      restoreMirror: async (id, body) => { this.calls.push(`restore ${id} ${body.drive}`) },
    }
    const mirrors = this.construct(MirrorService)
    await mirrors.adminVisit({ admin: true })
    return mirrors
  }

  async refusing() {
    const mirrors = await this.loaded([], true)
    this.serverClient.addMirror = async () => { throw MirrorServiceTest.REFUSED }
    this.serverClient.restoreMirror = async () => { throw MirrorServiceTest.REFUSED }
    return mirrors
  }

  async testTitleNamesTheDriveAndBucket() {
    Assert.equals('ANVIL → Backup', (await this.loaded([MirrorServiceTest.VIEW], true)).rows[0].title)
  }

  async testIdleReadsUpToDate() {
    Assert.equals('Up to date', (await this.loaded([MirrorServiceTest.VIEW], true)).rows[0].stateText)
  }

  async testIdleIsGood() {
    Assert.equals('good', (await this.loaded([MirrorServiceTest.VIEW], true)).rows[0].tone)
  }

  async testRestoringCountsFiles() {
    const mirrors = await this.loaded([this.view({ state: 'restoring', done: 3, total: 10 })], true)
    Assert.equals('Restoring 3 of 10', mirrors.rows[0].stateText)
  }

  async testFailedShowsTheReason() {
    const mirrors = await this.loaded([this.view({ state: 'failed', detail: 'the bucket did not answer' })], true)
    Assert.equals('the bucket did not answer', mirrors.rows[0].detailText)
  }

  async testProblemsJoinTheDetail() {
    const mirrors = await this.loaded([this.view({ problems: ['one file failed'] })], true)
    Assert.equals('one file failed', mirrors.rows[0].detailText)
  }

  async testNeedsApprovalOffersTheOk() {
    Assert.equals(true, (await this.loaded([this.view({ state: 'needs_approval' })], true)).rows[0].canApprove)
  }

  async testUnconfirmedDriveOffersUseThisDrive() {
    Assert.equals(true, (await this.loaded([this.view({ state: 'drive_unconfirmed' })], true)).rows[0].canConfirm)
  }

  async testMissingDriveOffersRestore() {
    Assert.equals(true, (await this.loaded([this.view({ state: 'drive_missing' })], true)).rows[0].canRestore)
  }

  async testIdleOffersNoRestore() {
    Assert.equals(false, (await this.loaded([MirrorServiceTest.VIEW], true)).rows[0].canRestore)
  }

  async testKnowsWhenTheBrowserIsOnTheServer() {
    Assert.equals(true, (await this.loaded([], true)).local)
  }

  async testKnowsWhenTheBrowserIsElsewhere() {
    Assert.equals(false, (await this.loaded([], false)).local)
  }

  async testNoAnswerMeansNoMirrors() {
    this.mirrorClient = {}
    this.applicationEventPublisher = { publishEvent: () => {} }
    this.serverClient = { getMirrors: async () => undefined, getBucketSettings: async () => undefined }
    const mirrors = this.construct(MirrorService)
    await mirrors.load()
    Assert.equals(0, mirrors.rows.length)
  }

  async testStreamUpdatesTheRows() {
    const mirrors = await this.loaded([], true)
    mirrors.changed({ mirrors: [this.view({ state: 'syncing' })] })
    Assert.equals('Copying changes', mirrors.rows[0].stateText)
  }

  async testStartOffersSharedDrivesWithoutAMirror() {
    const mirrors = await this.loaded([MirrorServiceTest.VIEW], true)
    await mirrors.startMirror(null)
    Assert.equals('HANGAR', mirrors.driveChoices.map((choice) => choice.name).join(','))
  }

  async testStartOffersBucketsWithoutAMirror() {
    const mirrors = await this.loaded([MirrorServiceTest.VIEW], true)
    await mirrors.startMirror(null)
    Assert.equals('Cloud', mirrors.bucketChoices.map((choice) => choice.name).join(','))
  }

  async testStartPicksTheFirstChoices() {
    const mirrors = await this.loaded([], true)
    await mirrors.startMirror(null)
    Assert.equals('d1 bucket-a1', `${mirrors.form.drive} ${mirrors.form.bucket}`)
  }

  async testStartWithNoBucketsLeavesTheBucketEmpty() {
    const mirrors = await this.loaded([], true)
    this.serverClient.getBuckets = async () => undefined
    await mirrors.startMirror(null)
    Assert.equals('', mirrors.form.bucket)
  }

  async testChoosingChangesTheForm() {
    const mirrors = await this.loaded([], true)
    await mirrors.startMirror(null)
    mirrors.choose({ target: { value: 'bucket-b2' } }, 'bucket')
    Assert.equals('bucket-b2', mirrors.form.bucket)
  }

  async testStartSendsTheForm() {
    const mirrors = await this.loaded([], true)
    await mirrors.startMirror(null)
    await mirrors.start(null)
    Assert.equals('add d1 bucket-a1', this.calls[0])
  }

  async testStartClosesTheDialog() {
    const mirrors = await this.loaded([], true)
    await mirrors.startMirror(null)
    await mirrors.start(null)
    Assert.equals(false, mirrors.starting)
  }

  async testRefusedStartShowsWhy() {
    const mirrors = await this.refusing()
    await mirrors.startMirror(null)
    await mirrors.start(null)
    Assert.equals('The bucket files already holds files; choose an empty bucket.', mirrors.notice)
  }

  async testRefusedStartKeepsTheDialog() {
    const mirrors = await this.refusing()
    await mirrors.startMirror(null)
    await mirrors.start(null)
    Assert.equals(true, mirrors.starting)
  }

  async testCloseStartHidesTheDialog() {
    const mirrors = await this.loaded([], true)
    await mirrors.startMirror(null)
    mirrors.closeStart(null)
    Assert.equals(false, mirrors.starting)
  }

  async testSyncNowAsksTheServer() {
    const mirrors = await this.loaded([MirrorServiceTest.VIEW], true)
    await mirrors.syncNow(null, 'pair-1')
    Assert.equals('sync pair-1', this.calls[0])
  }

  async testPauseAsksTheServer() {
    const mirrors = await this.loaded([MirrorServiceTest.VIEW], true)
    await mirrors.setPaused(null, 'pair-1', true)
    Assert.equals('pause pair-1 true', this.calls[0])
  }

  async testAllowDeletesAsksTheServer() {
    const mirrors = await this.loaded([MirrorServiceTest.VIEW], true)
    await mirrors.allowDeletes(null, 'pair-1')
    Assert.equals('allow pair-1', this.calls[0])
  }

  async testUseDriveAsksTheServer() {
    const mirrors = await this.loaded([MirrorServiceTest.VIEW], true)
    await mirrors.useDrive(null, 'pair-1')
    Assert.equals('use pair-1', this.calls[0])
  }

  async testRefusedActionShowsWhy() {
    const mirrors = await this.loaded([MirrorServiceTest.VIEW], true)
    this.serverClient.syncMirror = async () => { throw MirrorServiceTest.REFUSED }
    await mirrors.syncNow(null, 'pair-1')
    Assert.equals(true, mirrors.notice.startsWith('The bucket files'))
  }

  /** @param {string[]} focused */
  clickIn(focused) {
    const element = (place) => ({ focus: () => focused.push(place) })
    return { view: { setTimeout: (work) => work(), document: { querySelector: element } } }
  }

  async testAskStopFocusesTheDialog() {
    const focused = []
    const mirrors = await this.loaded([MirrorServiceTest.VIEW], true)
    mirrors.askStop(this.clickIn(focused), 'pair-1', 'ANVIL → Backup')
    Assert.equals(true, focused[0].startsWith('.finder-dialog input'))
  }

  async testCancelStopGivesFocusBackToTheDrive() {
    const focused = []
    const mirrors = await this.loaded([MirrorServiceTest.VIEW], true)
    mirrors.askStop(null, 'pair-1', 'ANVIL → Backup', 'd1')
    mirrors.cancelStop(this.clickIn(focused))
    Assert.equals('[data-place="d1"]', focused[0])
  }

  async testCloseRestoreGivesFocusBackToTheBucket() {
    const focused = []
    const mirrors = await this.loaded([this.view({ state: 'drive_missing' })], true)
    await mirrors.askRestore(null, 'pair-1', 'ANVIL → Backup', 'bucket-a1')
    mirrors.closeRestore(this.clickIn(focused))
    Assert.equals('[data-place="bucket-a1"]', focused[0])
  }

  async testCloseStartGivesFocusBackToTheDrive() {
    const focused = []
    const mirrors = await this.loaded([], true)
    await mirrors.startMirror(null, 'd2')
    mirrors.closeStart(this.clickIn(focused))
    Assert.equals('[data-place="d2"]', focused[0])
  }

  async testStartPresetsTheChosenDrive() {
    const mirrors = await this.loaded([], true)
    await mirrors.startMirror(null, 'd2')
    Assert.equals('d2', mirrors.form.drive)
  }

  async testRowsAreSharedWithTheSidebar() {
    await this.loaded([MirrorServiceTest.VIEW], true)
    Assert.equals('pair-1', this.marks[0].rows[0].id)
  }

  async testStreamedRowsAreSharedWithTheSidebar() {
    const mirrors = await this.loaded([], true)
    mirrors.changed({ mirrors: [this.view({ state: 'syncing' })] })
    Assert.equals('Copying changes', this.marks[1].rows[0].stateText)
  }

  async testRowNamesTheBucket() {
    Assert.equals('Backup', (await this.loaded([MirrorServiceTest.VIEW], true)).rows[0].bucketName)
  }

  async testAskStopNamesTheMirror() {
    const mirrors = await this.loaded([MirrorServiceTest.VIEW], true)
    mirrors.askStop(null, 'pair-1', 'ANVIL → Backup')
    Assert.equals('ANVIL → Backup', mirrors.stoppingTitle)
  }

  async testCancelStopForgetsTheMirror() {
    const mirrors = await this.loaded([MirrorServiceTest.VIEW], true)
    mirrors.askStop(null, 'pair-1', 'ANVIL → Backup')
    mirrors.cancelStop(null)
    Assert.equals('', mirrors.stoppingId)
  }

  async testStopAsksTheServer() {
    const mirrors = await this.loaded([MirrorServiceTest.VIEW], true)
    mirrors.askStop(null, 'pair-1', 'ANVIL → Backup')
    await mirrors.stop(null)
    Assert.equals('remove pair-1', this.calls[0])
  }

  async testRestoreOffersWritableDrives() {
    const mirrors = await this.loaded([this.view({ state: 'drive_missing' })], true)
    await mirrors.askRestore(null, 'pair-1', 'ANVIL → Backup')
    Assert.equals('ANVIL', mirrors.driveChoices.map((choice) => choice.name).join(','))
  }

  async testChoosingARestoreDrive() {
    const mirrors = await this.loaded([this.view({ state: 'drive_missing' })], true)
    await mirrors.askRestore(null, 'pair-1', 'ANVIL → Backup')
    mirrors.chooseRestoreDrive({ target: { value: 'd9' } })
    Assert.equals('d9', mirrors.restoreDrive)
  }

  async testRestoreSendsTheDrive() {
    const mirrors = await this.loaded([this.view({ state: 'drive_missing' })], true)
    await mirrors.askRestore(null, 'pair-1', 'ANVIL → Backup')
    await mirrors.restore(null)
    Assert.equals('restore pair-1 d1', this.calls[0])
  }

  async testRestoreClosesTheDialog() {
    const mirrors = await this.loaded([this.view({ state: 'drive_missing' })], true)
    await mirrors.askRestore(null, 'pair-1', 'ANVIL → Backup')
    await mirrors.restore(null)
    Assert.equals('', mirrors.restoringId)
  }

  async testRefusedRestoreShowsWhy() {
    const mirrors = await this.refusing()
    await mirrors.askRestore(null, 'pair-1', 'ANVIL → Backup')
    await mirrors.restore(null)
    Assert.equals(true, mirrors.notice.startsWith('The bucket files'))
  }

  async testRefusedRestoreKeepsTheDialog() {
    const mirrors = await this.refusing()
    await mirrors.askRestore(null, 'pair-1', 'ANVIL → Backup')
    await mirrors.restore(null)
    Assert.equals('pair-1', mirrors.restoringId)
  }

  async testCloseRestoreHidesTheDialog() {
    const mirrors = await this.loaded([this.view({ state: 'drive_missing' })], true)
    await mirrors.askRestore(null, 'pair-1', 'ANVIL → Backup')
    mirrors.closeRestore(null)
    Assert.equals('', mirrors.restoringId)
  }
}
