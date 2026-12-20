@Service
export default class ShellService {
  static _OFFLINE_TEXT = 'Server not reachable'

  /** @type {ServerClient} */
  @Needs
  serverClient
  /** @type {DocumentTitle} */
  @Needs
  documentTitle
  showPlaces = true
  sidebarOpen = true
  serverText = ''

  @OnStart
  async initialize() {
    this.documentTitle.set("Sluice")
    this.serverText = this._versionOf(await this.serverClient.getHealth())
  }

  /** @param {PlaceShown} shown */
  @OnEvent
  placeShown(shown) {
    this.showPlaces = false
  }

  /** @param {ShareHelp} help */
  @OnEvent
  shareHelp(help) {
    this.showPlaces = false
  }

  /** @param {PanelOpened} opened */
  @OnEvent
  panelOpened(opened) {
    this.showPlaces = false
  }

  /** @param {Event | null} event */
  openPlaces(event) {
    this.showPlaces = true
  }

  /** @param {Event | null} event */
  toggleSidebar(event) {
    this.sidebarOpen = !this.sidebarOpen
  }

  /**
   * @param {HealthReport | void} report
   * @returns {string}
   */
  _versionOf(report) {
    return report ? `Server ${report.version}` : ShellService._OFFLINE_TEXT
  }
}
