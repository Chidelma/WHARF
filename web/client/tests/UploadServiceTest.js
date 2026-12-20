@Test(UploadTestSetup, {"partition":"tests"})
export default class UploadServiceTest {
  /** @type {TacFiles} */
  @Fake
  files
  /** @type {ServerClient} */
  @Fake
  serverClient
  /** @type {ApplicationEventPublisher} */
  @Fake
  applicationEventPublisher
  /** @type {JobsSettled[]} */
  settled = []
  /** @type {string[]} */
  calls = []
  /** @type {UploadStart[]} */
  checks = []

  static HASH = 'a'.repeat(64)
  static DROPPED = { zone: 'd1/Photos', id: 'f1', name: 'beach.jpg', size: 5, media: 'image/jpeg', sha256: UploadServiceTest.HASH, index: 0, count: 1 }
  static SECOND = { ...UploadServiceTest.DROPPED, id: 'f2', name: 'sea.jpg', index: 1, count: 2 }
  static FREE = { offset: 0, clash: false }
  static TAKEN = { offset: 0, clash: true }
  static DONE = { upload: 'u1', id: 'f1', status: 200, body: '{"paths":["beach.jpg"]}', truncated: false, error: '' }
  static LOST = { upload: 'u1', id: 'f1', status: 0, body: '', truncated: false, error: 'UPLOAD_NETWORK' }
  static REFUSED = { upload: 'u1', id: 'f1', status: 400, body: '{"message":"the uploaded bytes do not match the file"}', truncated: false, error: '' }

  /** @param {(UploadState | void)[]} answers */
  service(answers) {
    this.calls = []
    this.checks = []
    this.settled = []
    this.applicationEventPublisher = { publishEvent: (name, event) => this.settled.push(event) }
    const states = [...answers]
    this.files = {
      pick: (accept, multiple) => this.calls.push(`pick ${accept} ${multiple}`),
      upload: (id, method, address, headers) => this.calls.push(`upload ${id} ${method} ${address} ${headers}`),
      release: (id) => this.calls.push(`release ${id}`),
    }
    this.serverClient = {
      checkUpload: async (drive, body) => {
        this.checks.push({ drive, ...body })
        return states.shift()
      },
    }
    return this.construct(UploadService)
  }

  /** @param {string} start */
  callsStarting(start) {
    return this.calls.filter((call) => call.startsWith(start))
  }

  async testChooseOpensThePicker() {
    const upload = this.service([])
    upload.choose(null)
    Assert.equals('pick  true', this.calls[0])
  }

  async testDropChecksTheFolder() {
    const upload = this.service([UploadServiceTest.FREE])
    await upload.dropped(UploadServiceTest.DROPPED)
    Assert.equals('d1 Photos beach.jpg 5', `${this.checks[0].drive} ${this.checks[0].path} ${this.checks[0].name} ${this.checks[0].size}`)
  }

  async testFreeNameIsSentAtOnce() {
    const upload = this.service([UploadServiceTest.FREE])
    await upload.dropped(UploadServiceTest.DROPPED)
    Assert.equals(`upload f1 PUT /api/drives/d1/uploads?path=Photos&name=beach.jpg&size=5&sha256=${UploadServiceTest.HASH}&clash=ask content-type: application/octet-stream`, this.calls[0])
  }

  async testDropOnTheDriveTopUsesAnEmptyPath() {
    const upload = this.service([UploadServiceTest.FREE])
    await upload.dropped({ ...UploadServiceTest.DROPPED, zone: 'd1/' })
    Assert.equals('', this.checks[0].path)
  }

  async testDropInAFolderPathKeepsItsSlashes() {
    const upload = this.service([UploadServiceTest.FREE])
    await upload.dropped({ ...UploadServiceTest.DROPPED, zone: 'd1/Photos/2026' })
    Assert.equals('Photos/2026', this.checks[0].path)
  }

  async testPickedFileGoesToTheOpenFolder() {
    const upload = this.service([UploadServiceTest.FREE])
    upload.folderWatched({ drive: 'd2', path: 'Music' })
    await upload.picked(UploadServiceTest.DROPPED)
    Assert.equals('d2 Music', `${this.checks[0].drive} ${this.checks[0].path}`)
  }

  async testANewVersionKeepsTheNameOfTheSharedFile() {
    const upload = this.service([UploadServiceTest.TAKEN])
    upload.folderWatched({ drive: 'shared-a1', path: '' })
    upload.chooseVersion(null, 'plan.txt')
    await upload.picked(UploadServiceTest.DROPPED)
    Assert.equals('pick  false plan.txt true', `${this.calls[0]} ${this.checks[0].name} ${upload.asking}`)
  }

  async testAnOrdinaryUploadKeepsItsOwnName() {
    const upload = this.service([UploadServiceTest.FREE])
    upload.chooseVersion(null, 'plan.txt')
    upload.choose(null)
    await upload.picked(UploadServiceTest.DROPPED)
    Assert.equals('beach.jpg', this.checks[0].name)
  }

  async testPickedFileBeforeAnyFolderHasNoDrive() {
    const upload = this.service([undefined])
    await upload.picked(UploadServiceTest.DROPPED)
    Assert.equals('', this.checks[0].drive)
  }

  async testTheLastUploadTellsThatTheWorkIsDone() {
    const upload = this.service([UploadServiceTest.FREE, UploadServiceTest.FREE])
    await upload.dropped(UploadServiceTest.DROPPED)
    await upload.dropped(UploadServiceTest.SECOND)
    await upload.uploadFinished(UploadServiceTest.DONE)
    const early = this.settled.length
    await upload.uploadFinished({ ...UploadServiceTest.DONE, id: 'f2' })
    Assert.equals('0 [{"finished":2}]', `${early} ${JSON.stringify(this.settled)}`)
  }

  async testSecondFileWaits() {
    const upload = this.service([UploadServiceTest.FREE, UploadServiceTest.FREE])
    await upload.dropped(UploadServiceTest.DROPPED)
    await upload.dropped(UploadServiceTest.SECOND)
    Assert.equals('1 file waiting to upload', upload.waitingText)
  }

  async testManyFilesWaitingAreCounted() {
    const upload = this.service([UploadServiceTest.FREE])
    await upload.dropped(UploadServiceTest.DROPPED)
    await upload.dropped(UploadServiceTest.SECOND)
    await upload.dropped({ ...UploadServiceTest.SECOND, id: 'f3' })
    Assert.equals('2 files waiting to upload', upload.waitingText)
  }

  async testFinishedUploadStartsTheNext() {
    const upload = this.service([UploadServiceTest.FREE, UploadServiceTest.FREE])
    await upload.dropped(UploadServiceTest.DROPPED)
    await upload.dropped(UploadServiceTest.SECOND)
    await upload.uploadFinished(UploadServiceTest.DONE)
    Assert.equals(2, this.callsStarting('upload').length)
  }

  async testFinishedUploadIsReleased() {
    const upload = this.service([UploadServiceTest.FREE])
    await upload.dropped(UploadServiceTest.DROPPED)
    await upload.uploadFinished(UploadServiceTest.DONE)
    Assert.equals('release f1', this.callsStarting('release')[0])
  }

  async testLostConnectionTriesAgain() {
    const upload = this.service([UploadServiceTest.FREE])
    await upload.dropped(UploadServiceTest.DROPPED)
    await upload.uploadFinished(UploadServiceTest.LOST)
    Assert.equals(2, this.callsStarting('upload').length)
  }

  async testThirdLostConnectionGivesUp() {
    const upload = this.service([UploadServiceTest.FREE])
    await upload.dropped(UploadServiceTest.DROPPED)
    await upload.uploadFinished(UploadServiceTest.LOST)
    await upload.uploadFinished(UploadServiceTest.LOST)
    await upload.uploadFinished(UploadServiceTest.LOST)
    Assert.equals('beach.jpg was not uploaded: UPLOAD_NETWORK', upload.notice)
  }

  async testRefusedUploadShowsTheServerMessage() {
    const upload = this.service([UploadServiceTest.FREE])
    await upload.dropped(UploadServiceTest.DROPPED)
    await upload.uploadFinished(UploadServiceTest.REFUSED)
    Assert.equals('beach.jpg was not uploaded: the uploaded bytes do not match the file', upload.notice)
  }

  async testAnswerWithoutMessageShowsTheStatus() {
    const upload = this.service([UploadServiceTest.FREE])
    await upload.dropped(UploadServiceTest.DROPPED)
    await upload.uploadFinished({ ...UploadServiceTest.REFUSED, status: 502, body: 'Bad gateway' })
    Assert.equals('beach.jpg was not uploaded: the server answered 502', upload.notice)
  }

  async testUncheckedFileIsNotSent() {
    const upload = this.service([undefined])
    await upload.dropped(UploadServiceTest.DROPPED)
    Assert.equals(0, this.callsStarting('upload').length)
  }

  async testUncheckedFileSaysWhy() {
    const upload = this.service([undefined])
    await upload.dropped(UploadServiceTest.DROPPED)
    Assert.equals('beach.jpg was not uploaded. Drop it on a folder of a drive you can change.', upload.notice)
  }

  async testClashAsksFirst() {
    const upload = this.service([UploadServiceTest.TAKEN])
    await upload.dropped(UploadServiceTest.DROPPED)
    Assert.equals('beach.jpg', upload.clashName)
    Assert.equals(true, upload.asking)
  }

  async testClashAnswerSendsWithTheRule() {
    const upload = this.service([UploadServiceTest.TAKEN])
    await upload.dropped(UploadServiceTest.DROPPED)
    upload.chooseClash(null, 'keep_both')
    Assert.equals(true, this.calls[0].includes('clash=keep_both'))
  }

  async testRetryKeepsTheRule() {
    const upload = this.service([UploadServiceTest.TAKEN])
    await upload.dropped(UploadServiceTest.DROPPED)
    upload.chooseClash(null, 'replace')
    await upload.uploadFinished(UploadServiceTest.LOST)
    Assert.equals(true, this.calls[1].includes('clash=replace'))
  }

  async testAnswerForAllIsUsedAgain() {
    const upload = this.service([UploadServiceTest.TAKEN, UploadServiceTest.TAKEN])
    await upload.dropped(UploadServiceTest.DROPPED)
    await upload.dropped(UploadServiceTest.SECOND)
    upload.toggleApplyToAll(null)
    upload.chooseClash(null, 'skip')
    await upload.uploadFinished(UploadServiceTest.DONE)
    Assert.equals(false, upload.asking)
    Assert.equals(true, this.calls[2].includes('clash=skip'))
  }

  async testAnswerForOneAsksAgain() {
    const upload = this.service([UploadServiceTest.TAKEN, UploadServiceTest.TAKEN])
    await upload.dropped(UploadServiceTest.DROPPED)
    await upload.dropped(UploadServiceTest.SECOND)
    upload.chooseClash(null, 'skip')
    await upload.uploadFinished(UploadServiceTest.DONE)
    Assert.equals(true, upload.asking)
  }

  async testLastUploadForgetsTheAnswerForAll() {
    const upload = this.service([UploadServiceTest.TAKEN])
    await upload.dropped(UploadServiceTest.DROPPED)
    upload.toggleApplyToAll(null)
    upload.chooseClash(null, 'skip')
    await upload.uploadFinished(UploadServiceTest.DONE)
    Assert.equals(false, upload.applyToAll)
  }

  async testStopDropsEveryFile() {
    const upload = this.service([UploadServiceTest.TAKEN])
    await upload.dropped(UploadServiceTest.DROPPED)
    await upload.dropped(UploadServiceTest.SECOND)
    await upload.stopAll(null)
    Assert.equals('release f2,release f1', this.callsStarting('release').join(','))
    Assert.equals('', upload.waitingText)
  }

  async testDroppedFolderExplains() {
    const upload = this.service([])
    upload.callFailed({ api: 'files', call: 'drop', message: 'NotReadableError' })
    Assert.equals('Files could not be read. Folders cannot be dropped yet: open the folder and drop the files in it.', upload.notice)
  }

  async testPickProblemShowsItsMessage() {
    const upload = this.service([])
    upload.callFailed({ api: 'files', call: 'pick', message: 'too many files' })
    Assert.equals('too many files', upload.notice)
  }

  async testOtherBrowserProblemsAreIgnored() {
    const upload = this.service([])
    upload.callFailed({ api: 'clipboard', call: 'read', message: 'denied' })
    Assert.equals('', upload.notice)
  }

  async testNoticeCanBeDismissed() {
    const upload = this.service([undefined])
    await upload.dropped(UploadServiceTest.DROPPED)
    upload.dismissNotice(null)
    Assert.equals('', upload.notice)
  }

  /** @param {(UploadState | void)[]} later */
  refusing(later) {
    const upload = this.service(later)
    const { checkUpload } = this.serverClient
    const refusal = Object.assign(new Error('refused'), { status: 404, body: { message: 'the server is not connected to this network drive now' } })
    const answers = [() => Promise.reject(refusal), checkUpload]
    this.serverClient.checkUpload = (drive, body) => /** @type {typeof checkUpload} */ (answers.shift())(drive, body)
    return upload
  }

  async testARefusedUploadSaysWhy() {
    const upload = this.refusing([])
    await upload.dropped(UploadServiceTest.DROPPED)
    Assert.equals('beach.jpg was not uploaded. The server is not connected to this network drive now.', upload.notice)
  }

  async testTheNextUploadStartsAfterARefusedOne() {
    const upload = this.refusing([UploadServiceTest.FREE])
    await upload.dropped(UploadServiceTest.DROPPED)
    await upload.dropped(UploadServiceTest.SECOND)
    Assert.equals(1, this.callsStarting('upload f2').length)
  }
}
