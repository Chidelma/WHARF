@Test(AppTestSetup, {"partition":"tests"})
export default class AppServiceTest {
  static PHOTOS = { name: 'photos', drive_name: 'Files', connected: true, writable: true, access_key: 'SL1', groups: ['pods'], file_bytes: 2500000000 }
  static GROUPS = [{ name: 'nas', rules: [{ from: '192.168.1.5/32', port: 9000 }, { from: 'fd00::1/128', port: 9000 }], apps: [] }, { name: 'pods', rules: [{ from: '10.42.0.0/16', port: 9000 }], apps: ['photos'] }]
  static REPORT = { address: 'http://127.0.0.1:9000', port: 9000, groups: AppServiceTest.GROUPS, guarded: true, drives: [{ id: 'd1', name: 'Files' }], apps: [AppServiceTest.PHOTOS] }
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
    this.appClient = { getReport: async () => report, add: call('add', AppServiceTest.KEY), renewKey: call('key', AppServiceTest.KEY), setLimits: call('limits', report), setGroups: call('groups', report), saveGroup: call('saveGroup', report), removeGroup: call('removeGroup', { ...report, groups: [] }), remove: call('remove', { ...report, apps: [] }) }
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
    await page.add(null)
    Assert.equals('add [{"name":"photos","drive":"d1","groups":[]}] secret ', `${this.calls.join()} ${page.key.secret_key} ${page.question}`)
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

  async testShowsTheGroups() {
    const { groupRows } = await this.page()
    Assert.equals('nas 192.168.1.5, fd00::1 no app pods 10.42.0.0/16 photos', groupRows.map((row) => `${row.name} ${row.addresses} ${row.apps}`).join(' '))
  }

  async testAGroupWithoutRulesAllowsNoAddress() {
    const { groupRows } = await this.page(undefined, { ...AppServiceTest.REPORT, groups: [{ name: 'new', rules: [], apps: [] }] })
    Assert.equals('no address', groupRows[0].addresses)
  }

  async testShowsTheGroupsOfAnApp() {
    const { rows } = await this.page()
    Assert.equals('Security groups: pods ', `${rows[0].groups} ${rows[0].refused}`)
  }

  async testAnAppWithoutAGroupIsRefused() {
    const { rows } = await this.page(undefined, { ...AppServiceTest.REPORT, apps: [{ ...AppServiceTest.PHOTOS, groups: [] }] })
    Assert.equals(true, rows[0].groups.includes('every request is refused'))
  }

  async testShowsTheRefusedAddress() {
    const refused = { address: '10.1.2.3', at: 1 }
    const { rows } = await this.page(undefined, { ...AppServiceTest.REPORT, apps: [{ ...AppServiceTest.PHOTOS, refused }] })
    Assert.equals(true, rows[0].refused.startsWith('Refused the address 10.1.2.3 at '))
  }

  async testPicksAndDropsGroups() {
    const page = await this.asked('groups')
    const before = page.choices.map((choice) => choice.picked).join()
    page.pick(null, 'nas')
    page.pick(null, 'pods')
    Assert.equals('false,true true,false', `${before} ${page.choices.map((choice) => choice.picked).join()}`)
  }

  async testSavesTheGroupsOfAnApp() {
    const page = await this.asked('groups')
    page.pick(null, 'nas')
    await page.saveGroups(null)
    Assert.equals('groups ["photos",{"groups":["pods","nas"]}] The security groups of photos are saved.', `${this.calls.join()} ${page.saved}`)
  }

  async testChangesAGroup() {
    const page = await this.page()
    page.askGroup(null, 'saveGroup', 'nas')
    const before = page.group.addresses
    page.typeGroup({ target: { value: ' 10.0.0.1\n10.1.0.0/16, ' } }, 'addresses')
    await page.saveGroup(null)
    Assert.equals('192.168.1.5\nfd00::1 saveGroup ["nas",{"rules":[{"from":"10.0.0.1"},{"from":"10.1.0.0/16"}]}] The security group nas is saved. ', `${before} ${this.calls.join()} ${page.groupSaved} ${page.saved}`)
  }

  async testANewGroupStartsEmpty() {
    const page = await this.page()
    page.askGroup(null, 'saveGroup', '')
    Assert.equals('saveGroup  ', `${page.question} ${page.group.name} ${page.group.addresses}`)
  }

  async testRemovesAGroup() {
    const page = await this.page()
    page.askGroup(null, 'removeGroup', 'nas')
    await page.removeGroup(null)
    Assert.equals('removeGroup ["nas"] 0 The security group nas is removed.', `${this.calls.join()} ${page.groupRows.length} ${page.groupSaved}`)
  }

  async testARefusedGroupShowsTheReason() {
    const page = await this.page(AppServiceTest.refusal)
    page.askGroup(null, 'removeGroup', 'pods')
    await page.removeGroup(null)
    Assert.equals('removeGroup  ', `${page.question} ${page.groupSaved} ${page.saved}`)
    Assert.equals(true, page.notice !== '')
  }
}
