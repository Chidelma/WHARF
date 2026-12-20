@Test(ShellTestSetup, {"partition":"tests"})
export default class ShellServiceTest {
  /** @type {DocumentTitle} */
  @Fake
  documentTitle

  async testInitializeNamesTheDocument() {
    let title = ''
    this.documentTitle = { set: (value) => { title = value } }
    this.construct(ShellService).initialize()
    Assert.equals("Sluice", title)
  }

  shell() {
    this.documentTitle = { set: () => true }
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
