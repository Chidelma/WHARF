@Test(SettingsTestSetup, {"partition":"tests"})
export default class SettingsServiceTest {
  static ADA = { id: 'vault-1', name: 'Ada', admin: false, network: false }
  static REPORT = { vaults_folder: '/Volumes/Music/Vaults', shared_folder: '/Volumes/Music/Shared', vaults_connected: true, people: [SettingsServiceTest.ADA] }
  static DRIVES = [
    { id: 'a', name: 'Films', path: '/Volumes/Films', shared: true, writable: false },
    { id: 'b', name: 'Photos', path: '/Volumes/Photos', shared: true, writable: true },
    { id: 'c', name: 'Music', path: '/Volumes/Music', shared: true, writable: true },
  ]

  /** @type {PeopleClient} */
  @Fake
  peopleClient
  /** @type {ServerClient} */
  @Fake
  serverClient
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
    this.peopleClient = { getReport: async () => report, chooseVaults: call('vaults'), setAdmin: call('admin'), setPassword: call('password'), removePerson: call('remove') }
    this.serverClient = { getDrives: async () => SettingsServiceTest.DRIVES }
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

  async testShowsWhereTheVaultsAre() {
    const page = await this.page()
    Assert.equals('/Volumes/Music/Vaults /Volumes/Music/Shared true', `${page.vaultsFolder} ${page.sharedFolder} ${page.vaultsConnected}`)
  }

  async testOnlyWritableDrivesCanHoldTheVaults() {
    Assert.equals('Photos,Music', (await this.page()).places.map((place) => place.name).join())
  }

  async testTheDriveInUseIsChosen() {
    Assert.equals('c', (await this.page()).place)
  }

  async testWithoutAPlaceTheFirstDriveIsChosen() {
    const page = await this.page(undefined, { vaults_folder: '', vaults_connected: false, people: [] })
    Assert.equals('b', page.place)
  }

  async testSavesTheChosenDrive() {
    const page = await this.page()
    page.choosePlace({ target: { value: 'b' } })
    await page.savePlace(null)
    Assert.equals('vaults [{"drive":"b"}]', this.calls.join())
  }

  async testARefusedDriveShowsTheReason() {
    const page = await this.page(SettingsServiceTest.refusal)
    await page.savePlace(null)
    Assert.equals('The vault of Ada is not there yet.', page.vaultsNotice)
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
    const page = await this.asked('remove', () => ({ vaults_folder: '', vaults_connected: false, people: [] }))
    await page.removePerson(null)
    Assert.equals('remove ["vault-1"] 0', `${this.calls.join()} ${page.people.length}`)
  }

  async testARefusedChangeKeepsTheQuestionOpen() {
    const page = await this.asked('remove', SettingsServiceTest.refusal)
    await page.removePerson(null)
    Assert.equals('remove The vault of Ada is not there yet.', `${page.question} ${page.peopleNotice}`)
  }
}
