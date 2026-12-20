@Test(SearchTestSetup, {"partition":"tests"})
export default class SearchServiceTest {
  /** @type {SearchClient} */
  @Fake
  searchClient
  /** @type {ApplicationEventPublisher} */
  @Fake
  applicationEventPublisher
  /** @type {ServerClient} */
  @Fake
  serverClient
  /** @type {SearchRequest[]} */
  requests = []
  published = []
  asked = []

  static PLACE = { drive: 'd1', path: 'Photos/Trips' }
  static PHOTO = { name: 'beach.jpg', kind: 'file', size_bytes: 2048, modified_seconds: 0, hidden: false }
  static SECRET = { name: '.beach', kind: 'file', size_bytes: 1, modified_seconds: 0, hidden: true }

  service() {
    this.requests = []
    this.searchClient = { found: () => {} }
    this.serverClient = { getRecent: async () => [] }
    this.applicationEventPublisher = { publishEvent: (name, model) => this.requests.push(model) }
    const search = this.construct(SearchService)
    search.folderWatched(SearchServiceTest.PLACE)
    return search
  }

  /**
   * @param {string} text
   * @returns {Event}
   */
  static typing(text) {
    return /** @type {Event} */ (/** @type {unknown} */ ({ target: { value: text } }))
  }

  /**
   * @param {Partial<SearchHit>} fields
   * @returns {SearchHit}
   */
  static hit(fields) {
    return { query: 'beach', folder: 'Photos/Trips', item: SearchServiceTest.PHOTO, scanned: 10, done: false, truncated: false, ...fields }
  }

  async testTypingStartsASearch() {
    const search = this.service()
    search.typed(SearchServiceTest.typing('beach'))
    Assert.equals('d1 Photos/Trips beach', `${this.requests[0].drive} ${this.requests[0].path} ${this.requests[0].query}`)
    Assert.equals(true, search.active)
  }

  async testSpacesAroundWordsAreDropped() {
    const search = this.service()
    search.typed(SearchServiceTest.typing('  beach '))
    Assert.equals('beach', this.requests[0].query)
  }

  async testEmptyTextEndsTheSearch() {
    const search = this.service()
    search.typed(SearchServiceTest.typing('beach'))
    search.typed(SearchServiceTest.typing(''))
    Assert.equals(false, search.active)
    Assert.equals('', this.requests[1].query)
  }

  async testWholeDriveSearchStartsAtTheTop() {
    const search = this.service()
    search.typed(SearchServiceTest.typing('beach'))
    search.chooseScope(null, 'drive')
    Assert.equals('', this.requests[1].path)
  }

  async testScopeNamesTheOpenFolder() {
    Assert.equals('"Trips"', this.service().folderText)
  }

  async testScopeAtTheTopSaysThisDrive() {
    const search = this.service()
    search.folderWatched({ drive: 'd1', path: '' })
    Assert.equals('this drive', search.folderText)
  }

  async testKindFilterSendsExtensions() {
    const search = this.service()
    search.typed(SearchServiceTest.typing('beach'))
    search.chooseKind(SearchServiceTest.typing('image'))
    Assert.equals('file', this.requests[1].kind)
    Assert.equals(true, this.requests[1].extensions.split(',').includes('jpg'))
  }

  async testFolderKindSendsNoExtensions() {
    const search = this.service()
    search.chooseKind(SearchServiceTest.typing('folder'))
    Assert.equals('folder', this.requests[0].kind)
    Assert.equals('', this.requests[0].extensions)
  }

  async testDateFilterSendsAStartTime() {
    const search = this.service()
    search.chooseDate(SearchServiceTest.typing('week'))
    const weekAgo = Math.floor(Date.now() / 1000) - 7 * 86400
    Assert.equals(true, Math.abs(this.requests[0].after - weekAgo) < 5)
  }

  async testAnyDateSendsNoStartTime() {
    const search = this.service()
    search.typed(SearchServiceTest.typing('beach'))
    Assert.equals(0, this.requests[0].after)
  }

  async testSizeFilterSendsLimits() {
    const search = this.service()
    search.chooseSize(SearchServiceTest.typing('medium'))
    Assert.equals('1048576 104857600', `${this.requests[0].min_bytes} ${this.requests[0].max_bytes}`)
  }

  async testHitsBecomeRows() {
    const search = this.service()
    search.typed(SearchServiceTest.typing('beach'))
    search.found(SearchServiceTest.hit({}))
    Assert.equals('beach.jpg', search.results[0].row.name)
    Assert.equals('Photos/Trips', search.results[0].where)
  }

  async testRowsLinkToTheirDrive() {
    const search = this.service()
    search.typed(SearchServiceTest.typing('beach'))
    search.found(SearchServiceTest.hit({}))
    Assert.equals('/api/drives/d1/file?path=Photos%2FTrips%2Fbeach.jpg', search.results[0].row.fileUrl)
  }

  async testTopFolderHitSaysSo() {
    const search = this.service()
    search.typed(SearchServiceTest.typing('beach'))
    search.found(SearchServiceTest.hit({ folder: '' }))
    Assert.equals('Top of the drive', search.results[0].where)
  }

  async testOldSearchHitsAreDropped() {
    const search = this.service()
    search.typed(SearchServiceTest.typing('beach'))
    search.found(SearchServiceTest.hit({ query: 'bea' }))
    Assert.equals(0, search.results.length)
  }

  async testProgressShowsWhileSearching() {
    const search = this.service()
    search.typed(SearchServiceTest.typing('beach'))
    search.found(SearchServiceTest.hit({ item: null, scanned: 4210 }))
    Assert.equals(true, search.searching)
    Assert.equals(`Searching... 0 items found in ${(4210).toLocaleString()} items`, search.summary)
  }

  async testDoneSaysHowManyWereFound() {
    const search = this.service()
    search.typed(SearchServiceTest.typing('beach'))
    search.found(SearchServiceTest.hit({}))
    search.found(SearchServiceTest.hit({ item: null, done: true }))
    Assert.equals(false, search.searching)
    Assert.equals('1 item found', search.summary)
  }

  async testCutSearchSaysSo() {
    const search = this.service()
    search.typed(SearchServiceTest.typing('beach'))
    search.found(SearchServiceTest.hit({ item: null, done: true, truncated: true }))
    Assert.equals('0 items found. The search stopped early: add words or filters to find more.', search.summary)
  }

  async testHiddenHitsStayHidden() {
    const search = this.service()
    search.typed(SearchServiceTest.typing('beach'))
    search.found(SearchServiceTest.hit({ item: SearchServiceTest.SECRET }))
    Assert.equals(0, search.results.length)
  }

  async testHiddenHitsShowWhenAsked() {
    const search = this.service()
    search.viewChosen({ mode: 'details', sortKey: 'name', sortUp: true, groupKey: 'none', showHidden: true })
    search.typed(SearchServiceTest.typing('beach'))
    search.found(SearchServiceTest.hit({ item: SearchServiceTest.SECRET }))
    Assert.equals(1, search.results.length)
  }

  async testOpeningAFolderEndsTheSearch() {
    const search = this.service()
    search.typed(SearchServiceTest.typing('beach'))
    search.folderWatched({ drive: 'd1', path: 'Photos' })
    Assert.equals(false, search.active)
    Assert.equals('', search.text)
  }

  async testClearEndsTheSearch() {
    const search = this.service()
    search.typed(SearchServiceTest.typing('beach'))
    search.clear(null)
    Assert.equals(false, search.active)
  }

  async testSearchBeforeAnyFolderHasNoDrive() {
    this.requests = []
    this.searchClient = { found: () => {} }
    this.serverClient = { getRecent: async () => [] }
    this.applicationEventPublisher = { publishEvent: (name, model) => this.requests.push(model) }
    const search = this.construct(SearchService)
    search.typed(SearchServiceTest.typing('beach'))
    Assert.equals('', this.requests[0].drive)
  }

  static RECENT = { drive: 'shared-a1', place: 'Shared', folder: 'Trip/Photos', item: { name: 'sea.png', kind: 'file', size_bytes: 3, modified_seconds: 1000, hidden: false, opens: false } }

  async opened(files) {
    this.published = []
    this.asked = []
    this.searchClient = { found: () => {} }
    this.serverClient = { getRecent: async (drive) => this.asked.push(drive) && files }
    this.applicationEventPublisher = { publishEvent: (name, event) => this.published.push({ name, event }) }
    const recent = this.construct(SearchService)
    await recent.openRecent(null, 'a1')
    return recent
  }

  async testShowsWhereAFileIs() {
    const { recentRows } = await this.opened([SearchServiceTest.RECENT])
    Assert.equals('sea.png in Shared › Trip › Photos', `${recentRows[0].name} in ${recentRows[0].whereText}`)
  }

  async testAsksForTheChosenDrive() {
    await this.opened([])
    Assert.equals('a1', this.asked.join())
  }

  async testNoAnswerShowsNoFiles() {
    const recent = await this.opened(undefined)
    Assert.equals('0 false', `${recent.recentRows.length} ${recent.recentLoading}`)
  }

  async testOpeningTellsTheOtherPanels() {
    await this.opened([])
    Assert.equals('[{"name":"PanelOpened","event":{"panel":"recent"}}]', JSON.stringify(this.published))
  }

  async testTheTrashTakesItsPlace() {
    const recent = await this.opened([])
    recent.panelOpened({ panel: 'recent' })
    recent.panelOpened({ panel: 'trash' })
    Assert.equals(false, recent.showRecent)
  }

  async testItCloses() {
    const recent = await this.opened([])
    recent.panelOpened({ panel: 'recent' })
    recent.closeRecent(null)
    Assert.equals(false, recent.showRecent)
  }
}
