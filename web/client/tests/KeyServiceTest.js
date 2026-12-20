@Test(KeyTestSetup, {"partition":"tests"})
export default class KeyServiceTest {
  static ROBOT = { name: 'robot', scope: 'apps', made_at: 1 }
  static ADMIN = { name: 'admin', scope: 'everything', made_at: 1 }
  static FRESH = { name: 'robot', key: 'sluice_abc' }

  /** @type {KeyClient} */
  @Fake
  keyClient
  calls = []

  static refusal() {
    throw { status: 409, body: { message: 'this name is already used' } }
  }

  async page(answer, keys = [KeyServiceTest.ROBOT, KeyServiceTest.ADMIN]) {
    this.calls = []
    const call = (kind, usual) => async (...args) => {
      this.calls.push(`${kind} ${JSON.stringify(args)}`)
      return answer ? answer() : usual
    }
    this.keyClient = { list: async () => keys, add: call('add', KeyServiceTest.FRESH), remove: call('remove', []) }
    const page = this.construct(KeyService)
    await page.initialize()
    return page
  }

  async testShowsTheKeys() {
    const { rows, ready } = await this.page()
    Assert.equals('robot Apps and security groups only|admin Everything in Settings true', `${rows.map((row) => `${row.name} ${row.about.split(',')[0]}`).join('|')} ${ready}`)
  }

  async testAnEmptyAnswerShowsNoKeys() {
    const page = await this.page(undefined, null)
    Assert.equals(0, page.rows.length)
  }

  async testANewKeyIsForAppsFirst() {
    const page = await this.page()
    page.askNew(null)
    Assert.equals('true apps', `${page.adding} ${page.form.scope}`)
  }

  async testMakesAKeyAndShowsItOnce() {
    const page = await this.page()
    page.askNew(null)
    page.type({ target: { value: ' robot ' } }, 'name')
    page.type({ target: { value: 'everything' } }, 'scope')
    await page.add(null)
    Assert.equals('add [{"name":"robot","scope":"everything"}] sluice_abc false', `${this.calls.join()} ${page.fresh.key} ${page.adding}`)
    page.askNew(null)
    Assert.equals('', page.fresh.key)
  }

  async testARefusedKeyKeepsTheForm() {
    const page = await this.page(KeyServiceTest.refusal)
    page.askNew(null)
    page.type({ target: { value: 'robot' } }, 'name')
    await page.add(null)
    Assert.equals('true robot true', `${page.adding} ${page.form.name} ${page.notice !== ''}`)
  }

  async testRemovesAKey() {
    const page = await this.page()
    page.askRemove(null, 'robot')
    await page.remove(null)
    Assert.equals('remove ["robot"] 0  The key robot is removed and does not work any more.', `${this.calls.join()} ${page.rows.length} ${page.asked} ${page.saved}`)
  }

  async testCancelClosesTheQuestion() {
    const page = await this.page()
    page.askRemove(null, 'robot')
    page.cancel(null)
    Assert.equals('', page.asked)
  }
}
