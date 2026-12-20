@Test(SharingTestSetup, {"partition":"tests"})
export default class SharingServiceTest {
  static VIEW = { everyone: null, people: { Bea: 'edit' }, names: ['Bea', 'Cleo'] }
  static TRIP = { path: 'Docs/Trip', name: 'Trip' }

  /** @type {ServerClient} */
  @Fake
  serverClient
  /** @type {ApplicationEventPublisher} */
  @Fake
  applicationEventPublisher
  calls = []
  published = []

  static refusal() {
    throw { status: 400, body: { message: 'there is no account with this name' } }
  }

  async opened(answer = () => SharingServiceTest.VIEW) {
    this.calls = []
    this.published = []
    this.serverClient = {
      getSharing: async (...args) => this.calls.push(`get ${JSON.stringify(args)}`) && SharingServiceTest.VIEW,
      saveSharing: async (...args) => this.calls.push(`save ${JSON.stringify(args)}`) && answer(),
    }
    this.applicationEventPublisher = { publishEvent: (name, event) => this.published.push(`${name} ${event.path}`) }
    const sharing = this.construct(SharingService)
    await sharing.open(null, 'mine-a1', SharingServiceTest.TRIP)
    return sharing
  }

  async testShowsWhoCanOpenTheItem() {
    const { name, everyone, people } = await this.opened()
    Assert.equals('Trip "" Bea edit, Cleo ', `${name} "${everyone}" ${people.map((row) => `${row.name} ${row.level}`).join(', ')}`)
  }

  async testAsksForTheRightItem() {
    await this.opened()
    Assert.equals('get ["mine-a1","Docs/Trip"]', this.calls.join())
  }

  async testSavesTheChosenRights() {
    const sharing = await this.opened()
    sharing.chooseEveryone({ target: { value: 'view' } })
    sharing.choosePerson({ target: { value: '' } }, 'Bea')
    sharing.choosePerson({ target: { value: 'edit' } }, 'Cleo')
    await sharing.save(null)
    Assert.equals('save ["mine-a1",{"path":"Docs/Trip","everyone":"view","people":{"Cleo":"edit"}}]', this.calls[1])
  }

  async testNoRightForEveryoneIsSentAsNothing() {
    const sharing = await this.opened()
    await sharing.save(null)
    Assert.equals(true, this.calls[1].includes('"everyone":null'))
  }

  async testAfterSavingTheFolderIsReadAgain() {
    const sharing = await this.opened()
    await sharing.save(null)
    Assert.equals('FolderChange Docs false', `${this.published.join()} ${sharing.showing}`)
  }

  async testARefusedChangeKeepsTheWindowOpen() {
    const sharing = await this.opened(SharingServiceTest.refusal)
    await sharing.save(null)
    Assert.equals('true There is no account with this name.', `${sharing.showing} ${sharing.notice}`)
  }

  async testCancelSavesNothing() {
    const sharing = await this.opened()
    sharing.close(null)
    Assert.equals('false 1', `${sharing.showing} ${this.calls.length}`)
  }
}
