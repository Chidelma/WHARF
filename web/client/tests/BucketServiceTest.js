@Test(BucketTestSetup, {"partition":"tests"})
export default class BucketServiceTest {
  /** @type {ServerClient} */
  @Fake
  serverClient
  /** @type {string[]} */
  calls = []
  /** @type {string[]} */
  profiles = ['home', 'default']

  static BACKUP = { id: 'bucket-x1', name: 'Backup', bucket: 'my-files', endpoint: 'https://s3.example.com', profile: 'default', automatic: false }
  static PHOTOS = { id: 'bucket-aws-686f6d65-photos', name: 'photos', bucket: 'photos', endpoint: 'https://s3.eu-west-2.amazonaws.com', profile: 'home', automatic: true }
  static PROBLEM = { profile: 'work', message: 'The storage service did not accept the keys' }
  /** @type {BucketView[]} */
  buckets = [BucketServiceTest.BACKUP, BucketServiceTest.PHOTOS]
  static REFUSED = { status: 502, body: { message: 'the bucket did not answer: access denied' } }

  /** @param {boolean} local */
  async loaded(local) {
    this.calls = []
    this.serverClient = {
      getBuckets: async () => this.buckets,
      getBucketSettings: async () => ({ local, profiles: this.profiles, credentials_file: '/home/sluice/.aws/credentials', problems: [BucketServiceTest.PROBLEM] }),
      refreshBuckets: async () => { this.calls.push('refresh') },
      addBucket: async (form) => { this.calls.push(`add ${JSON.stringify(form)}`) },
      removeBucket: async (id) => { this.calls.push(`remove ${id}`) },
    }
    const buckets = this.construct(BucketService)
    await buckets.adminVisit({ admin: true })
    return buckets
  }

  async testListsConnectedBuckets() {
    Assert.equals('Backup', (await this.loaded(true)).rows[0].name)
  }

  async testShowsTheBucketAndHost() {
    Assert.equals('my-files · s3.example.com', (await this.loaded(true)).rows[0].detailText)
  }

  async testKnowsWhenTheBrowserIsOnTheServer() {
    Assert.equals(true, (await this.loaded(true)).local)
  }

  async testKnowsWhenTheBrowserIsElsewhere() {
    Assert.equals(false, (await this.loaded(false)).local)
  }

  async testNoAnswerMeansNoBuckets() {
    this.serverClient = { getBuckets: async () => undefined, getBucketSettings: async () => undefined }
    const buckets = this.construct(BucketService)
    await buckets.load()
    Assert.equals(0, buckets.rows.length)
  }

  async testNoAnswerMeansNotLocal() {
    this.serverClient = { getBuckets: async () => undefined, getBucketSettings: async () => undefined }
    const buckets = this.construct(BucketService)
    await buckets.load()
    Assert.equals(false, buckets.local)
  }

  /** @param {string[]} focused */
  clickIn(focused) {
    const element = (place) => ({ focus: () => focused.push(place), select: () => focused.push(`select ${place}`) })
    return { view: { setTimeout: (work) => work(), document: { querySelector: element } } }
  }

  async testStartAddFocusesTheForm() {
    const focused = []
    const buckets = await this.loaded(true)
    buckets.startAdd(this.clickIn(focused))
    Assert.equals(true, focused[0].startsWith('.finder-dialog input'))
  }

  async testClosingTheFormGivesFocusBack() {
    const focused = []
    const buckets = await this.loaded(true)
    buckets.closeAdd(this.clickIn(focused))
    Assert.equals('.finder-add[aria-label="Connect a bucket"]', focused[0])
  }

  async testStartAddOpensTheForm() {
    const buckets = await this.loaded(true)
    buckets.startAdd(null)
    Assert.equals(true, buckets.adding)
  }

  async testTypingFillsTheForm() {
    const buckets = await this.loaded(true)
    buckets.startAdd(null)
    buckets.typeField({ target: { value: 'https://s3.example.com' } }, 'endpoint')
    Assert.equals('https://s3.example.com', buckets.form.endpoint)
  }

  async testAddSendsTheForm() {
    const buckets = await this.loaded(true)
    buckets.startAdd(null)
    buckets.typeField({ target: { value: 'Backup' } }, 'name')
    await buckets.add(null)
    Assert.equals(true, this.calls[0].startsWith('add {"name":"Backup"'))
  }

  async testAddClosesTheForm() {
    const buckets = await this.loaded(true)
    buckets.startAdd(null)
    await buckets.add(null)
    Assert.equals(false, buckets.adding)
  }

  async testAddForgetsTheForm() {
    const buckets = await this.loaded(true)
    buckets.startAdd(null)
    buckets.typeField({ target: { value: 'Backup' } }, 'name')
    await buckets.add(null)
    Assert.equals('', buckets.form.name)
  }

  async testAddSendsTheChosenProfile() {
    const buckets = await this.loaded(true)
    buckets.startAdd(null)
    buckets.typeField({ target: { value: 'home' } }, 'profile')
    await buckets.add(null)
    Assert.equals(true, this.calls[0].includes('"profile":"home"'))
  }

  async testListsTheServerProfilesWithDefaultFirst() {
    Assert.equals('default,home', (await this.loaded(true)).profiles.join(','))
  }

  async testTheDefaultProfileIsChosenFirst() {
    const buckets = await this.loaded(true)
    buckets.startAdd(null)
    Assert.equals('default', buckets.form.profile)
  }

  async testWithoutDefaultTheFirstProfileIsChosen() {
    this.profiles = ['work', 'home']
    const buckets = await this.loaded(true)
    buckets.startAdd(null)
    Assert.equals('work', buckets.form.profile)
  }

  async testNoProfilesMeansNoChoice() {
    this.profiles = []
    const buckets = await this.loaded(true)
    buckets.startAdd(null)
    Assert.equals('', buckets.form.profile)
  }

  async testNamesTheCredentialsFile() {
    Assert.equals('/home/sluice/.aws/credentials', (await this.loaded(true)).credentialsFile)
  }

  async testCheckAgainReadsNewProfiles() {
    this.profiles = []
    const buckets = await this.loaded(true)
    buckets.startAdd(null)
    this.profiles = ['default']
    await buckets.checkAgain(null)
    Assert.equals('default', buckets.form.profile)
  }

  async testNoAnswerMeansNoProfiles() {
    this.serverClient = { getBuckets: async () => undefined, getBucketSettings: async () => undefined }
    const buckets = this.construct(BucketService)
    await buckets.load()
    Assert.equals(0, buckets.profiles.length)
  }

  async testNoAnswerMeansNoCredentialsFile() {
    this.serverClient = { getBuckets: async () => undefined, getBucketSettings: async () => undefined }
    const buckets = this.construct(BucketService)
    await buckets.load()
    Assert.equals('', buckets.credentialsFile)
  }

  async testRefusedAddShowsTheReason() {
    const buckets = await this.loaded(true)
    buckets.serverClient.addBucket = async () => { throw BucketServiceTest.REFUSED }
    buckets.startAdd(null)
    await buckets.add(null)
    Assert.equals('The bucket did not answer: access denied.', buckets.notice)
  }

  async testRefusedAddKeepsTheForm() {
    const buckets = await this.loaded(true)
    buckets.serverClient.addBucket = async () => { throw BucketServiceTest.REFUSED }
    buckets.startAdd(null)
    await buckets.add(null)
    Assert.equals(true, buckets.adding)
  }

  async testAddIsNotBusyAfterwards() {
    const buckets = await this.loaded(true)
    buckets.startAdd(null)
    await buckets.add(null)
    Assert.equals(false, buckets.busy)
  }

  async testCloseClearsTheForm() {
    const buckets = await this.loaded(true)
    buckets.startAdd(null)
    buckets.typeField({ target: { value: 'Backup' } }, 'name')
    buckets.closeAdd(null)
    Assert.equals('', buckets.form.name)
  }

  async testAskRemoveNamesTheBucket() {
    const buckets = await this.loaded(true)
    buckets.askRemove(null, 'bucket-x1', 'Backup')
    Assert.equals('Backup', buckets.removingName)
  }

  async testRemoveSendsTheId() {
    const buckets = await this.loaded(true)
    buckets.askRemove(null, 'bucket-x1', 'Backup')
    await buckets.remove(null)
    Assert.equals('remove bucket-x1', this.calls[0])
  }

  async testRemoveClosesTheQuestion() {
    const buckets = await this.loaded(true)
    buckets.askRemove(null, 'bucket-x1', 'Backup')
    await buckets.remove(null)
    Assert.equals('', buckets.removingId)
  }

  async testCancelRemoveSendsNothing() {
    const buckets = await this.loaded(true)
    buckets.askRemove(null, 'bucket-x1', 'Backup')
    buckets.cancelRemove(null)
    Assert.equals(0, this.calls.length)
  }

  async testShowsTheProfileOfAnAccountBucket() {
    Assert.equals('AWS profile home · s3.eu-west-2.amazonaws.com', (await this.loaded(true)).rows[1].detailText)
  }

  async testABucketConnectedByHandCanBeRemoved() {
    Assert.equals(true, (await this.loaded(true)).rows[0].removable)
  }

  async testAnAccountBucketCannotBeRemoved() {
    Assert.equals(false, (await this.loaded(true)).rows[1].removable)
  }

  async testListsTheProfileProblems() {
    Assert.equals('work', (await this.loaded(true)).problems[0].profile)
  }

  async testNoAnswerMeansNoProblems() {
    this.serverClient = { getBuckets: async () => undefined, getBucketSettings: async () => undefined }
    const buckets = this.construct(BucketService)
    await buckets.load()
    Assert.equals(0, buckets.problems.length)
  }

  async testRefreshAsksTheServerToListAgain() {
    const buckets = await this.loaded(true)
    await buckets.refresh(null)
    Assert.equals('refresh', this.calls[0])
  }

  async testRefreshShowsNewBuckets() {
    const buckets = await this.loaded(true)
    this.buckets = [BucketServiceTest.PHOTOS]
    await buckets.refresh(null)
    Assert.equals('photos', buckets.rows[0].name)
  }

  async testRefreshEndsChecking() {
    const buckets = await this.loaded(true)
    await buckets.refresh(null)
    Assert.equals(false, buckets.checking)
  }

  async testCheckAgainAsksTheServerToListAgain() {
    const buckets = await this.loaded(true)
    await buckets.checkAgain(null)
    Assert.equals('refresh', this.calls[0])
  }

  static MIRROR = { id: 'pair-1', title: 'ANVIL → Backup', driveId: 'd1', driveName: 'ANVIL', bucketId: 'bucket-x1', bucketName: 'Backup', stateText: 'Drive not connected', detailText: '', tone: 'warning', paused: false, canApprove: false, canConfirm: false, canRestore: true }

  async mirrored() {
    this.buckets = [BucketServiceTest.BACKUP, BucketServiceTest.PHOTOS]
    const buckets = await this.loaded(true)
    buckets.mirrorMarks({ rows: [BucketServiceTest.MIRROR] })
    return buckets
  }

  async testAMirroredBucketNamesItsDrive() {
    const buckets = await this.mirrored()
    Assert.equals('Backup (Mirror of ANVIL)', buckets.rows[0].label)
  }

  async testABucketWithoutAMirrorKeepsItsName() {
    const buckets = await this.mirrored()
    Assert.equals('photos', buckets.rows[1].label)
  }

  async testAMirroredBucketCarriesItsMirror() {
    const buckets = await this.mirrored()
    Assert.equals(true, buckets.rows[0].mirror.canRestore)
  }

  async testAMirroredBucketIsMarked() {
    const buckets = await this.mirrored()
    Assert.equals(true, buckets.rows[0].mirrored)
  }

  async testMarksBeforeTheBucketsAreKept() {
    this.serverClient = { getBuckets: async () => [BucketServiceTest.BACKUP], getBucketSettings: async () => undefined }
    const buckets = this.construct(BucketService)
    buckets.mirrorMarks({ rows: [BucketServiceTest.MIRROR] })
    await buckets.load()
    Assert.equals(true, buckets.rows[0].mirrored)
  }
}
