@Test(RecentTestSetup, {"partition":"tests"})
export default class RecentServiceTest {
  static FILE = { drive: 'vault-shared', place: 'Shared', folder: 'Trip/Photos', item: { name: 'sea.png', kind: 'file', size_bytes: 3, modified_seconds: 1000, hidden: false, opens: false } }

  /** @type {ServerClient} */
  @Fake
  serverClient
  /** @type {ApplicationEventPublisher} */
  @Fake
  applicationEventPublisher
  published = []

  async opened(files) {
    this.published = []
    this.serverClient = { getRecent: async () => files }
    this.applicationEventPublisher = { publishEvent: (name, event) => this.published.push({ name, event }) }
    const recent = this.construct(RecentService)
    await recent.open(null)
    return recent
  }

  async testShowsWhereAFileIs() {
    const { rows } = await this.opened([RecentServiceTest.FILE])
    Assert.equals('sea.png in Shared › Trip › Photos', `${rows[0].name} in ${rows[0].whereText}`)
  }

  async testNoAnswerShowsNoFiles() {
    const recent = await this.opened(undefined)
    Assert.equals('0 false', `${recent.rows.length} ${recent.loading}`)
  }

  async testOpeningTellsTheOtherPanels() {
    await this.opened([])
    Assert.equals('[{"name":"PanelOpened","event":{"panel":"recent"}}]', JSON.stringify(this.published))
  }

  async testTheTrashTakesItsPlace() {
    const recent = await this.opened([])
    recent.panelOpened({ panel: 'recent' })
    recent.panelOpened({ panel: 'trash' })
    Assert.equals(false, recent.showing)
  }

  async testItCloses() {
    const recent = await this.opened([])
    recent.panelOpened({ panel: 'recent' })
    recent.close(null)
    Assert.equals(false, recent.showing)
  }
}
