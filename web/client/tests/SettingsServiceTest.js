@Test(SettingsTestSetup, {"partition":"tests"})
export default class SettingsServiceTest {
  static ADA = { id: 'vault-1', name: 'Ada', admin: false, network: false }
  static MUSIC = { id: 'c', name: 'Music', path: '/Volumes/Music', open: true, connected: true, writable: true }
  static REPORT = { drives: [SettingsServiceTest.MUSIC], limits: { file_bytes: 2500000000 }, people: [SettingsServiceTest.ADA] }

  /** @type {PeopleClient} */
  @Fake
  peopleClient
  /** @type {DocumentTitle} */
  @Fake
  documentTitle
  calls = []

  static refusal() {
    throw { status: 400, body: { message: 'the vault of Ada is not there yet' } }
  }

  async page(answer = () => SettingsServiceTest.REPORT, report = SettingsServiceTest.REPORT) {
    this.calls = []
    const call = (kind) => async (...args) => {
      this.calls.push(`${kind} ${JSON.stringify(args)}`)
      return answer()
    }
    this.peopleClient = { getReport: async () => report, setDrive: call('drive'), setLimits: call('limits'), setAdmin: call('admin'), setPassword: call('password'), removePerson: call('remove') }
    this.documentTitle = { set: () => undefined }
    const page = this.construct(SettingsService)
    await page.initialize()
    return page
  }

  async asked(question, answer) {
    const page = await this.page(answer)
    page.ask(null, question, 'vault-1')
    return page
  }

  async testShowsTheDrivesAndTheLimits() {
    const { drives, limits } = await this.page()
    Assert.equals('Music true 2.5 ', `${drives[0].name} ${drives[0].open} ${limits.file} ${limits.person}`)
  }

  async testAsksBeforeADriveIsOpened() {
    const page = await this.page()
    page.askDrive(null, 'c')
    Assert.equals('c 0', `${page.askedDrive} ${this.calls.length}`)
  }

  async testAnAnsweredQuestionCloses() {
    const page = await this.page()
    page.askDrive(null, 'c')
    await page.setDrive(null, 'c', true)
    Assert.equals('', page.askedDrive)
  }

  async testOpensADriveForPeople() {
    const page = await this.page()
    await page.setDrive(null, 'c', true)
    Assert.equals('drive ["c",{"open":true}] ', `${this.calls.join()} ${page.driveNotice}`)
  }

  async testARefusedDriveShowsTheReason() {
    const page = await this.page(SettingsServiceTest.refusal)
    await page.setDrive(null, 'c', true)
    Assert.equals('The vault of Ada is not there yet.', page.driveNotice)
  }

  async testSavesTheLimitsInBytes() {
    const page = await this.page()
    page.typeLimit({ target: { value: '' } }, 'file')
    page.typeLimit({ target: { value: '0.5' } }, 'person')
    await page.saveLimits(null)
    Assert.equals('limits [{"file_bytes":null,"person_bytes":500000000}] The limits are saved.', `${this.calls.join()} ${page.limitsSaved}`)
  }

  async testARefusedLimitShowsTheReason() {
    const page = await this.page(SettingsServiceTest.refusal)
    await page.saveLimits(null)
    Assert.equals('The vault of Ada is not there yet. ', `${page.limitNotice} ${page.limitsSaved}`)
  }

  async testAsksBeforeAChange() {
    const page = await this.asked('remove')
    Assert.equals('remove Ada 0', `${page.question} ${page.person.name} ${this.calls.length}`)
  }

  async testCancelChangesNothing() {
    const page = await this.asked('remove')
    page.cancel(null)
    Assert.equals(' 0', `${page.question} ${this.calls.length}`)
  }

  async testMakesAPersonAnAdmin() {
    const page = await this.asked('admin')
    await page.changeAdmin(null)
    Assert.equals('admin ["vault-1",{"admin":true}] Ada is an admin now.', `${this.calls.join()} ${page.saved}`)
  }

  async testGivesANewPassword() {
    const page = await this.asked('password')
    page.typePassword({ target: { value: 'battery staple' } })
    await page.setPassword(null)
    Assert.equals('password ["vault-1",{"password":"battery staple"}] ', `${this.calls.join()} ${page.password}`)
  }

  async testRemovesAPerson() {
    const page = await this.asked('remove', () => ({ drives: [], limits: {}, people: [] }))
    await page.removePerson(null)
    Assert.equals('remove ["vault-1"] 0', `${this.calls.join()} ${page.people.length}`)
  }

  async testARefusedChangeKeepsTheQuestionOpen() {
    const page = await this.asked('remove', SettingsServiceTest.refusal)
    await page.removePerson(null)
    Assert.equals('remove The vault of Ada is not there yet.', `${page.question} ${page.peopleNotice}`)
  }
}
