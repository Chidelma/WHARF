@Test(SignInTestSetup, {"partition":"tests"})
export default class SignInServiceTest {
  /** @type {SessionClient} */
  @Fake
  sessionClient
  /** @type {DocumentTitle} */
  @Fake
  documentTitle
  sent = []
  opened = []

  static refusal() {
    throw { status: 403, body: { message: 'the name or the password is not right' } }
  }

  async page(answer) {
    this.sent = []
    this.opened = []
    this.titles = []
    globalThis.location = { assign: (address) => this.opened.push(address) }
    const send = (kind) => async (body) => {
      this.sent.push(`${kind} ${body.name} ${body.password}`)
      return answer()
    }
    this.sessionClient = { getSession: async () => ({ name: '', admin: false, vaults_ready: true }), signIn: send('enter'), join: send('join') }
    this.documentTitle = { set: (title) => this.titles.push(title) }
    const page = this.construct(SignInService)
    await page.initialize()
    page.typeField({ target: { value: 'Ada' } }, 'name')
    page.typeField({ target: { value: 'correct horse' } }, 'password')
    return page
  }

  async entered(answer) {
    const page = await this.page(answer)
    await page.enter(null)
    return page
  }

  async joined(again) {
    const page = await this.page(() => undefined)
    page.typeField({ target: { value: again } }, 'again')
    await page.join(null)
    return page
  }

  async testTheTabSaysSignIn() {
    await this.page(() => undefined)
    Assert.equals('Sign in - Sluice', this.titles.join())
  }

  async testNewPeopleMayJoinWhenVaultsAreReady() {
    Assert.equals(true, (await this.page(() => undefined)).vaultsReady)
  }

  async testSigningInSendsTheNameAndPassword() {
    await this.entered(() => undefined)
    Assert.equals('enter Ada correct horse', this.sent.join())
  }

  async testSigningInOpensTheFiles() {
    await this.entered(() => undefined)
    Assert.equals('/', this.opened.join())
  }

  async testAWrongPasswordShowsTheReason() {
    const page = await this.entered(SignInServiceTest.refusal)
    Assert.equals('The name or the password is not right.', page.notice)
  }

  async testAWrongPasswordOpensNothing() {
    await this.entered(SignInServiceTest.refusal)
    Assert.equals(0, this.opened.length)
  }

  async testJoiningOpensTheVault() {
    await this.joined('correct horse')
    Assert.equals('join Ada correct horse > /', `${this.sent.join()} > ${this.opened.join()}`)
  }

  async testTwoDifferentPasswordsAreNotSent() {
    const page = await this.joined('correct house')
    Assert.equals('0 The two passwords are not the same.', `${this.sent.length} ${page.notice}`)
  }

  async testChangingTheFormKeepsOnlyTheName() {
    const page = await this.page(() => undefined)
    page.choose(null, true)
    Assert.equals('true {"name":"Ada","password":"","again":""}', `${page.joining} ${JSON.stringify(page.form)}`)
  }

  async testTheServerSaysWhyAVaultCannotBeMade() {
    await this.page(() => undefined)
    this.sessionClient.getSession = async () => ({ name: '', admin: false, vaults_ready: false, network: false, problem: 'this visit has no name' })
    const page = this.construct(SignInService)
    await page.initialize()
    Assert.equals('This visit has no name.', page.closed)
  }

  async testAPersonIsNotSentToTheDrives() {
    Assert.equals(false, (await this.page(() => undefined)).admin)
  }

  async testAnAdminCanGoBackToTheDrives() {
    await this.page(() => undefined)
    this.sessionClient.getSession = async () => ({ name: '', admin: true, vaults_ready: true, network: false, problem: '' })
    const page = this.construct(SignInService)
    await page.initialize()
    Assert.equals(true, page.admin)
  }
}
