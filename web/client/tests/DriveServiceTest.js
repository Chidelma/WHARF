@Test(DriveTestSetup, {"partition":"tests"})
export default class DriveServiceTest {
  /** @type {ServerClient} */
  @Fake
  serverClient
  /** @type {ApplicationEventPublisher} */
  @Fake
  applicationEventPublisher
  /** @type {ShareHelp[]} */
  published = []

  static PHOTOS = { id: 'a1', name: 'Photos', drive: 'a1', drive_name: 'Photos', total_bytes: 2000000000000, free_bytes: 500000000000, shared: true }
  static HAVEN = { id: 'b2', name: 'HAVEN', drive: 'b2', drive_name: 'HAVEN', total_bytes: null, free_bytes: null, shared: false, path: '/Volumes/HAVEN' }

  static VAULT = { id: 'mine-a1', name: 'My files', drive: 'a1', drive_name: 'Photos', total_bytes: 100, free_bytes: 25, shared: true, writable: true, vault: true, place: 'mine' }
  static COMMON = { ...DriveServiceTest.VAULT, id: 'shared-a1', name: 'Shared', place: 'shared' }

  async rows() {
    this.serverClient = { getDrives: async () => [DriveServiceTest.PHOTOS, DriveServiceTest.HAVEN] }
    const drives = this.construct(DriveService)
    await drives.load()
    return drives.rows
  }

  async testListsEveryDrive() {
    Assert.equals(2, (await this.rows()).length)
  }

  async testShowsFreeSpace() {
    Assert.equals('500 GB free of 2.0 TB', (await this.rows())[0].spaceText)
  }

  async testShowsUsedBytes() {
    Assert.equals(1500000000000, (await this.rows())[0].usedBytes)
  }

  async testSaysWhenSpaceIsUnknown() {
    Assert.equals('Space unknown', (await this.rows())[1].spaceText)
  }

  async testKeepsTheMountPath() {
    Assert.equals('/Volumes/HAVEN', (await this.rows())[1].path)
  }

  async greeted(drives) {
    this.published = []
    this.serverClient = { getDrives: async () => drives }
    this.applicationEventPublisher = { publishEvent: (type, event) => this.published.push(event) }
    const service = this.construct(DriveService)
    await service.initialize()
    return service
  }

  async testAnAdminSeesThePlaces() {
    Assert.equals('admin', (await this.greeted([DriveServiceTest.PHOTOS])).visitor)
  }

  async testTheOtherServicesHearOfAnAdmin() {
    await this.greeted([DriveServiceTest.PHOTOS])
    Assert.equals('{"admin":true}', JSON.stringify(this.published[0]))
  }

  async testAPersonIsKnown() {
    Assert.equals('person', (await this.greeted([DriveServiceTest.VAULT])).visitor)
  }

  async testTheVaultOfAPersonOpens() {
    await this.greeted([DriveServiceTest.VAULT])
    Assert.equals('[{"id":"mine-a1","name":"My files","shared":true,"writable":true}]', JSON.stringify(this.published))
  }

  async testNoAnswerMeansNoDrives() {
    this.serverClient = { getDrives: async () => undefined }
    const drives = this.construct(DriveService)
    await drives.load()
    Assert.equals(0, drives.rows.length)
  }

  async explained(name, path) {
    this.published = []
    this.serverClient = { getDrives: async () => [{ ...DriveServiceTest.HAVEN, name, path }] }
    this.applicationEventPublisher = { publishEvent: (type, help) => this.published.push(help) }
    const drives = this.construct(DriveService)
    await drives.load()
    drives.explain(null, 'b2')
    return drives
  }

  /** @type {string[]} */
  calls = []

  /** @param {object} drive */
  async sharing(drive) {
    this.calls = []
    this.published = []
    let current = { ...DriveServiceTest.HAVEN, writable: false, ...drive }
    this.serverClient = {
      getDrives: async () => [current],
      shareDrive: async (id, body) => {
        this.calls.push(`share ${id} ${body.access}`)
        current = { ...current, shared: true, writable: body.access === 'read-write' }
      },
      stopSharing: async (id) => {
        this.calls.push(`stop ${id}`)
        current = { ...current, shared: false, writable: false }
      },
    }
    this.applicationEventPublisher = { publishEvent: (type, model) => this.published.push({ type, ...model }) }
    const drives = this.construct(DriveService)
    await drives.load()
    drives.explain(null, 'b2')
    return drives
  }

  async refused() {
    const drives = await this.sharing({})
    this.serverClient.shareDrive = async () => { throw { status: 400, body: { message: 'the settings file cannot be saved' } } }
    drives.serverClient = this.serverClient
    await drives.share(null)
    return drives
  }

  async testReadOnlyIsChosenFirst() {
    Assert.equals('read-only', (await this.sharing({})).access)
  }

  async testAWritableDriveStartsWithReadAndWrite() {
    Assert.equals('read-write', (await this.sharing({ shared: true, writable: true })).access)
  }

  async testShareSendsTheChosenAccess() {
    const drives = await this.sharing({})
    drives.chooseAccess(null, 'read-write')
    await drives.share(null)
    Assert.equals('share b2 read-write', this.calls.join(','))
  }

  async testASharedDriveIsOpened() {
    const drives = await this.sharing({})
    drives.chooseAccess(null, 'read-write')
    await drives.share(null)
    const shared = this.published.at(-1)
    Assert.equals('DriveShared b2 HAVEN true', [shared.type, shared.id, shared.name, shared.writable].join(' '))
  }

  async testASharedDriveShowsAsShared() {
    const drives = await this.sharing({})
    await drives.share(null)
    Assert.equals(true, drives.rows[0].shared)
  }

  async testAFailedShareShowsTheReason() {
    Assert.equals('The settings file cannot be saved.', (await this.refused()).notice)
  }

  async testAFailedShareOpensNothing() {
    await this.refused()
    Assert.equals('ShareHelp', this.published.map((event) => event.type).join(','))
  }

  async testAFailedShareCanBeTriedAgain() {
    Assert.equals(false, (await this.refused()).busy)
  }

  async testStopSharingAsksTheServer() {
    const drives = await this.sharing({ shared: true })
    await drives.stopSharing(null)
    Assert.equals('stop b2', this.calls.join(','))
  }

  async testStopSharingTellsTheOtherParts() {
    const drives = await this.sharing({ shared: true })
    await drives.stopSharing(null)
    Assert.equals('DriveShared b2 false', `${this.published.at(-1).type} ${this.published.at(-1).id} ${this.published.at(-1).shared}`)
  }

  async testAStoppedDriveCanBeSharedAgain() {
    const drives = await this.sharing({ shared: true, writable: true })
    await drives.stopSharing(null)
    Assert.equals('false read-only', `${drives.help.shared} ${drives.access}`)
  }

  async testHelpIsHiddenFirst() {
    this.serverClient = { getDrives: async () => [] }
    Assert.equals(false, this.construct(DriveService).showHelp)
  }

  async testExplainingShowsTheHelp() {
    Assert.equals(true, (await this.explained('HAVEN', '/Volumes/HAVEN')).showHelp)
  }

  async testHelpNamesTheDrive() {
    Assert.equals('HAVEN', (await this.explained('HAVEN', '/Volumes/HAVEN')).help.name)
  }

  async testExplainingTellsTheOtherParts() {
    await this.explained('HAVEN', '/Volumes/HAVEN')
    Assert.equals('b2', this.published[0].id)
  }

  async testCloseHidesTheHelp() {
    const drives = await this.explained('HAVEN', '/Volumes/HAVEN')
    drives.closeHelp(null)
    Assert.equals(false, drives.showHelp)
  }

  async testOpeningAPlaceHidesTheHelp() {
    const drives = await this.explained('HAVEN', '/Volumes/HAVEN')
    await drives.placeShown({ place: { drive: 'd1', driveName: 'Backup', path: '' }, back: [], forward: [] })
    Assert.equals(false, drives.showHelp)
  }

  static ANVIL = { id: 'c3', name: 'ANVIL', drive: 'c3', drive_name: 'ANVIL', total_bytes: 100, free_bytes: 50, shared: true }
  static MIRROR = { id: 'pair-1', title: 'Photos → Backup', driveId: 'a1', driveName: 'Photos', bucketId: 'bucket-x1', bucketName: 'Backup', stateText: 'Up to date', detailText: '', tone: 'good', paused: false, canApprove: false, canConfirm: false, canRestore: false }

  async listed() {
    this.serverClient = { getDrives: async () => [DriveServiceTest.PHOTOS, DriveServiceTest.HAVEN, DriveServiceTest.ANVIL] }
    const drives = this.construct(DriveService)
    await drives.load()
    return drives
  }

  async testAMirroredDriveCarriesItsMirror() {
    const drives = await this.listed()
    drives.mirrorMarks({ rows: [DriveServiceTest.MIRROR] })
    Assert.equals('Up to date', drives.whole[0].mirror.stateText)
  }

  async testAMirroredDriveIsMarked() {
    const drives = await this.listed()
    drives.mirrorMarks({ rows: [DriveServiceTest.MIRROR] })
    Assert.equals(true, drives.rows[0].mirrored)
  }

  async testAMirroredDriveCannotStartAnother() {
    const drives = await this.listed()
    drives.mirrorMarks({ rows: [DriveServiceTest.MIRROR] })
    Assert.equals(false, drives.rows[0].canMirror)
  }

  async testASharedDriveCanStartAMirror() {
    Assert.equals(true, (await this.listed()).rows[2].canMirror)
  }

  async testADriveThatIsNotSharedCannotStartAMirror() {
    Assert.equals(false, (await this.listed()).rows[1].canMirror)
  }

  async testMarksBeforeTheDrivesAreKept() {
    this.serverClient = { getDrives: async () => [DriveServiceTest.PHOTOS] }
    const drives = this.construct(DriveService)
    drives.mirrorMarks({ rows: [DriveServiceTest.MIRROR] })
    await drives.load()
    Assert.equals(true, drives.rows[0].mirrored)
  }

  static MUSIC = { ...DriveServiceTest.VAULT, id: 'mine-c3', drive: 'c3', drive_name: 'Music' }

  async person(space) {
    const service = await this.greeted([DriveServiceTest.VAULT, DriveServiceTest.COMMON, DriveServiceTest.MUSIC])
    this.serverClient.getSpace = async () => space
    service.serverClient = this.serverClient
    return service
  }

  shown(drive) {
    return { place: { drive, driveName: '', path: '' }, back: [], forward: [] }
  }

  async testEveryDriveIsInTheListOnce() {
    const { choices, current } = await this.person()
    Assert.equals('Photos,Music a1', `${choices.map((choice) => choice.name).join()} ${current}`)
  }

  async testOnlyTheChosenDriveShowsItsPlaces() {
    const { homes, whole } = await this.person()
    Assert.equals('My files,Shared 0', `${homes.map((row) => row.name).join()} ${whole.length}`)
  }

  async testChoosingADriveOpensItsFiles() {
    const service = await this.person()
    service.chooseDrive({ target: { value: 'c3' } })
    Assert.equals('c3 mine-c3 1', `${service.current} ${this.published.at(-1).id} ${service.homes.length}`)
  }

  async testChoosingADriveThatIsNotSharedOffersToShareIt() {
    const service = await this.greeted([DriveServiceTest.PHOTOS, DriveServiceTest.HAVEN])
    service.chooseDrive({ target: { value: 'b2' } })
    Assert.equals('true HAVEN', `${service.showHelp} ${service.help.name}`)
  }

  async testTheListFollowsAnOpenedTab() {
    const service = await this.person()
    await service.placeShown(this.shown('mine-c3'))
    Assert.equals('c3 mine-c3', `${service.current} ${service.trashId}`)
  }

  async testABucketKeepsTheChosenDrive() {
    const service = await this.person()
    await service.placeShown(this.shown('bucket-x1'))
    Assert.equals('a1', service.current)
  }

  async testTheTrashOfSharedIsTheOwnTrash() {
    const service = await this.person()
    await service.placeShown(this.shown('shared-a1'))
    Assert.equals('mine-a1 My files', `${service.trashId} ${service.trashName}`)
  }

  async testAllFilesHasItsOwnTrash() {
    const service = await this.greeted([DriveServiceTest.VAULT, DriveServiceTest.PHOTOS])
    await service.placeShown(this.shown('a1'))
    Assert.equals('a1', service.trashId)
  }

  async testALimitShowsTheRoomThatIsUsed() {
    const service = await this.person({ used_bytes: 2000000, person_bytes: 8000000, file_bytes: null })
    await service.settled({ finished: 1 })
    Assert.equals('2.0 MB of 8.0 MB used', service.storage[0].text)
  }

  async testWithoutALimitTheRoomOfTheDriveShows() {
    const service = await this.person({ used_bytes: 2000000, person_bytes: null, file_bytes: null })
    await service.settled({ finished: 1 })
    Assert.equals('25 bytes free of 100 bytes', service.storage[0].text)
  }

  async testAnAdminCanSignInWhenADriveIsOpenForPeople() {
    Assert.equals(true, (await this.greeted([{ ...DriveServiceTest.PHOTOS, open: true }])).canSignIn)
  }

  async testNobodySignsInWhenNoDriveIsOpen() {
    Assert.equals(false, (await this.greeted([DriveServiceTest.PHOTOS])).canSignIn)
  }

  async testAnAdminWithTheirOwnFilesIsSignedIn() {
    const drives = [{ ...DriveServiceTest.VAULT, vault: false }, { ...DriveServiceTest.PHOTOS, open: true }]
    const { canSignIn, visitor } = await this.greeted(drives)
    Assert.equals('false admin', `${canSignIn} ${visitor}`)
  }

  async testTheFilesOfAPersonCannotBeMirrored() {
    const { rows } = await this.greeted([DriveServiceTest.COMMON])
    Assert.equals('shared false', `${rows[0].place} ${rows[0].canMirror}`)
  }

  async testAPersonSeesEveryDriveUnderItsName() {
    const { groups } = await this.person()
    Assert.equals('Photos 2,Music 1', groups.map((group) => `${group.title} ${group.rows.length}`).join())
  }

  async testOneDriveNeedsNoName() {
    const { groups } = await this.greeted([DriveServiceTest.VAULT, DriveServiceTest.COMMON])
    Assert.equals(' 2', groups.map((group) => `${group.title} ${group.rows.length}`).join())
  }

  async testAnAdminSeesThePlacesOfTheChosenDriveOnly() {
    const mine = { ...DriveServiceTest.VAULT, vault: false }
    const other = { ...mine, id: 'mine-c3', drive: 'c3', drive_name: 'Music' }
    const { groups } = await this.greeted([mine, other])
    Assert.equals('a1 ', groups.map((group) => `${group.id} ${group.title}`).join())
  }

  async testRecentAndTrashNameTheOpenDrive() {
    const service = await this.person()
    await service.placeShown(this.shown('mine-c3'))
    Assert.equals('Music', service.hereTitle)
  }
}
