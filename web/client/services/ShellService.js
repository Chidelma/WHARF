@Service
export default class ShellService {
  /** @type {DocumentTitle} */
  @Needs
  documentTitle
  showPlaces = true
  sidebarOpen = true

  @OnStart
  initialize() {
    this.documentTitle.set("Sluice")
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
}
