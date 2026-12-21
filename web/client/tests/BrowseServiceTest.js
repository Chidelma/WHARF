@Test(BrowseTestSetup, {"partition":"tests"})
export default class BrowseServiceTest {
  /** @type {ServerClient} */
  @Fake
  serverClient
  /** @type {FolderClient} */
  @Fake
  folderClient
  /** @type {ApplicationEventPublisher} */
  @Fake
  applicationEventPublisher
  /** @type {string[]} */
  watches = []

  static TOP = {
    path: '',
    truncated: false,
    items: [
      { name: 'Photos', kind: 'folder', size_bytes: 0, modified_seconds: 0, hidden: false },
      { name: '.cache', kind: 'folder', size_bytes: 0, modified_seconds: 0, hidden: true },
      { name: 'notes.txt', kind: 'file', size_bytes: 1500, modified_seconds: null, hidden: false },
    ],
  }
  static PHOTOS = {
    path: 'Photos',
    truncated: false,
    items: [{ name: 'beach.jpg', kind: 'file', size_bytes: 2000000, modified_seconds: 0, hidden: false }],
  }

  static FILES = {
    path: '',
    truncated: false,
    items: [
      { name: 'a.jpg', kind: 'file', size_bytes: 500000, modified_seconds: 0, hidden: false },
      { name: 'b.txt', kind: 'file', size_bytes: 10, modified_seconds: 0, hidden: false },
      { name: 'c.mov', kind: 'file', size_bytes: 5000000, modified_seconds: 0, hidden: false },
    ],
  }
  static NUMBERED = {
    path: '',
    truncated: false,
    items: [
      { name: 'file 10', kind: 'file', size_bytes: 1, modified_seconds: 0, hidden: false },
      { name: 'file 2', kind: 'file', size_bytes: 1, modified_seconds: 0, hidden: false },
    ],
  }
  static DATED = {
    path: '',
    truncated: false,
    items: [
      { name: 'new.txt', kind: 'file', size_bytes: 1, modified_seconds: Math.floor(Date.now() / 1000), hidden: false },
      { name: 'old.txt', kind: 'file', size_bytes: 1, modified_seconds: 0, hidden: false },
    ],
  }

  static ARCHIVE = {
    path: 'files.zip',
    truncated: false,
    read_only: true,
    items: [{ name: 'notes.txt', kind: 'file', size_bytes: 5, modified_seconds: 0, hidden: false, opens: false }],
  }
  static WITH_ARCHIVE = {
    path: '',
    truncated: false,
    read_only: false,
    items: [{ name: 'files.zip', kind: 'file', size_bytes: 500, modified_seconds: 0, hidden: false, opens: true }],
  }

  async openedWithArchive() {
    this.serverClient = { getItems: async (drive, path) => (path === 'files.zip' ? BrowseServiceTest.ARCHIVE : BrowseServiceTest.WITH_ARCHIVE) }
    this.folderClient = {}
    this.applicationEventPublisher = { publishEvent: () => true }
    const browse = this.construct(BrowseService)
    await browse.openDrive(null, 'a1', 'Files', true)
    return browse
  }

  async testAnArchiveIsAFileThatOpens() {
    const browse = await this.openedWithArchive()
    Assert.equals([false, true, 'ZIP archive'].join(), [browse.rows[0].folder, browse.rows[0].opens, browse.rows[0].kindText].join())
  }

  async testASparseBundleIsADiskImageThatOpens() {
    const bundle = { name: 'Backup.sparsebundle', kind: 'folder', size_bytes: 0, modified_seconds: 0, hidden: false }
    const browse = await this.openedWith({ path: '', truncated: false, read_only: false, items: [bundle] })
    Assert.equals('true Disk image', `${browse.rows[0].folder} ${browse.rows[0].kindText}`)
  }

  async testAnOpenArchiveShowsItsFilesAndCannotChange() {
    const browse = await this.openedWithArchive()
    await browse.openItem(null, browse.rows[0].name, browse.rows[0].opens)
    Assert.equals('files.zip notes.txt false', `${browse.path} ${browse.rows[0].name} ${browse.writable}`)
  }

  async testLeavingAnArchiveAllowsChangesAgain() {
    const browse = await this.openedWithArchive()
    await browse.openItem(null, 'files.zip', true)
    await browse.back()
    Assert.equals(true, browse.writable)
  }

  async opened() {
    this.serverClient = { getItems: async (drive, path) => (path === 'Photos' ? BrowseServiceTest.PHOTOS : BrowseServiceTest.TOP) }
    this.folderClient = {}
    this.watches = []
    this.applicationEventPublisher = { publishEvent: (name, watch) => this.watches.push(`${name} ${watch.path}`) }
    const browse = this.construct(BrowseService)
    await browse.openDrive(null, 'a1', 'Photos drive', true)
    return browse
  }

  /** @param {FolderView} listing */
  async openedWith(listing) {
    this.serverClient = { getItems: async () => listing }
    this.folderClient = {}
    this.applicationEventPublisher = { publishEvent: () => true }
    const browse = this.construct(BrowseService)
    await browse.openDrive(null, 'a1', 'Files', true)
    return browse
  }

  async inPhotos() {
    const browse = await this.opened()
    await browse.openItem(null, 'Photos', true)
    return browse
  }

  async testListsVisibleItems() {
    Assert.equals(2, (await this.opened()).rows.length)
  }

  async testHidesDotFiles() {
    Assert.equals('notes.txt', (await this.opened()).rows[1].name)
  }

  async testShowsFileSize() {
    Assert.equals('1.5 KB', (await this.opened()).rows[1].sizeText)
  }

  async testCountsItems() {
    Assert.equals('2 items', (await this.opened()).countText)
  }

  async testOpensFolder() {
    Assert.equals('beach.jpg', (await this.inPhotos()).rows[0].name)
  }

  async testShowsPathParts() {
    Assert.equals('Photos', (await this.inPhotos()).crumbs[0].path)
  }

  async testWatchesOpenFolder() {
    await this.inPhotos()
    Assert.equals(true, this.watches.includes('FolderWatch Photos'))
  }

  async testCountsOneItem() {
    Assert.equals('1 item', (await this.inPhotos()).countText)
  }

  async testFileDoesNotOpen() {
    const browse = await this.opened()
    await browse.openItem(null, 'notes.txt', false)
    Assert.equals(0, browse.crumbs.length)
  }

  async testOpenFoundFileSelectsItInItsFolder() {
    const browse = await this.opened()
    await browse.openFound(null, '', 'notes.txt', false)
    Assert.equals('notes.txt', browse.selected.name)
  }

  async testOpenRecentFileSelectsItInItsPlace() {
    const browse = await this.opened()
    await browse.openRecent(null, { id: 'a1/notes.txt', drive: 'a1', place: 'Shared', folder: '', name: 'notes.txt', whereText: 'Shared', changedText: '' })
    Assert.equals('Shared notes.txt', `${browse.driveName} ${browse.selected.name}`)
  }

  async testOpenFoundFolderGoesInside() {
    const browse = await this.opened()
    await browse.openFound(null, '', 'Photos', true)
    Assert.equals('Photos', browse.path)
  }

  async testOpenSelectsItem() {
    const browse = await this.opened()
    await browse.openItem(null, 'notes.txt', false)
    Assert.equals('Plain text', browse.selected.kindText)
  }

  async testRowsLinkToTheirFile() {
    Assert.equals('/api/drives/a1/file?path=Photos%2Fbeach.jpg', (await this.inPhotos()).rows[0].fileUrl)
  }

  async testDownloadLinkAsksToSave() {
    Assert.equals(true, (await this.inPhotos()).rows[0].downloadUrl.endsWith('&download=true'))
  }

  async testFolderDownloadsAsZip() {
    Assert.equals('/api/drives/a1/zip?path=Photos', (await this.opened()).rows[0].downloadUrl)
  }

  async testFolderRowTakesDropsForItself() {
    Assert.equals('a1/Photos', (await this.opened()).rows[0].dropZone)
  }

  async testFileRowTakesDropsForItsFolder() {
    Assert.equals('a1/Photos', (await this.inPhotos()).rows[0].dropZone)
  }

  async testOpenFolderTakesDrops() {
    Assert.equals('a1/Photos', (await this.inPhotos()).dropZone)
  }

  async testOpenFolderDownloadsAsZip() {
    Assert.equals('/api/drives/a1/zip?path=Photos', (await this.inPhotos()).zipUrl)
  }

  async testSmallPicturesGetThumbnails() {
    Assert.equals(true, (await this.inPhotos()).rows[0].thumbnail)
  }

  async testFoldersHaveNoPreview() {
    Assert.equals('none', (await this.opened()).rows[0].preview)
  }

  async testTextFilesPreviewAsText() {
    Assert.equals('text', (await this.opened()).rows[1].preview)
  }

  async testDoubleClickOnFileAsksForPreview() {
    const browse = await this.opened()
    this.watches = []
    await browse.openItem(null, 'notes.txt', false)
    Assert.equals('PreviewRequest undefined', this.watches[0])
  }

  async testSpaceAsksForPreview() {
    const browse = await this.opened()
    browse.select(null, 'notes.txt')
    this.watches = []
    await browse.keyOn({ key: ' ', preventDefault: () => true }, 'notes.txt', false)
    Assert.equals('PreviewRequest undefined', this.watches[0])
  }

  async testRowsKnowTheirPath() {
    Assert.equals('Photos/beach.jpg', (await this.inPhotos()).rows[0].path)
  }

  async testHeldKeyAddsToTheChoice() {
    const browse = await this.opened()
    browse.select(null, 'Photos')
    browse.select({ metaKey: true }, 'notes.txt')
    Assert.equals('Photos,notes.txt', browse.selectedPaths.join())
  }

  async testShowingAFolderTellsTheTabs() {
    await this.inPhotos()
    Assert.equals(true, this.watches.includes('PlaceShown undefined'))
  }

  async testOpeningATabShowsItsFolder() {
    const browse = await this.inPhotos()
    await browse.tabOpened({ place: { drive: 'a1', driveName: 'Photos drive', path: '' }, back: [], forward: [] })
    Assert.equals(' false', `${browse.path} ${browse.canGoBack}`)
  }

  async testOpeningATabBringsBackItsHistory() {
    const browse = await this.opened()
    const top = { drive: 'a1', driveName: 'Photos drive', path: '' }
    await browse.tabOpened({ place: { ...top, path: 'Photos' }, back: [top], forward: [] })
    await browse.back()
    Assert.equals('', browse.path)
  }

  async testMenuOnAChosenItemKeepsTheChoice() {
    const browse = await this.opened()
    browse.select(null, 'Photos')
    browse.select({ metaKey: true }, 'notes.txt')
    browse.menuOpened({ name: 'Photos' })
    Assert.equals('Photos,notes.txt', browse.selectedPaths.join())
  }

  async testMenuOnAnotherItemChoosesOnlyIt() {
    const browse = await this.opened()
    browse.select(null, 'Photos')
    browse.menuOpened({ name: 'notes.txt' })
    Assert.equals('notes.txt', browse.selectedPaths.join())
  }

  async testHeldKeyTakesAwayFromTheChoice() {
    const browse = await this.opened()
    browse.select(null, 'Photos')
    browse.select({ ctrlKey: true }, 'Photos')
    Assert.equals(false, browse.hasSelection)
  }

  async testPlainClickChoosesOne() {
    const browse = await this.opened()
    browse.select(null, 'Photos')
    browse.select(null, 'notes.txt')
    Assert.equals('notes.txt', browse.selectedPaths.join())
  }

  async testChosenRowIsMarked() {
    const browse = await this.opened()
    browse.select(null, 'notes.txt')
    Assert.equals(true, browse.rows[1].selected)
  }

  async testRemovedItemLeavesTheChoice() {
    const browse = await this.opened()
    browse.select(null, 'notes.txt')
    this.serverClient.getItems = async () => ({ ...BrowseServiceTest.TOP, items: BrowseServiceTest.TOP.items.slice(0, 1) })
    await browse.changed({ path: '' })
    Assert.equals(false, browse.hasSelection)
  }

  async testWritableDriveIsKnown() {
    Assert.equals(true, (await this.opened()).writable)
  }

  async testSelectShowsDetails() {
    const browse = await this.opened()
    browse.select(null, 'notes.txt')
    Assert.equals('1.5 KB', browse.selected.sizeText)
  }

  async testEnterOpensFolder() {
    const browse = await this.opened()
    await browse.keyOn({ key: 'Enter' }, 'Photos', true)
    Assert.equals('Photos', browse.crumbs[0].path)
  }

  async testOtherKeyDoesNothing() {
    const browse = await this.opened()
    await browse.keyOn({ key: 'a' }, 'Photos', true)
    Assert.equals(0, browse.crumbs.length)
  }

  async testBackReturns() {
    const browse = await this.inPhotos()
    await browse.back()
    Assert.equals(0, browse.crumbs.length)
  }

  async testForwardAfterBack() {
    const browse = await this.inPhotos()
    await browse.back()
    await browse.forward()
    Assert.equals('Photos', browse.crumbs[0].path)
  }

  async testBackAllowedAfterOpen() {
    Assert.equals(true, (await this.inPhotos()).canGoBack)
  }

  async testNoForwardAtStart() {
    Assert.equals(false, (await this.opened()).canGoForward)
  }

  async testPathPartOpens() {
    const browse = await this.inPhotos()
    await browse.openPath(null, '')
    Assert.equals(2, browse.rows.length)
  }

  /**
   * @param {Partial<ViewChoice>} change
   * @returns {ViewChoice}
   */
  choice(change) {
    return { mode: 'details', sortKey: 'name', sortUp: true, groupKey: 'none', showHidden: false, ...change }
  }

  async testHiddenItemsCanBeShown() {
    const browse = await this.opened()
    await browse.viewChosen(this.choice({ showHidden: true }))
    Assert.equals(3, browse.rows.length)
  }

  async testFoldersStayFirstWhenSortedDown() {
    const browse = await this.opened()
    await browse.viewChosen(this.choice({ sortUp: false }))
    Assert.equals('Photos', browse.rows[0].name)
  }

  async testSortsBySize() {
    const browse = await this.openedWith(BrowseServiceTest.FILES)
    await browse.viewChosen(this.choice({ sortKey: 'size' }))
    Assert.equals('b.txt,a.jpg,c.mov', browse.rows.map((row) => row.name).join())
  }

  async testSortsBySizeDown() {
    const browse = await this.openedWith(BrowseServiceTest.FILES)
    await browse.viewChosen(this.choice({ sortKey: 'size', sortUp: false }))
    Assert.equals('c.mov,a.jpg,b.txt', browse.rows.map((row) => row.name).join())
  }

  async testNamesSortLikeNumbers() {
    const browse = await this.openedWith(BrowseServiceTest.NUMBERED)
    Assert.equals('file 2,file 10', browse.rows.map((row) => row.name).join())
  }

  async testKnowsFileKinds() {
    Assert.equals('JPEG image', (await this.inPhotos()).rows[0].kindText)
  }

  async testSortsByKind() {
    const browse = await this.openedWith(BrowseServiceTest.FILES)
    await browse.viewChosen(this.choice({ sortKey: 'kind' }))
    Assert.equals('JPEG image,Plain text,QuickTime movie', browse.rows.map((row) => row.kindText).join())
  }

  async testNoGroupsGiveOneGroup() {
    Assert.equals(1, (await this.opened()).groups.length)
  }

  async testGroupsByKind() {
    const browse = await this.opened()
    await browse.viewChosen(this.choice({ groupKey: 'kind' }))
    Assert.equals('Folder,Plain text', browse.groups.map((group) => group.title).join())
  }

  async testGroupsBySize() {
    const browse = await this.openedWith(BrowseServiceTest.FILES)
    await browse.viewChosen(this.choice({ groupKey: 'size' }))
    Assert.equals('Tiny (under 16 KB),Small (under 1 MB),Medium (under 128 MB)', browse.groups.map((group) => group.title).join())
  }

  async testGroupsByDate() {
    const browse = await this.openedWith(BrowseServiceTest.DATED)
    await browse.viewChosen(this.choice({ groupKey: 'modified' }))
    Assert.equals('Today,Older', browse.groups.map((group) => group.title).join())
  }

  async testColumnsShowEveryFolderOnThePath() {
    const browse = await this.inPhotos()
    await browse.viewChosen(this.choice({ mode: 'columns' }))
    Assert.equals('Photos drive,Photos', browse.columns.map((column) => column.title).join())
  }

  async testColumnsMarkTheOpenFolder() {
    const browse = await this.inPhotos()
    await browse.viewChosen(this.choice({ mode: 'columns' }))
    Assert.equals(true, browse.columns[0].rows[0].selected)
  }

  async testColumnFolderOpens() {
    const browse = await this.opened()
    await browse.viewChosen(this.choice({ mode: 'columns' }))
    await browse.pickInColumn(null, '', 'Photos', true)
    Assert.equals('Photos', browse.path)
  }

  async testColumnFileIsChosen() {
    const browse = await this.inPhotos()
    await browse.viewChosen(this.choice({ mode: 'columns' }))
    await browse.pickInColumn(null, 'Photos', 'beach.jpg', false)
    Assert.equals('Photos/beach.jpg', browse.selectedPaths.join())
  }

  async testColumnFileInParentGoesBack() {
    const browse = await this.inPhotos()
    await browse.viewChosen(this.choice({ mode: 'columns' }))
    await browse.pickInColumn(null, '', 'notes.txt', false)
    Assert.equals('', browse.path)
  }

  async testChangeReloads() {
    const browse = await this.opened()
    this.serverClient.getItems = async () => BrowseServiceTest.PHOTOS
    await browse.changed({ path: '' })
    Assert.equals(1, browse.rows.length)
  }

  async testChangeElsewhereIsIgnored() {
    const browse = await this.opened()
    this.serverClient.getItems = async () => BrowseServiceTest.PHOTOS
    await browse.changed({ path: 'Other' })
    Assert.equals(2, browse.rows.length)
  }

  async testMissingFolderShowsMessage() {
    const browse = await this.opened()
    this.serverClient.getItems = async () => undefined
    await browse.openItem(null, 'Photos', true)
    Assert.equals(true, browse.message.startsWith('This folder cannot be opened'))
  }

  async testDrivesAreNotBuckets() {
    const browse = await this.opened()
    Assert.equals(false, browse.isBucket)
  }

  async testBucketPlacesAreMarked() {
    this.serverClient = { getItems: async () => BrowseServiceTest.TOP }
    this.folderClient = {}
    this.applicationEventPublisher = { publishEvent: () => true }
    const browse = this.construct(BrowseService)
    await browse.openDrive(null, 'bucket-x1', 'Backup', false)
    Assert.equals(true, browse.isBucket)
  }

  async testSettledJobsReloadABucket() {
    let loads = 0
    this.serverClient = { getItems: async () => { loads += 1; return BrowseServiceTest.TOP } }
    this.folderClient = {}
    this.applicationEventPublisher = { publishEvent: () => true }
    const browse = this.construct(BrowseService)
    await browse.openDrive(null, 'bucket-x1', 'Backup', false)
    await browse.settled({ finished: 1 })
    Assert.equals(2, loads)
  }

  async testSettledJobsLeaveADriveAlone() {
    let loads = 0
    this.serverClient = { getItems: async () => { loads += 1; return BrowseServiceTest.TOP } }
    this.folderClient = {}
    this.applicationEventPublisher = { publishEvent: () => true }
    const browse = this.construct(BrowseService)
    await browse.openDrive(null, 'a1', 'Files', true)
    await browse.settled({ finished: 1 })
    Assert.equals(1, loads)
  }

  /** @type {string[]} */
  opens = []

  async shared() {
    this.opens = []
    this.serverClient = { getItems: async (drive) => { this.opens.push(drive); return BrowseServiceTest.TOP } }
    this.folderClient = {}
    this.applicationEventPublisher = { publishEvent: () => true }
    const browse = this.construct(BrowseService)
    await browse.driveShared({ id: 'b2', name: 'HAVEN', shared: true, writable: true })
    return browse
  }

  async testASharedDriveOpens() {
    const browse = await this.shared()
    Assert.equals('b2 HAVEN true', [browse.driveId, browse.driveName, browse.writable].join(' '))
  }

  async testStoppingADriveReadsTheOpenFolderAgain() {
    const browse = await this.shared()
    await browse.driveShared({ id: 'b2', name: 'HAVEN', shared: false, writable: false })
    Assert.equals('b2,b2', this.opens.join(','))
  }

  async refusedFolder() {
    const browse = await this.shared()
    browse.serverClient = { getItems: async () => { throw { status: 404 } } }
    await browse.driveShared({ id: 'b2', name: 'HAVEN', shared: false, writable: false })
    return browse
  }

  async testARefusedFolderSaysSo() {
    Assert.equals(true, (await this.refusedFolder()).message.startsWith('This folder cannot be opened'))
  }

  async testALockedDiskSaysWhyAndCannotChange() {
    const browse = await this.opened()
    const body = { message: 'this file is locked with a password' }
    this.serverClient.getItems = async () => { throw { status: 403, body } }
    await browse.openItem(null, 'locked.dmg', true)
    Assert.equals('This file is locked with a password. false', `${browse.message} ${browse.writable}`)
  }

  async testARefusedFolderShowsNoItems() {
    Assert.equals(0, (await this.refusedFolder()).rows.length)
  }

  async testStoppingAnotherDriveChangesNothing() {
    const browse = await this.shared()
    await browse.driveShared({ id: 'c3', name: 'Archive', shared: false, writable: false })
    Assert.equals('b2', this.opens.join(','))
  }

  async testGoingBackToAReadOnlyDriveStopsChanges() {
    const browse = await this.shared()
    await browse.openDrive(null, 'c3', 'Archive', false)
    await browse.openDrive(null, 'b2', 'HAVEN', true)
    await browse.back()
    Assert.equals('c3 false', `${browse.driveId} ${browse.writable}`)
  }

  static SHARED = {
    ...BrowseServiceTest.TOP,
    read_only: true,
    shares: {
      Photos: { owner: 'Ada', level: 'edit', everyone: false },
      'notes.txt': { owner: 'Bea', level: 'view', everyone: true },
    },
  }

  async placed(folder, drive, path) {
    this.serverClient = { getItems: async () => folder }
    this.applicationEventPublisher = { publishEvent: () => undefined }
    this.folderClient = { watch: async () => undefined }
    const browse = this.construct(BrowseService)
    await browse.openDrive(null, drive, 'Files', true)
    await browse.openPath(null, path)
    return browse
  }

  async testSharedItemsShowTheirOwnerAndRight() {
    const { rows } = await this.placed(BrowseServiceTest.SHARED, 'shared-a1', '')
    Assert.equals('Can edit · Ada,Can view · Bea', rows.map((row) => row.shareText).join())
  }

  async testOwnItemsShowThatTheyAreShared() {
    const shares = { Photos: { owner: '', level: 'edit', everyone: true }, 'notes.txt': { owner: '', level: 'edit', everyone: false } }
    const { rows, isMine } = await this.placed({ ...BrowseServiceTest.TOP, shares }, 'mine-a1', '')
    Assert.equals('Shared with everyone,Shared true', `${rows.map((row) => row.shareText).join()} ${isMine}`)
  }

  async testOnlyASharedFileWithTheRightToEditTakesANewVersion() {
    const shares = { Photos: { owner: 'Ada', level: 'edit', everyone: false }, 'notes.txt': { owner: 'Ada', level: 'edit', everyone: false } }
    const { rows } = await this.placed({ ...BrowseServiceTest.SHARED, shares }, 'shared-a1', '')
    Assert.equals('false,true', rows.map((row) => row.canVersion).join())
  }

  async testASharedFolderSaysWhatIsAllowed() {
    const view = await this.placed({ ...BrowseServiceTest.PHOTOS, read_only: true }, 'shared-a1', 'Photos')
    const edit = await this.placed(BrowseServiceTest.PHOTOS, 'shared-a1', 'Photos')
    Assert.equals('Can view, Can edit', [view.rightText, edit.rightText].join(', '))
  }

  async testOwnFoldersSayNothingAboutRights() {
    Assert.equals('', (await this.placed(BrowseServiceTest.PHOTOS, 'mine-a1', 'Photos')).rightText)
  }

  /** @param {string} place */
  static eventInside(place) {
    return { target: { closest: (asked) => (asked === place ? {} : null) } }
  }

  /** @param {string} key */
  static heldKey(key) {
    const event = { key, metaKey: true, prevented: false, target: null }
    return { ...event, preventDefault: () => { event.prevented = true }, state: event }
  }

  async testShiftClickChoosesTheRangeFromTheLastClick() {
    const browse = await this.openedWith(BrowseServiceTest.FILES)
    browse.select(null, 'a.jpg')
    browse.select({ shiftKey: true }, 'c.mov')
    Assert.equals('a.jpg,b.txt,c.mov', browse.selectedPaths.join())
  }

  async testShiftClickUpwardsEndsWithTheClickedItem() {
    const browse = await this.openedWith(BrowseServiceTest.FILES)
    browse.select(null, 'c.mov')
    browse.select({ shiftKey: true }, 'a.jpg')
    Assert.equals('c.mov,b.txt,a.jpg a.jpg', `${browse.selectedPaths.join()} ${browse.selected.name}`)
  }

  async testSecondShiftClickStartsFromTheSameItem() {
    const browse = await this.openedWith(BrowseServiceTest.FILES)
    browse.select(null, 'a.jpg')
    browse.select({ shiftKey: true }, 'c.mov')
    browse.select({ shiftKey: true }, 'b.txt')
    Assert.equals('a.jpg,b.txt', browse.selectedPaths.join())
  }

  async testShiftClickWithNothingChosenChoosesOne() {
    const browse = await this.openedWith(BrowseServiceTest.FILES)
    browse.select({ shiftKey: true }, 'b.txt')
    Assert.equals('b.txt', browse.selectedPaths.join())
  }

  async testHeldShiftClickAddsTheRange() {
    const browse = await this.openedWith(BrowseServiceTest.FILES)
    browse.select(null, 'a.jpg')
    browse.select({ metaKey: true }, 'c.mov')
    browse.select({ metaKey: true, shiftKey: true }, 'b.txt')
    Assert.equals('a.jpg,c.mov,b.txt', browse.selectedPaths.join())
  }

  async testClickOnTheCheckAddsTheItem() {
    const browse = await this.openedWith(BrowseServiceTest.FILES)
    browse.select(null, 'a.jpg')
    browse.select(BrowseServiceTest.eventInside('.finder-check'), 'c.mov')
    Assert.equals('a.jpg,c.mov', browse.selectedPaths.join())
  }

  async testClickOnAMarkedCheckTakesTheItemAway() {
    const browse = await this.openedWith(BrowseServiceTest.FILES)
    browse.select(null, 'a.jpg')
    browse.select(BrowseServiceTest.eventInside('.finder-check'), 'a.jpg')
    Assert.equals(false, browse.hasSelection)
  }

  async testDoubleClickOnTheCheckDoesNotOpen() {
    const browse = await this.opened()
    await browse.openItem(BrowseServiceTest.eventInside('.finder-check'), 'Photos', true)
    Assert.equals('', browse.path)
  }

  async testSelectAllChoosesEveryItem() {
    const browse = await this.openedWith(BrowseServiceTest.FILES)
    browse.selectAll(null)
    Assert.equals('a.jpg,b.txt,c.mov', browse.selectedPaths.join())
  }

  async testHeldAChoosesEveryItem() {
    const browse = await this.openedWith(BrowseServiceTest.FILES)
    const event = BrowseServiceTest.heldKey('a')
    await browse.keyOn(event, 'b.txt', false)
    Assert.equals('3 true', `${browse.selectedPaths.length} ${event.state.prevented}`)
  }

  async testAWithoutAHeldKeyLeavesTheChoice() {
    const browse = await this.openedWith(BrowseServiceTest.FILES)
    browse.select(null, 'b.txt')
    await browse.keyOn({ key: 'a', preventDefault: () => true }, 'b.txt', false)
    Assert.equals('b.txt', browse.selectedPaths.join())
  }

  async testControlAChoosesEverything() {
    const browse = await this.openedWith(BrowseServiceTest.FILES)
    await browse.keyOn({ key: 'a', ctrlKey: true, preventDefault: () => true }, 'b.txt', false)
    Assert.equals(3, browse.selectedPaths.length)
  }

  async testEscapeChoosesNothing() {
    const browse = await this.openedWith(BrowseServiceTest.FILES)
    browse.selectAll(null)
    await browse.keyOn({ key: 'Escape' }, 'b.txt', false)
    Assert.equals(false, browse.hasSelection)
  }

  async testOtherHeldKeysLeaveTheChoice() {
    const browse = await this.openedWith(BrowseServiceTest.FILES)
    browse.select(null, 'b.txt')
    await browse.keyOn(BrowseServiceTest.heldKey('c'), 'b.txt', false)
    Assert.equals('b.txt', browse.selectedPaths.join())
  }

  async testClearSelectionChoosesNothing() {
    const browse = await this.openedWith(BrowseServiceTest.FILES)
    browse.selectAll(null)
    browse.clearSelection(null)
    Assert.equals('false 3 items', `${browse.hasSelection} ${browse.countText}`)
  }

  async testStatusSaysHowManyAreChosen() {
    const browse = await this.openedWith(BrowseServiceTest.FILES)
    browse.select(null, 'a.jpg')
    browse.select({ metaKey: true }, 'b.txt')
    Assert.equals('2 of 3 selected', browse.countText)
  }

  async testManyChosenItemsShowASummary() {
    const browse = await this.opened()
    browse.selectAll(null)
    Assert.equals('true|2 items selected|1 file, 1 folder|1.5 KB', [browse.manySelected, browse.selectionTitle, browse.selectionParts, browse.selectionSize].join('|'))
  }

  async testOneChosenItemIsNotMany() {
    const browse = await this.opened()
    browse.select(null, 'notes.txt')
    Assert.equals(false, browse.manySelected)
  }

  async testChosenFoldersHaveNoSize() {
    const browse = await this.opened()
    browse.select(null, 'Photos')
    Assert.equals('|1 folder', `${browse.selectionSize}|${browse.selectionParts}`)
  }

  async testManyFilesAreCountedInWords() {
    const browse = await this.openedWith(BrowseServiceTest.FILES)
    browse.selectAll(null)
    Assert.equals('3 files 5.5 MB', `${browse.selectionParts} ${browse.selectionSize}`)
  }

  async testMenuChoiceIsWhereShiftStarts() {
    const browse = await this.openedWith(BrowseServiceTest.FILES)
    browse.menuOpened({ name: 'b.txt' })
    browse.select({ shiftKey: true }, 'c.mov')
    Assert.equals('b.txt,c.mov', browse.selectedPaths.join())
  }

  /** @param {string[]} focused */
  static pageFor(focused) {
    const element = (place) => ({ focus: () => focused.push(place) })
    return { view: { setTimeout: (work) => work(), document: { querySelector: element } } }
  }

  async testClickPutsFocusOnTheChosenItem() {
    const browse = await this.openedWith(BrowseServiceTest.FILES)
    const focused = []
    browse.select(BrowseServiceTest.pageFor(focused), 'b.txt')
    Assert.equals('.finder-browser [aria-selected="true"]', focused.join())
  }

  async testSelectAllPutsFocusOnTheList() {
    const browse = await this.openedWith(BrowseServiceTest.FILES)
    const focused = []
    browse.selectAll(BrowseServiceTest.pageFor(focused))
    Assert.equals('.finder-browser [aria-selected="true"]', focused.join())
  }

  async testManyChosenItemsSendTheirNames() {
    const browse = await this.openedWith(BrowseServiceTest.FILES)
    browse.select(null, 'a.jpg')
    browse.select({ metaKey: true }, 'c.mov')
    Assert.equals('a.jpg/c.mov /api/drives/a1/zip true', `${browse.chosenNamesText} ${browse.zipManyAddress} ${browse.canZipMany}`)
  }

  async testOneChosenItemUsesItsOwnDownload() {
    const browse = await this.openedWith(BrowseServiceTest.FILES)
    browse.select(null, 'a.jpg')
    Assert.equals(false, browse.canZipMany)
  }

  async testItemsInAnArchiveCannotComeInOneZip() {
    const archive = { ...BrowseServiceTest.FILES, read_only: true, archive: true }
    const browse = await this.openedWith(archive)
    browse.selectAll(null)
    Assert.equals(false, browse.canZipMany)
  }

  async testItemsInABucketCannotComeInOneZip() {
    this.serverClient = { getItems: async () => BrowseServiceTest.FILES }
    this.folderClient = {}
    this.applicationEventPublisher = { publishEvent: () => true }
    const browse = this.construct(BrowseService)
    await browse.openDrive(null, 'bucket-x1', 'Backup', false)
    browse.selectAll(null)
    Assert.equals(false, browse.canZipMany)
  }

  async testOneChosenItemIsSharedByItsName() {
    const browse = await this.openedWith(BrowseServiceTest.FILES)
    browse.select(null, 'b.txt')
    Assert.equals('b.txt', browse.shareName)
  }

  async testManyChosenItemsAreSharedAsACount() {
    const browse = await this.openedWith(BrowseServiceTest.FILES)
    browse.selectAll(null)
    Assert.equals('3 items', browse.shareName)
  }
}
