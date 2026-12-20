@Test(ViewTestSetup, {"partition":"tests"})
export default class ViewServiceTest {
  /** @type {ApplicationEventPublisher} */
  @Fake
  applicationEventPublisher
  /** @type {DocumentTitle} */
  @Fake
  documentTitle
  /** @type {ServerClient} */
  @Fake
  serverClient
  /** @type {ViewChoice[]} */
  choices = []

  view() {
    this.choices = []
    this.documentTitle = { set: () => true }
    this.serverClient = { getHealth: async () => undefined }
    this.applicationEventPublisher = { publishEvent: (name, choice) => this.choices.push(choice) }
    return this.construct(ViewService)
  }

  async testStartsInDetails() {
    Assert.equals('details', this.view().mode)
  }

  async testModeIsSent() {
    const view = this.view()
    view.showMode(null, 'tiles')
    Assert.equals('tiles', this.choices[0].mode)
  }

  async testTilesUseTheGrid() {
    const view = this.view()
    view.showMode(null, 'tiles')
    Assert.equals(true, view.isGrid)
  }

  async testTheMenuButtonShowsTheIconOfTheView() {
    const view = this.view()
    view.showMode(null, 'gallery')
    Assert.equals(view.icons.gallery, view.icon)
  }

  async testColumnsDoNotUseTheGrid() {
    const view = this.view()
    view.showMode(null, 'columns')
    Assert.equals(false, view.isGrid)
  }

  async testIconSizeSetsIcons() {
    const view = this.view()
    view.showIcons(null, 'huge')
    Assert.equals('icons huge', `${view.mode} ${view.iconSize}`)
  }

  async testSameSortKeyFlipsDirection() {
    const view = this.view()
    view.sortBy(null, 'name')
    Assert.equals(false, view.sortUp)
  }

  async testNewSortKeyStartsUp() {
    const view = this.view()
    view.sortBy(null, 'name')
    view.sortBy(null, 'size')
    Assert.equals(true, view.sortUp)
  }

  async testSortStateMarksTheKey() {
    const view = this.view()
    view.sortBy(null, 'size')
    Assert.equals('ascending none', `${view.sortState.size} ${view.sortState.name}`)
  }

  async testMenuSortKeepsDirection() {
    const view = this.view()
    view.sortDirection(null, false)
    view.chooseSort(null, 'kind')
    Assert.equals('kind false', `${this.choices[1].sortKey} ${this.choices[1].sortUp}`)
  }

  async testGroupIsSent() {
    const view = this.view()
    view.groupBy(null, 'kind')
    Assert.equals('kind', this.choices[0].groupKey)
  }

  async testHiddenItemsToggle() {
    const view = this.view()
    view.toggleHidden(null)
    Assert.equals(true, this.choices[0].showHidden)
  }

  async testPaneToggles() {
    const view = this.view()
    view.togglePane(null)
    Assert.equals(false, view.showPane)
  }

  async testMenuOpens() {
    const view = this.view()
    view.toggleMenu(null, 'sort')
    Assert.equals('sort', view.menu)
  }

  async testMenuClosesOnSecondClick() {
    const view = this.view()
    view.toggleMenu(null, 'sort')
    view.toggleMenu(null, 'sort')
    Assert.equals('', view.menu)
  }

  async testClosingAnotherMenuKeepsThisOne() {
    const view = this.view()
    view.toggleMenu(null, 'sort')
    view.closeMenu(null, 'view')
    Assert.equals('sort', view.menu)
  }

  async testChoosingClosesTheMenu() {
    const view = this.view()
    view.toggleMenu(null, 'view')
    view.showMode(null, 'list')
    Assert.equals('', view.menu)
  }

  box(key, width) {
    return { dataset: { widthKey: key }, getBoundingClientRect: () => ({ width }) }
  }

  handleIn(boxes, index, group) {
    const row = { dataset: { widthGroup: group }, querySelectorAll: () => boxes }
    boxes[index].parentElement = row
    return { parentElement: boxes[index], setPointerCapture: () => {} }
  }

  table() {
    return [this.box('name', 300), this.box('modified', 160), this.box('kind', 120), this.box('size', 80)]
  }

  pointer(target, x) {
    return { target, clientX: x, pointerId: 1 }
  }

  dragged(from, to) {
    const view = this.view()
    const handle = this.handleIn(this.table(), 0, 'details')
    view.grab(this.pointer(handle, from), 'name')
    view.drag(this.pointer(handle, to))
    return view
  }

  async testColumnsHaveNoWidthAtFirst() {
    Assert.equals(0, Object.keys(this.view().widths).length)
  }

  async testDraggingWidensTheColumn() {
    Assert.equals(350, this.dragged(100, 150).widths.name)
  }

  async testDraggingLeftNarrowsTheColumn() {
    Assert.equals(260, this.dragged(100, 60).widths.name)
  }

  async testDraggingKeepsTheOtherColumns() {
    Assert.equals(160, this.dragged(100, 150).widths.modified)
  }

  async testTheTableIsAsWideAsItsColumns() {
    Assert.equals(710, this.dragged(100, 150).widths.details)
  }

  async testTheWidthIsWrittenAsAStyle() {
    Assert.equals('width: 350px', this.dragged(100, 150).widthStyles.name)
  }

  async testAColumnIsNeverNarrowerThanTheLeast() {
    Assert.equals(48, this.dragged(500, 0).widths.name)
  }

  async testAColumnIsNeverWiderThanTheMost() {
    Assert.equals(1200, this.dragged(0, 5000).widths.name)
  }

  async testMovingWithoutAGrabChangesNothing() {
    const view = this.view()
    view.drag(this.pointer(null, 300))
    Assert.equals(0, Object.keys(view.widths).length)
  }

  async testDroppingEndsTheDrag() {
    const view = this.dragged(100, 150)
    view.drop(this.pointer(null, 150))
    view.drag(this.pointer(null, 400))
    Assert.equals(350, view.widths.name)
  }

  async testTheRightArrowWidensByAStep() {
    const view = this.view()
    view.nudge({ target: this.handleIn(this.table(), 1, 'details') }, 'modified', 1)
    Assert.equals(176, view.widths.modified)
  }

  async testTheLeftArrowNarrowsByAStep() {
    const view = this.view()
    view.nudge({ target: this.handleIn(this.table(), 2, 'details') }, 'kind', -1)
    Assert.equals(104, view.widths.kind)
  }

  async testFocusKeepsTheMeasuredWidth() {
    const view = this.view()
    view.nudge({ target: this.handleIn(this.table(), 3, 'details') }, 'size', 0)
    Assert.equals(80, view.widths.size)
  }

  async testDoubleClickGivesTheRowItsFirstWidths() {
    const view = this.dragged(100, 150)
    view.resetWidths({ target: this.handleIn(this.table(), 0, 'details') }, 'name')
    Assert.equals(0, Object.keys(view.widths).length)
  }

  async testDoubleClickKeepsOtherWidths() {
    const view = this.view()
    view.nudge({ target: this.handleIn([this.box('sidebar', 240)], 0, undefined) }, 'sidebar', 1)
    view.grab(this.pointer(this.handleIn(this.table(), 0, 'details'), 0), 'name')
    view.resetWidths({ target: this.handleIn(this.table(), 0, 'details') }, 'name')
    Assert.equals(256, view.widths.sidebar)
  }

  async testTheSidebarCanBeResized() {
    const view = this.view()
    const handle = this.handleIn([this.box('sidebar', 240)], 0, undefined)
    view.grab(this.pointer(handle, 240), 'sidebar')
    view.drag(this.pointer(handle, 320))
    Assert.equals(320, view.widths.sidebar)
  }

  async testTheColumnViewColumnsShareOneWidth() {
    const view = this.view()
    const boxes = [this.box('columns', 240), this.box('columns', 240)]
    const handle = this.handleIn(boxes, 1, undefined)
    view.grab(this.pointer(handle, 0), 'columns')
    view.drag(this.pointer(handle, 60))
    Assert.equals('width: 300px', view.widthStyles.columns)
  }

  async testQuickArrowPressesAddUp() {
    const view = this.view()
    view.nudge({ target: this.handleIn(this.table(), 0, 'details') }, 'name', 1)
    view.nudge({ target: this.handleIn(this.table(), 0, 'details') }, 'name', 1)
    Assert.equals(332, view.widths.name)
  }

  async started(report) {
    this.titles = []
    this.applicationEventPublisher = { publishEvent: () => undefined }
    this.documentTitle = { set: (title) => this.titles.push(title) }
    this.serverClient = { getHealth: async () => report }
    const view = this.construct(ViewService)
    await view.initialize()
    return view
  }

  async testInitializeNamesTheDocument() {
    await this.started(undefined)
    Assert.equals('Sluice', this.titles.join())
  }

  async testShowsTheServerVersion() {
    Assert.equals('Server 26.51.07', (await this.started({ status: 'ok', version: '26.51.07' })).serverText)
  }

  async testSaysWhenTheServerIsNotReachable() {
    Assert.equals('Server not reachable', (await this.started(undefined)).serverText)
  }

  async testPlacesShowFirst() {
    Assert.equals(true, this.view().showPlaces)
  }

  async testShowingAFolderHidesThePlaces() {
    const view = this.view()
    view.placeShown({ place: { drive: 'd1', driveName: 'Backup', path: '' }, back: [], forward: [] })
    Assert.equals(false, view.showPlaces)
  }

  async testPlacesButtonBringsThePlacesBack() {
    const view = this.view()
    view.placeShown({ place: { drive: 'd1', driveName: 'Backup', path: '' }, back: [], forward: [] })
    view.openPlaces(null)
    Assert.equals(true, view.showPlaces)
  }

  async testOpeningAPanelShowsTheFolderPane() {
    const view = this.view()
    view.panelOpened({ panel: 'recent' })
    Assert.equals(false, view.showPlaces)
  }

  async testShareHelpShowsTheFolderPane() {
    const view = this.view()
    view.shareHelp({ id: 'b2' })
    Assert.equals(false, view.showPlaces)
  }

  async testSidebarShowsFirst() {
    Assert.equals(true, this.view().sidebarOpen)
  }

  async testSidebarButtonHidesTheSidebar() {
    const view = this.view()
    view.toggleSidebar(null)
    Assert.equals(false, view.sidebarOpen)
  }

  async testSidebarButtonShowsItAgain() {
    const view = this.view()
    view.toggleSidebar(null)
    view.toggleSidebar(null)
    Assert.equals(true, view.sidebarOpen)
  }
}
