@Test(ItemMenuTestSetup, {"partition":"tests"})
export default class ItemMenuServiceTest {
  /** @type {ApplicationEventPublisher} */
  @Fake
  applicationEventPublisher
  /** @type {MenuTarget[]} */
  targets = []
  focused = ''

  static ROW = { name: 'notes.txt', path: 'Docs/notes.txt', folder: false, opens: false, downloadUrl: '/download' }

  menu() {
    this.targets = []
    this.applicationEventPublisher = { publishEvent: (name, target) => this.targets.push(target) }
    return this.construct(ItemMenuService)
  }

  page() {
    return {
      innerWidth: 1000,
      innerHeight: 800,
      setTimeout: (work) => work(),
      document: { querySelector: (place) => ({ focus: () => (this.focused = place) }) },
    }
  }

  click(x, y) {
    return { clientX: x, clientY: y, view: this.page(), target: null }
  }

  key() {
    const box = { left: 40, bottom: 120 }
    return { clientX: 0, clientY: 0, view: this.page(), target: { getBoundingClientRect: () => box } }
  }

  items() {
    const names = ['open', 'copy', 'trash']
    return names.map((name) => ({ name, focus: () => (this.focused = name) }))
  }

  arrow(items, index) {
    const menu = { querySelectorAll: () => items }
    const target = items[index]
    target.closest = () => menu
    return { target }
  }

  async testTheMenuKnowsThatAnArchiveOpens() {
    const menu = this.menu()
    menu.openOnItem(this.click(10, 10), { ...ItemMenuServiceTest.ROW, opens: true })
    Assert.equals('true false', `${menu.opens} ${menu.onFolderItem}`)
  }

  async testStartsClosed() {
    Assert.equals('', this.menu().kind)
  }

  async testItemMenuOpensAtTheClick() {
    const menu = this.menu()
    menu.openOnItem(this.click(100, 200), ItemMenuServiceTest.ROW)
    Assert.equals('item left: 100px; top: 200px', `${menu.kind} ${menu.place}`)
  }

  async testItemMenuKeepsThePath() {
    const menu = this.menu()
    menu.openOnItem(this.click(100, 200), ItemMenuServiceTest.ROW)
    Assert.equals('Docs/notes.txt', menu.itemPath)
  }

  async testItemMenuKeepsTheName() {
    const menu = this.menu()
    menu.openOnItem(this.click(100, 200), ItemMenuServiceTest.ROW)
    Assert.equals('notes.txt', menu.itemName)
  }

  async testItemMenuKeepsTheDownload() {
    const menu = this.menu()
    menu.openOnItem(this.click(100, 200), ItemMenuServiceTest.ROW)
    Assert.equals('/download', menu.downloadUrl)
  }

  async testItemMenuKnowsItIsOnAnItem() {
    const menu = this.menu()
    menu.openOnItem(this.click(100, 200), ItemMenuServiceTest.ROW)
    Assert.equals(true, menu.onItem)
  }

  async testAFileIsNotAFolderItem() {
    const menu = this.menu()
    menu.openOnItem(this.click(100, 200), ItemMenuServiceTest.ROW)
    Assert.equals(false, menu.onFolderItem)
  }

  async testAFolderIsAFolderItem() {
    const menu = this.menu()
    menu.openOnItem(this.click(100, 200), { ...ItemMenuServiceTest.ROW, folder: true })
    Assert.equals(true, menu.onFolderItem)
  }

  async testItemMenuChoosesTheItem() {
    const menu = this.menu()
    menu.openOnItem(this.click(100, 200), ItemMenuServiceTest.ROW)
    Assert.equals('notes.txt', this.targets[0].name)
  }

  async testFolderMenuHasNoRow() {
    const menu = this.menu()
    menu.openOnItem(this.click(100, 200), ItemMenuServiceTest.ROW)
    menu.openOnFolder(this.click(300, 300))
    Assert.equals('folder false false ', `${menu.kind} ${menu.onItem} ${menu.onFolderItem} ${menu.itemPath}`)
  }

  async testMenuStaysInsideTheRightAndBottomEdges() {
    const menu = this.menu()
    menu.openOnFolder(this.click(990, 790))
    Assert.equals('left: 752px; top: 362px', menu.place)
  }

  async testMenuStaysInsideTheLeftAndTopEdges() {
    const menu = this.menu()
    menu.openOnFolder(this.click(2, 0))
    Assert.equals('left: 8px; top: 8px', menu.place)
  }

  async testKeyboardMenuOpensUnderTheItem() {
    const menu = this.menu()
    menu.openOnFolder(this.key())
    Assert.equals('left: 40px; top: 120px', menu.place)
  }

  async testOpeningFocusesTheFirstItem() {
    this.menu().openOnFolder(this.click(100, 100))
    Assert.equals('.finder-context-item:not(:disabled)', this.focused)
  }

  async testCloseHidesTheMenu() {
    const menu = this.menu()
    menu.openOnFolder(this.click(100, 100))
    menu.close(null)
    Assert.equals('', menu.kind)
  }

  async testEscapeClosesTheMenu() {
    const menu = this.menu()
    menu.openOnFolder(this.click(100, 100))
    menu.dismiss(null)
    Assert.equals('', menu.kind)
  }

  async testEscapeGivesFocusBackToTheChosenItem() {
    const menu = this.menu()
    menu.openOnFolder(this.click(100, 100))
    menu.dismiss(null)
    Assert.equals('.finder-browser [aria-selected="true"]', this.focused)
  }

  async testDownMovesToTheNextItem() {
    const items = this.items()
    this.menu().next(this.arrow(items, 0))
    Assert.equals('copy', this.focused)
  }

  async testDownFromTheLastItemGoesToTheFirst() {
    const items = this.items()
    this.menu().next(this.arrow(items, 2))
    Assert.equals('open', this.focused)
  }

  async testUpFromTheFirstItemGoesToTheLast() {
    const items = this.items()
    this.menu().previous(this.arrow(items, 0))
    Assert.equals('trash', this.focused)
  }
}
