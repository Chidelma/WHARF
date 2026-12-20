@Test(ActionTestSetup, {"partition":"tests"})
export default class ActionServiceTest {
  /** @type {ServerClient} */
  @Fake
  serverClient
  /** @type {JobClient} */
  @Fake
  jobClient
  /** @type {ApplicationEventPublisher} */
  @Fake
  applicationEventPublisher
  /** @type {string[]} */
  calls = []
  /** @type {any[]} */
  events = []

  static CLASH = { status: 409, body: { message: 'an item with this name is already there', clashes: ['beach.jpg'] } }
  static JOBS = {
    jobs: [
      { id: 1, title: 'Copying Photos', state: 'done', done_bytes: 7, total_bytes: 7, message: '' },
      { id: 2, title: 'Moving notes.txt', state: 'running', done_bytes: 500, total_bytes: 1000, message: '' },
    ],
  }
  static TRASHED = [{ id: 'abc', path: 'Photos/beach.jpg', folder: false, size_bytes: 3, deleted_seconds: 0 }]

  /** @param {string} name */
  record(name) {
    return async (...values) => {
      this.calls.push(`${name} ${JSON.stringify(values)}`)
      return { paths: [] }
    }
  }

  action() {
    this.calls = []
    this.serverClient = {
      newFolder: this.record('newFolder'),
      rename: this.record('rename'),
      trash: this.record('trash'),
      emptyTrash: this.record('emptyTrash'),
      transfer: this.record('transfer'),
      copy: this.record('copy'),
      restore: this.record('restore'),
      cancelJob: this.record('cancelJob'),
      clearJobs: this.record('clearJobs'),
      getTrash: async () => ActionServiceTest.TRASHED,
    }
    this.jobClient = {}
    this.events = []
    this.applicationEventPublisher = { publishEvent: (name, model) => this.events.push(model) }
    return this.construct(ActionService)
  }

  /** @param {string[]} focused */
  clickIn(focused) {
    const element = (place) => ({ focus: () => focused.push(place), select: () => focused.push(`select ${place}`) })
    return { view: { setTimeout: (work) => work(), document: { querySelector: element } } }
  }

  async testNewFolderSelectsTheName() {
    const focused = []
    this.action().startNewFolder(this.clickIn(focused), 'a1', 'Photos')
    Assert.equals('select .finder-dialog input', focused[0])
  }

  async testClosingGivesFocusBackToTheItem() {
    const focused = []
    this.action().closeDialog(this.clickIn(focused))
    Assert.equals('.finder-browser [aria-selected="true"]', focused[0])
  }

  async testNewFolderOpensTheDialog() {
    const action = this.action()
    action.startNewFolder(null, 'a1', 'Photos')
    Assert.equals('folder', action.dialog)
  }

  async testNewFolderHasAStartingName() {
    const action = this.action()
    action.startNewFolder(null, 'a1', 'Photos')
    Assert.equals('untitled folder', action.nameText)
  }

  async testNewFolderIsSent() {
    const action = this.action()
    action.startNewFolder(null, 'a1', 'Photos')
    action.typeName({ target: { value: ' 2027 ' } })
    await action.confirmName(null)
    Assert.equals('newFolder ["a1",{"path":"Photos","name":"2027"}]', this.calls[0])
  }

  async testDialogClosesAfterSuccess() {
    const action = this.action()
    action.startNewFolder(null, 'a1', '')
    await action.confirmName(null)
    Assert.equals('', action.dialog)
  }

  async testDialogStaysOpenOnError() {
    const action = this.action()
    action.startNewFolder(null, 'a1', '')
    action.serverClient.newFolder = async () => { throw ActionServiceTest.CLASH }
    await action.confirmName(null)
    Assert.equals('An item with this name is already there.', action.notice)
  }

  async testRenameStartsWithTheOldName() {
    const action = this.action()
    action.startRename(null, 'a1', ['Photos/beach.jpg'])
    Assert.equals('beach.jpg', action.nameText)
  }

  async testRenameIsSent() {
    const action = this.action()
    action.startRename(null, 'a1', ['Photos/beach.jpg'])
    action.typeName({ target: { value: 'sea.jpg' } })
    await action.confirmName(null)
    Assert.equals('rename ["a1",{"path":"Photos/beach.jpg","name":"sea.jpg"}]', this.calls[0])
  }

  async testRenameNeedsAChoice() {
    const action = this.action()
    action.startRename(null, 'a1', [])
    Assert.equals('', action.dialog)
  }

  async testTrashIsSent() {
    const action = this.action()
    await action.trash(null, 'a1', ['notes.txt'])
    Assert.equals('trash ["a1",{"paths":["notes.txt"]}]', this.calls[0])
  }

  async testCopyAllowsPaste() {
    const action = this.action()
    action.copy(null, 'a1', ['notes.txt'])
    Assert.equals(true, action.canPaste)
  }

  async testPasteSendsACopy() {
    const action = this.action()
    action.copy(null, 'a1', ['notes.txt'])
    await action.paste(null, 'a1', 'Backup')
    Assert.equals('transfer ["a1",{"action":"copy","paths":["notes.txt"],"to":"Backup","clash":"ask"}]', this.calls[0])
  }

  async testPasteAfterCutSendsAMove() {
    const action = this.action()
    action.cut(null, 'a1', ['notes.txt'])
    await action.paste(null, 'a1', 'Backup')
    Assert.equals(true, this.calls[0].includes('"action":"move"'))
  }

  async testPasteOnAnotherDriveNamesTheFirstDrive() {
    const action = this.action()
    action.copy(null, 'a1', ['notes.txt'])
    await action.paste(null, 'b2', 'Backup')
    Assert.equals('transfer ["b2",{"action":"copy","paths":["notes.txt"],"to":"Backup","clash":"ask","from":"a1"}]', this.calls[0])
  }

  async testPasteIntoABucketSendsACopy() {
    const action = this.action()
    action.copy(null, 'a1', ['notes.txt'])
    await action.paste(null, 'bucket-x1', 'Inbox')
    Assert.equals('copy [{"from":"a1","paths":["notes.txt"],"to":"bucket-x1","folder":"Inbox","clash":"ask"}]', this.calls[0])
  }

  async testPasteFromABucketSendsACopy() {
    const action = this.action()
    action.copy(null, 'bucket-x1', ['Photos'])
    await action.paste(null, 'a1', '')
    Assert.equals('copy [{"from":"bucket-x1","paths":["Photos"],"to":"a1","folder":"","clash":"ask"}]', this.calls[0])
  }

  async testPasteBetweenTwoBucketsDoesNothing() {
    const action = this.action()
    action.copy(null, 'bucket-x1', ['Photos'])
    await action.paste(null, 'bucket-y2', '')
    Assert.equals(0, this.calls.length)
  }

  async testCutIntoABucketKeepsTheOriginals() {
    const action = this.action()
    action.cut(null, 'a1', ['notes.txt'])
    await action.paste(null, 'bucket-x1', '')
    Assert.equals('Items were copied. Moving between a drive and a bucket keeps the originals.', action.notice)
  }

  async testCopyIntoABucketSaysNothingExtra() {
    const action = this.action()
    action.copy(null, 'a1', ['notes.txt'])
    await action.paste(null, 'bucket-x1', '')
    Assert.equals('', action.notice)
  }

  async testBucketClashWarnsAboutOverwriting() {
    const action = this.action()
    action.serverClient.copy = async () => { throw ActionServiceTest.CLASH }
    action.copy(null, 'a1', ['beach.jpg'])
    await action.paste(null, 'bucket-x1', '')
    Assert.equals('Replaced items in a bucket are overwritten and cannot be restored.', action.clashHint)
  }

  async testDriveClashSaysTrash() {
    const action = this.action()
    action.serverClient.copy = async () => { throw ActionServiceTest.CLASH }
    action.copy(null, 'bucket-x1', ['beach.jpg'])
    await action.paste(null, 'a1', '')
    Assert.equals("Replaced items go to the drive's Trash.", action.clashHint)
  }

  async testBucketClashChoiceIsSent() {
    const action = this.action()
    const copy = action.serverClient.copy
    action.serverClient.copy = async () => { throw ActionServiceTest.CLASH }
    action.copy(null, 'a1', ['beach.jpg'])
    await action.paste(null, 'bucket-x1', '')
    action.serverClient.copy = copy
    await action.chooseClash(null, 'replace')
    Assert.equals(true, this.calls[0].includes('"clash":"replace"'))
  }

  async testJobsSettlingIsAnnounced() {
    const action = this.action()
    action.listed(ActionServiceTest.JOBS)
    action.listed({ jobs: [] })
    Assert.equals(1, this.events[0].finished)
  }

  async testRunningJobsAreNotAnnounced() {
    const action = this.action()
    action.listed(ActionServiceTest.JOBS)
    action.listed(ActionServiceTest.JOBS)
    Assert.equals(0, this.events.length)
  }

  async testPasteShowsTransfers() {
    const action = this.action()
    action.copy(null, 'a1', ['notes.txt'])
    await action.paste(null, 'a1', 'Backup')
    Assert.equals(true, action.showJobs)
  }

  async testClashOpensTheClashDialog() {
    const action = this.action()
    action.serverClient.transfer = async () => { throw ActionServiceTest.CLASH }
    action.copy(null, 'a1', ['Photos/beach.jpg'])
    await action.paste(null, 'a1', 'Backup')
    Assert.equals('clash', action.dialog)
  }

  async testClashNamesAreShown() {
    const action = this.action()
    action.serverClient.transfer = async () => { throw ActionServiceTest.CLASH }
    action.copy(null, 'a1', ['Photos/beach.jpg'])
    await action.paste(null, 'a1', 'Backup')
    Assert.equals('beach.jpg', action.clashNames.join())
  }

  async testClashChoiceIsSent() {
    const action = this.action()
    const transfer = action.serverClient.transfer
    action.serverClient.transfer = async () => { throw ActionServiceTest.CLASH }
    action.copy(null, 'a1', ['Photos/beach.jpg'])
    await action.paste(null, 'a1', 'Backup')
    action.serverClient.transfer = transfer
    await action.chooseClash(null, 'keep_both')
    Assert.equals(true, this.calls[0].includes('"clash":"keep_both"'))
  }

  async testDropMovesDraggedItems() {
    const action = this.action()
    action.dragStart({ dataTransfer: null }, 'a1', ['notes.txt'], 'notes.txt')
    await action.drop({ altKey: false }, 'a1', 'Backup')
    Assert.equals(true, this.calls[0].includes('"action":"move","paths":["notes.txt"]'))
  }

  async testDropWithAltCopies() {
    const action = this.action()
    action.dragStart({ dataTransfer: null }, 'a1', ['notes.txt'], 'notes.txt')
    await action.drop({ altKey: true }, 'a1', 'Backup')
    Assert.equals(true, this.calls[0].includes('"action":"copy"'))
  }

  async testDragOfAnUnchosenItemTakesOnlyIt() {
    const action = this.action()
    action.dragStart({ dataTransfer: null }, 'a1', ['Photos'], 'notes.txt')
    await action.drop({ altKey: false }, 'a1', 'Backup')
    Assert.equals(true, this.calls[0].includes('"paths":["notes.txt"]'))
  }

  async testDropOverAFolderIsAllowed() {
    const action = this.action()
    action.dragStart({ dataTransfer: null }, 'a1', [], 'notes.txt')
    action.allowDrop(null)
    Assert.equals(true, action.dragging)
  }

  async testDeleteKeyTrashes() {
    const action = this.action()
    await action.keyOn({ key: 'Delete', metaKey: false, ctrlKey: false }, 'a1', '', ['notes.txt'])
    Assert.equals(true, this.calls[0].startsWith('trash'))
  }

  async testCommandCCopies() {
    const action = this.action()
    await action.keyOn({ key: 'c', metaKey: true, ctrlKey: false }, 'a1', '', ['notes.txt'])
    Assert.equals(true, action.canPaste)
  }

  async testOtherKeyDoesNothing() {
    const action = this.action()
    await action.keyOn({ key: 'q', metaKey: false, ctrlKey: false }, 'a1', '', ['notes.txt'])
    Assert.equals(0, this.calls.length)
  }

  async testJobsAreListedNewestFirst() {
    const action = this.action()
    action.listed(ActionServiceTest.JOBS)
    Assert.equals('Moving notes.txt', action.jobRows[0].title)
  }

  async testRunningJobsAreCounted() {
    const action = this.action()
    action.listed(ActionServiceTest.JOBS)
    Assert.equals(1, action.runningCount)
  }

  async testRunningJobShowsItsBytes() {
    const action = this.action()
    action.listed(ActionServiceTest.JOBS)
    Assert.equals('500 bytes of 1.0 KB', action.jobRows[0].stateText)
  }

  async testJobCanBeCancelled() {
    const action = this.action()
    await action.cancelJob(null, 2)
    Assert.equals('cancelJob [2]', this.calls[0])
  }

  async testFinishedJobsCanBeCleared() {
    const action = this.action()
    await action.clearJobs(null)
    Assert.equals('clearJobs []', this.calls[0])
  }

  async testTransfersPanelToggles() {
    const action = this.action()
    action.toggleJobs(null)
    Assert.equals(true, action.showJobs)
  }

  async testTrashIsListed() {
    const action = this.action()
    await action.openTrash(null, 'a1', 'Photos')
    Assert.equals('Photos', action.trashRows[0].fromText)
  }

  async testTrashPanelOpens() {
    const action = this.action()
    action.panelOpened({ panel: 'trash' })
    Assert.equals(true, action.showTrash)
  }

  async testRecentTakesThePlaceOfTheTrash() {
    const action = this.action()
    action.panelOpened({ panel: 'trash' })
    action.panelOpened({ panel: 'recent' })
    Assert.equals(false, action.showTrash)
  }

  async testTrashPanelCloses() {
    const action = this.action()
    action.panelOpened({ panel: 'trash' })
    action.closeTrash(null)
    Assert.equals(false, action.showTrash)
  }

  async testPutBackIsSent() {
    const action = this.action()
    await action.openTrash(null, 'a1', 'Photos')
    await action.restore(null, 'abc')
    Assert.equals('restore ["a1",{"ids":["abc"]}]', this.calls[0])
  }

  async testNoticeCanBeDismissed() {
    const action = this.action()
    action.notice = 'x'
    action.dismissNotice(null)
    Assert.equals('', action.notice)
  }

  async testDialogCanBeClosed() {
    const action = this.action()
    action.startNewFolder(null, 'a1', '')
    action.closeDialog(null)
    Assert.equals('', action.dialog)
  }

  async testOnlyTheOwnTrashCanBeEmptied() {
    const action = this.action()
    await action.openTrash(null, 'a1', 'Photos')
    const whole = action.canEmpty
    await action.openTrash(null, 'mine-a1', 'My files')
    Assert.equals('false true My files', `${whole} ${action.canEmpty} ${action.trashName}`)
  }

  async testEmptyingAsksFirst() {
    const action = this.action()
    await action.openTrash(null, 'mine-a1', 'My files')
    action.askEmpty(null, true)
    Assert.equals('true 0', `${action.askingEmpty} ${this.calls.length}`)
  }

  async testEmptyingTheTrashAsksTheServer() {
    const action = this.action()
    await action.openTrash(null, 'mine-a1', 'My files')
    await action.emptyTrash(null)
    Assert.equals('emptyTrash ["mine-a1"] false', `${this.calls.join()} ${action.askingEmpty}`)
  }
}
