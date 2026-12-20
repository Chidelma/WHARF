@Service
export default class RecentService {
  static _PANEL = /** @type {'recent'} */ ('recent')
  static _SLASH = '/'
  static _SECOND_MS = 1000

  /** @type {ServerClient} */
  @Needs
  serverClient
  /** @type {ApplicationEventPublisher} */
  @Needs
  applicationEventPublisher
  showing = false
  loading = false
  /** @type {RecentRow[]} */
  rows = []

  /** @param {Event | null} event */
  async open(event) {
    /** @type {PanelOpened} */
    const opened = { panel: RecentService._PANEL }
    this.applicationEventPublisher.publishEvent(opened, false)
    this.loading = true
    this.rows = this.#rowsOf(await this.serverClient.getRecent())
    this.loading = false
  }

  /** @param {Event | null} event */
  close(event) {
    this.showing = false
  }

  /** @param {PanelOpened} opened */
  @OnEvent
  panelOpened(opened) {
    this.showing = opened.panel === RecentService._PANEL
  }

  /**
   * @param {RecentFile[] | void} files
   * @returns {RecentRow[]}
   */
  #rowsOf(files) {
    return (files || []).map(RecentService._rowOf)
  }

  /**
   * @param {RecentFile} file
   * @returns {RecentRow}
   */
  static _rowOf(file) {
    const folders = file.folder.split(RecentService._SLASH).filter(Boolean)
    return {
      id: [file.drive, ...folders, file.item.name].join(RecentService._SLASH),
      drive: file.drive,
      place: file.place,
      folder: file.folder,
      name: file.item.name,
      whereText: [file.place, ...folders].join(' › '),
      changedText: new Date(Number(file.item.modified_seconds) * RecentService._SECOND_MS).toLocaleString(),
    }
  }
}
