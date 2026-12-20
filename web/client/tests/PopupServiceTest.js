@Test(PopupTestSetup, {"partition":"tests"})
export default class PopupServiceTest {
  /** @type {ApplicationEventPublisher} */
  @Fake
  applicationEventPublisher
  /** @type {MenuTarget[]} */
  targets = []
  focused = ''

  static ROW = { name: 'notes.txt', path: 'Docs/notes.txt', folder: false, opens: false, downloadUrl: '/download', canVersion: false }

  menu() {
    this.targets = []
    this.applicationEventPublisher = { publishEvent: (name, target) => this.targets.push(target) }
    return this.construct(PopupService)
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
    menu.openOnItem(this.click(10, 10), { ...PopupServiceTest.ROW, opens: true })
    Assert.equals('true false', `${menu.opens} ${menu.onFolderItem}`)
  }

  async testTheMenuKnowsThatANewVersionIsAllowed() {
    const menu = this.menu()
    menu.openOnItem(this.click(10, 10), { ...PopupServiceTest.ROW, canVersion: true })
    Assert.equals(true, menu.canVersion)
  }

  async testStartsClosed() {
    Assert.equals('', this.menu().kind)
  }

  async testPopupOpensAtTheClick() {
    const menu = this.menu()
    menu.openOnItem(this.click(100, 200), PopupServiceTest.ROW)
    Assert.equals('item left: 100px; top: 200px', `${menu.kind} ${menu.place}`)
  }

  async testPopupKeepsThePath() {
    const menu = this.menu()
    menu.openOnItem(this.click(100, 200), PopupServiceTest.ROW)
    Assert.equals('Docs/notes.txt', menu.itemPath)
  }

  async testPopupKeepsTheName() {
    const menu = this.menu()
    menu.openOnItem(this.click(100, 200), PopupServiceTest.ROW)
    Assert.equals('notes.txt', menu.itemName)
  }

  async testPopupKeepsTheDownload() {
    const menu = this.menu()
    menu.openOnItem(this.click(100, 200), PopupServiceTest.ROW)
    Assert.equals('/download', menu.downloadUrl)
  }

  async testPopupKnowsItIsOnAnItem() {
    const menu = this.menu()
    menu.openOnItem(this.click(100, 200), PopupServiceTest.ROW)
    Assert.equals(true, menu.onItem)
  }

  async testAFileIsNotAFolderItem() {
    const menu = this.menu()
    menu.openOnItem(this.click(100, 200), PopupServiceTest.ROW)
    Assert.equals(false, menu.onFolderItem)
  }

  async testAFolderIsAFolderItem() {
    const menu = this.menu()
    menu.openOnItem(this.click(100, 200), { ...PopupServiceTest.ROW, folder: true })
    Assert.equals(true, menu.onFolderItem)
  }

  async testPopupChoosesTheItem() {
    const menu = this.menu()
    menu.openOnItem(this.click(100, 200), PopupServiceTest.ROW)
    Assert.equals('notes.txt', this.targets[0].name)
  }

  async testFolderMenuHasNoRow() {
    const menu = this.menu()
    menu.openOnItem(this.click(100, 200), PopupServiceTest.ROW)
    menu.openOnFolder(this.click(300, 300))
    Assert.equals('folder false false ', `${menu.kind} ${menu.onItem} ${menu.onFolderItem} ${menu.itemPath}`)
  }

  async testMenuStaysInsideTheRightAndBottomEdges() {
    const menu = this.menu()
    menu.openOnFolder(this.click(990, 790))
    Assert.equals('left: 752px; top: 318px', menu.place)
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

  static MIDDLE = { left: 500, right: 540, width: 40, top: 100, bottom: 140 }
  static LEFT = { left: 10, right: 50, width: 40, top: 100, bottom: 140 }
  static CORNER = { left: 950, right: 990, width: 40, top: 750, bottom: 790 }

  icon({ label = 'Copy', text = '', box = PopupServiceTest.MIDDLE, keyboard = true } = {}) {
    const icon = {
      innerText: text,
      ownerDocument: { documentElement: { clientWidth: 1000, clientHeight: 800 } },
      closest: () => icon,
      matches: () => keyboard,
      getAttribute: () => label,
      getBoundingClientRect: () => box,
    }
    return icon
  }

  pointed(target, pointerType = 'mouse') {
    const service = this.menu()
    service.point({ target, pointerType })
    return service
  }

  testAnIconShowsItsName() {
    Assert.equals('Copy', this.pointed(this.icon()).hint.text)
  }

  testTheHintIsBelowTheMiddleOfTheIcon() {
    const { side, edge, style } = this.pointed(this.icon()).hint
    Assert.equals('middle below left: 520px; top: 146px', `${side} ${edge} ${style}`)
  }

  testAnIconAtTheLeftKeepsTheHintOnThePage() {
    const { side, style } = this.pointed(this.icon({ box: PopupServiceTest.LEFT })).hint
    Assert.equals('start left: 10px; top: 146px', `${side} ${style}`)
  }

  testAnIconInTheCornerShowsTheHintAbove() {
    const { side, edge, style } = this.pointed(this.icon({ box: PopupServiceTest.CORNER })).hint
    Assert.equals('end above left: 990px; top: 744px', `${side} ${edge} ${style}`)
  }

  testAButtonThatShowsItsNameHasNoHint() {
    Assert.equals(null, this.pointed(this.icon({ text: 'Copy' })).hint)
  }

  testOtherPartsOfThePageHaveNoHint() {
    Assert.equals(null, this.pointed({ closest: () => null }).hint)
  }

  testAFingerShowsNoHint() {
    Assert.equals(null, this.pointed(this.icon(), 'touch').hint)
  }

  testTheKeyboardShowsTheName() {
    const service = this.menu()
    service.focus({ target: this.icon({ label: 'Paste' }) })
    Assert.equals('Paste', service.hint.text)
  }

  testAClickDoesNotKeepTheHint() {
    const service = this.pointed(this.icon())
    service.focus({ target: this.icon({ keyboard: false }) })
    Assert.equals(null, service.hint)
  }

  testLeavingThePageHidesTheHint() {
    const service = this.pointed(this.icon())
    service.leave({ relatedTarget: null })
    Assert.equals(null, service.hint)
  }

  testMovingInsideThePageKeepsTheHint() {
    const service = this.pointed(this.icon())
    service.leave({ relatedTarget: {} })
    Assert.equals('Copy', service.hint.text)
  }

  testEscapeHidesTheHint() {
    const service = this.pointed(this.icon())
    service.hide(null)
    Assert.equals(null, service.hint)
  }
}
