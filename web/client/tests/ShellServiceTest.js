@Test(ShellTestSetup, {"partition":"tests"})
export default class ShellServiceTest {
  /** @type {DocumentTitle} */
  @Fake
  documentTitle
  /** @type {ServerClient} */
  @Fake
  serverClient

  async started(report) {
    this.titles = []
    this.documentTitle = { set: (title) => this.titles.push(title) }
    this.serverClient = { getHealth: async () => report }
    const shell = this.construct(ShellService)
    await shell.initialize()
    return shell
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

  shell() {
    this.documentTitle = { set: () => true }
    this.serverClient = { getHealth: async () => undefined }
    return this.construct(ShellService)
  }

  async testPlacesShowFirst() {
    Assert.equals(true, this.shell().showPlaces)
  }

  async testShowingAFolderHidesThePlaces() {
    const shell = this.shell()
    shell.placeShown({ place: { drive: 'd1', driveName: 'Backup', path: '' }, back: [], forward: [] })
    Assert.equals(false, shell.showPlaces)
  }

  async testPlacesButtonBringsThePlacesBack() {
    const shell = this.shell()
    shell.placeShown({ place: { drive: 'd1', driveName: 'Backup', path: '' }, back: [], forward: [] })
    shell.openPlaces(null)
    Assert.equals(true, shell.showPlaces)
  }

  async testOpeningAPanelShowsTheFolderPane() {
    const shell = this.shell()
    shell.panelOpened({ panel: 'recent' })
    Assert.equals(false, shell.showPlaces)
  }

  async testShareHelpShowsTheFolderPane() {
    const shell = this.shell()
    shell.shareHelp({ id: 'b2' })
    Assert.equals(false, shell.showPlaces)
  }

  async testSidebarShowsFirst() {
    Assert.equals(true, this.shell().sidebarOpen)
  }

  async testSidebarButtonHidesTheSidebar() {
    const shell = this.shell()
    shell.toggleSidebar(null)
    Assert.equals(false, shell.sidebarOpen)
  }

  async testSidebarButtonShowsItAgain() {
    const shell = this.shell()
    shell.toggleSidebar(null)
    shell.toggleSidebar(null)
    Assert.equals(true, shell.sidebarOpen)
  }
}
