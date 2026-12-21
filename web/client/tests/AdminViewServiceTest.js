@Test(AdminViewTestSetup, {"partition":"tests"})
export default class AdminViewServiceTest {
  /** @type {SessionClient} */
  @Fake
  sessionClient
  sent = []
  opened = []

  static PERSON = { name: 'ada@example.com', admin: false, machine: false, can_sign_in: true, problem: '' }
  static IN_CONTAINER = { ...AdminViewServiceTest.PERSON, can_sign_in: false }
  static ADMIN_VIEW = { ...AdminViewServiceTest.PERSON, admin: true, machine: true }
  static COMPUTER_ONLY = { ...AdminViewServiceTest.ADMIN_VIEW, name: '' }
  static LISTED_ADMIN = { ...AdminViewServiceTest.PERSON, name: '', admin: true }

  static refusal() {
    throw { status: 500, body: { message: 'the server did not answer' } }
  }

  async view(session, answer = () => undefined) {
    this.sent = []
    this.opened = []
    globalThis.location = { assign: (address) => this.opened.push(address) }
    const signOut = async () => {
      this.sent.push('out')
      return answer()
    }
    this.sessionClient = { getSession: async () => session, signOut }
    const view = this.construct(AdminViewService)
    await view.initialize()
    return view
  }

  async testAPersonSeesTheButton() {
    Assert.equals(true, (await this.view(AdminViewServiceTest.PERSON)).canOpen)
  }

  async testNoButtonWhenTheServerCannotCheckTheLogin() {
    Assert.equals(false, (await this.view(AdminViewServiceTest.IN_CONTAINER)).canOpen)
  }

  async testAnAdminSeesNoButton() {
    Assert.equals(false, (await this.view(AdminViewServiceTest.LISTED_ADMIN)).canOpen)
  }

  async testNoButtonWithoutAnAnswer() {
    Assert.equals(false, (await this.view(undefined)).canOpen)
  }

  async testThePersonInTheAdminViewCanLeave() {
    Assert.equals(true, (await this.view(AdminViewServiceTest.ADMIN_VIEW)).canLeave)
  }

  async testAPersonCannotLeave() {
    Assert.equals(false, (await this.view(AdminViewServiceTest.PERSON)).canLeave)
  }

  async testTheComputerLoginAloneHasNoLeaveButton() {
    Assert.equals(false, (await this.view(AdminViewServiceTest.COMPUTER_ONLY)).canLeave)
  }

  async testLeavingSignsOut() {
    const view = await this.view(AdminViewServiceTest.ADMIN_VIEW)
    await view.leave(null)
    Assert.equals('out', this.sent.join())
  }

  async testLeavingOpensTheDrivesAgain() {
    const view = await this.view(AdminViewServiceTest.ADMIN_VIEW)
    await view.leave(null)
    Assert.equals('/', this.opened.join())
  }

  async testAFailedLeaveStaysAndSaysWhy() {
    const view = await this.view(AdminViewServiceTest.ADMIN_VIEW, AdminViewServiceTest.refusal)
    await view.leave(null)
    Assert.equals('', this.opened.join())
    Assert.equals(true, view.notice !== '')
  }
}
