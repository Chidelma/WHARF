@Test(SharingTestSetup, {"partition":"tests"})
export default class SharingServiceTest {
  static VIEW = { everyone: null, people: { Bea: 'edit' }, names: ['Bea', 'Cleo'], mixed: false }
  static MIXED = { everyone: null, people: {}, names: ['Bea', 'Cleo'], mixed: true }

  /** @type {ServerClient} */
  @Fake
  serverClient
  /** @type {ApplicationEventPublisher} */
  @Fake
  applicationEventPublisher
  calls = []
  published = []
  focused = []
  focusEvent = null

  /** @returns {object} */
  clickIn() {
    this.focused = []
    const element = (place) => ({ focus: () => this.focused.push(place) })
    return { view: { setTimeout: (work) => work(), document: { querySelector: element } } }
  }

  static refusal() {
    throw { status: 400, body: { message: 'there is no account with this name' } }
  }

  async opened(answer = () => SharingServiceTest.VIEW, paths = ['Docs/Trip'], name = 'Trip', look = SharingServiceTest.VIEW) {
    this.calls = []
    this.published = []
    this.serverClient = {
      lookSharing: async (...args) => this.calls.push(`look ${JSON.stringify(args)}`) && look,
      saveSharing: async (...args) => this.calls.push(`save ${JSON.stringify(args)}`) && answer(),
    }
    this.applicationEventPublisher = { publishEvent: (name, event) => this.published.push(`${name} ${event.path}`) }
    const sharing = this.construct(SharingService)
    await sharing.open(this.focusEvent, 'mine-a1', paths, name)
    return sharing
  }

  async openedOnMany(look = SharingServiceTest.VIEW) {
    return this.opened(() => SharingServiceTest.VIEW, ['Docs/a.txt', 'Docs/b.txt'], '2 items', look)
  }

  async testShowsWhoCanOpenTheItem() {
    const { name, everyone, people } = await this.opened()
    Assert.equals('Trip "" Bea edit, Cleo ', `${name} "${everyone}" ${people.map((row) => `${row.name} ${row.level}`).join(', ')}`)
  }

  async testAsksForTheRightItem() {
    await this.opened()
    Assert.equals('look ["mine-a1",{"paths":["Docs/Trip"]}]', this.calls.join())
  }

  async testSavesTheChosenRights() {
    const sharing = await this.opened()
    sharing.chooseEveryone({ target: { value: 'view' } })
    sharing.choosePerson({ target: { value: '' } }, 'Bea')
    sharing.choosePerson({ target: { value: 'edit' } }, 'Cleo')
    await sharing.save(null)
    Assert.equals('save ["mine-a1",{"paths":["Docs/Trip"],"everyone":"view","people":{"Cleo":"edit"}}]', this.calls[1])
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

  async testManyItemsAreLookedUpTogether() {
    await this.openedOnMany()
    Assert.equals('look ["mine-a1",{"paths":["Docs/a.txt","Docs/b.txt"]}]', this.calls.join())
  }

  async testManyItemsShowHowManyThereAre() {
    const sharing = await this.openedOnMany()
    Assert.equals('2 items', sharing.name)
  }

  async testManyItemsAreSavedTogether() {
    const sharing = await this.openedOnMany()
    sharing.chooseEveryone({ target: { value: 'view' } })
    await sharing.save(null)
    Assert.equals('save ["mine-a1",{"paths":["Docs/a.txt","Docs/b.txt"],"everyone":"view","people":{"Bea":"edit"}}]', this.calls[1])
  }

  async testItemsSharedInDifferentWaysAreMarked() {
    const sharing = await this.openedOnMany(SharingServiceTest.MIXED)
    Assert.equals('true ""', `${sharing.mixed} "${sharing.everyone}"`)
  }

  async testItemsSharedTheSameWayAreNotMarked() {
    const sharing = await this.openedOnMany()
    Assert.equals(false, sharing.mixed)
  }

  async testAfterSavingManyTheirFolderIsReadAgain() {
    const sharing = await this.openedOnMany()
    await sharing.save(null)
    Assert.equals('FolderChange Docs', this.published.join())
  }

  async testOpeningPutsFocusInTheDialog() {
    this.focusEvent = this.clickIn()
    await this.opened()
    this.focusEvent = null
    Assert.equals(true, this.focused[0].startsWith('.finder-dialog'))
  }

  async testCancelGivesFocusBackToTheChosenItems() {
    const sharing = await this.opened()
    sharing.close(this.clickIn())
    Assert.equals('.finder-browser [aria-selected="true"]', this.focused.join())
  }

  async testSavingGivesFocusBackToTheChosenItems() {
    const sharing = await this.opened()
    await sharing.save(this.clickIn())
    Assert.equals('.finder-browser [aria-selected="true"]', this.focused.join())
  }
}
