@Test(AppTestSetup, {"partition":"tests"})
export default class AppServiceTest {
  static PHOTOS = { name: 'photos', drive_name: 'Files', connected: true, writable: true, access_key: 'SL1', allow: ['192.168.1.5/32', 'fd00::1/128', '10.42.0.0/16'], file_bytes: 2500000000 }
  static REPORT = { address: 'http://127.0.0.1:9000', port: 9000, guarded: true, drives: [{ id: 'd1', name: 'Files' }], apps: [AppServiceTest.PHOTOS] }
  static KEY = { name: 'photos', access_key: 'SL2', secret_key: 'secret' }

  /** @type {AppClient} */
  @Fake
  appClient
  calls = []

  static refusal() {
    throw { status: 409, body: { message: 'this name is already used' } }
  }

  async page(answer, report = AppServiceTest.REPORT) {
    this.calls = []
    const call = (kind, usual) => async (...args) => {
      this.calls.push(`${kind} ${JSON.stringify(args)}`)
      return answer ? answer() : usual
    }
    this.appClient = { getReport: async () => report, add: call('add', AppServiceTest.KEY), renewKey: call('key', AppServiceTest.KEY), setLimits: call('limits', report), setAllow: call('allow', report), remove: call('remove', { ...report, apps: [] }) }
    const page = this.construct(AppService)
    await page.initialize()
    return page
  }

  async asked(question, answer) {
    const page = await this.page(answer)
    page.ask(null, question, 'photos')
    return page
  }

  async stateOf(change) {
    const app = { ...AppServiceTest.PHOTOS, ...change }
    const page = await this.page(undefined, { ...AppServiceTest.REPORT, apps: [app] })
    return page.rows[0].state
  }

  async testShowsTheApps() {
    const { rows, address } = await this.page()
    Assert.equals('photos SL1 Largest file: 2.5 GB. Space: no limit. http://127.0.0.1:9000', `${rows[0].name} ${rows[0].accessKey} ${rows[0].limits} ${address}`)
  }

  async testShowsWhereTheFilesAre() {
    Assert.equals('Folder Apps/photos on Files, ready', await this.stateOf({}))
  }

  async testShowsADriveThatIsAway() {
    Assert.equals('Folder Apps/photos on Files, drive not connected now', await this.stateOf({ connected: false, writable: false }))
  }

  async testShowsADriveThatIsViewOnly() {
    Assert.equals('Folder Apps/photos on Files, view only now', await this.stateOf({ writable: false }))
  }

  async testAnEmptyAnswerShowsNoApps() {
    const page = await this.page(undefined, null)
    Assert.equals('0 true true', `${page.rows.length} ${page.ready} ${page.guarded}`)
  }

  async testTheFirstDriveIsChosen() {
    const page = await this.page()
    page.ask(null, 'add', '')
    Assert.equals('add d1', `${page.question} ${page.form.drive}`)
  }

  async testWithoutADriveNothingIsChosen() {
    const page = await this.page(undefined, { ...AppServiceTest.REPORT, drives: [] })
    page.ask(null, 'add', '')
    Assert.equals('', page.form.drive)
  }

  async testAddsAnAppAndShowsItsKeyOnce() {
    const page = await this.page()
    page.ask(null, 'add', '')
    page.type({ target: { value: ' photos ' } }, 'name')
    page.type({ target: { value: '10.0.0.1\n10.1.0.0/16, ' } }, 'addresses')
    await page.add(null)
    Assert.equals('add [{"name":"photos","drive":"d1","allow":["10.0.0.1","10.1.0.0/16"]}] secret ', `${this.calls.join()} ${page.key.secret_key} ${page.question}`)
  }

  async testHidesTheKey() {
    const page = await this.asked('key')
    await page.renewKey(null)
    page.hideKey(null)
    Assert.equals('', page.key.secret_key)
  }

  async testAnotherQuestionHidesTheKey() {
    const page = await this.asked('key')
    await page.renewKey(null)
    page.ask(null, 'limits', 'photos')
    Assert.equals('', page.key.secret_key)
  }

  async testARefusedAppShowsTheReason() {
    const page = await this.page(AppServiceTest.refusal)
    page.ask(null, 'add', '')
    await page.add(null)
    Assert.equals('add This name is already used.  false', `${page.question} ${page.notice} ${page.key.name} ${page.busy}`)
  }

  async testMakesANewKey() {
    const page = await this.asked('key')
    await page.renewKey(null)
    Assert.equals('key ["photos"] SL2', `${this.calls.join()} ${page.key.access_key}`)
  }

  async testAnEmptyKeyShowsNothing() {
    const page = await this.asked('key', () => undefined)
    await page.renewKey(null)
    Assert.equals('', page.key.name)
  }

  async testTheLimitsStartWithTheOldOnes() {
    const page = await this.asked('limits')
    Assert.equals('2.5 ', `${page.form.file} ${page.form.space}`)
  }

  async testSavesTheLimitsInBytes() {
    const page = await this.asked('limits')
    page.type({ target: { value: '1' } }, 'space')
    await page.saveLimits(null)
    Assert.equals('limits ["photos",{"file_bytes":2500000000,"space_bytes":1000000000}] The limits of photos are saved.', `${this.calls.join()} ${page.saved}`)
  }

  async testRemovesAnApp() {
    const page = await this.asked('remove')
    await page.remove(null)
    Assert.equals('remove ["photos"] 0 true', `${this.calls.join()} ${page.rows.length} ${page.saved.includes('Apps/photos')}`)
  }

  async testCancelChangesNothing() {
    const page = await this.asked('remove')
    page.cancel(null)
    Assert.equals(' 0', `${page.question} ${this.calls.length}`)
  }

  async testShowsTheAllowedAddresses() {
    const { rows } = await this.page()
    Assert.equals('Allows 192.168.1.5, fd00::1, 10.42.0.0/16 to port 9000 ', `${rows[0].addresses} ${rows[0].refused}`)
  }

  async testAGroupWithoutAnAddressIsRefused() {
    const { rows } = await this.page(undefined, { ...AppServiceTest.REPORT, apps: [{ ...AppServiceTest.PHOTOS, allow: [] }] })
    Assert.equals(true, rows[0].addresses.includes('every request is refused'))
  }

  async testShowsTheRefusedAddress() {
    const refused = { address: '10.1.2.3', at: 1 }
    const { rows } = await this.page(undefined, { ...AppServiceTest.REPORT, apps: [{ ...AppServiceTest.PHOTOS, refused }] })
    Assert.equals(true, rows[0].refused.startsWith('Refused the address 10.1.2.3 at '))
  }

  async testTheAddressesStartWithTheOldOnes() {
    const page = await this.asked('addresses')
    Assert.equals('192.168.1.5\nfd00::1\n10.42.0.0/16', page.form.addresses)
  }

  async testSavesTheAddresses() {
    const page = await this.asked('addresses')
    page.type({ target: { value: ' 10.0.0.1\n10.1.0.0/16, ' } }, 'addresses')
    await page.saveAddresses(null)
    Assert.equals('allow ["photos",{"allow":["10.0.0.1","10.1.0.0/16"]}] The addresses of photos are saved.', `${this.calls.join()} ${page.saved}`)
  }

  async testARefusedAddressShowsTheReason() {
    const page = await this.page(AppServiceTest.refusal)
    page.ask(null, 'addresses', 'photos')
    await page.saveAddresses(null)
    Assert.equals('addresses  true', `${page.question} ${page.saved} ${page.notice !== ''}`)
  }
}
