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

  static session(machine, canSignIn) {
    return { name: '', admin: machine, machine, can_sign_in: canSignIn, problem: '' }
  }

  async page(answer, session = SignInServiceTest.session(false, true)) {
    this.sent = []
    this.opened = []
    this.titles = []
    globalThis.location = { assign: (address) => this.opened.push(address) }
    const signIn = async (body) => {
      this.sent.push(`${body.name} ${body.password}`)
      return answer()
    }
    const signOut = async () => {
      this.sent.push('out')
      return answer()
    }
    this.sessionClient = { getSession: async () => session, signIn, signOut }
    this.documentTitle = { set: (title) => this.titles.push(title) }
    const page = this.construct(SignInService)
    await page.initialize()
    page.typeField({ target: { value: 'kestrel' } }, 'name')
    page.typeField({ target: { value: 'the right word' } }, 'password')
    return page
  }

  async entered(answer) {
    const page = await this.page(answer)
    await page.enter(null)
    return page
  }

  async testTheTabSaysComputerLogin() {
    await this.page(() => undefined)
    Assert.equals('Computer login - Sluice', this.titles.join())
  }

  async testTheFormShowsWhenTheServerCanCheckTheLogin() {
    Assert.equals(true, (await this.page(() => undefined)).canSignIn)
  }

  async testTheFormIsHiddenInAContainer() {
    const page = await this.page(() => undefined, SignInServiceTest.session(false, false))
    Assert.equals(false, page.canSignIn)
  }

  async testSigningInSendsTheNameAndPassword() {
    await this.entered(() => undefined)
    Assert.equals('kestrel the right word', this.sent.join())
  }

  async testSigningInOpensTheDrives() {
    await this.entered(() => undefined)
    Assert.equals('/', this.opened.join())
  }

  async testThePasswordIsClearedAfterSending() {
    const page = await this.entered(() => undefined)
    Assert.equals('kestrel ', `${page.form.name} ${page.form.password}`)
  }

  async testAWrongPasswordShowsTheReason() {
    const page = await this.entered(SignInServiceTest.refusal)
    Assert.equals('The name or the password is not right.', page.notice)
  }

  async testAWrongPasswordOpensNothing() {
    await this.entered(SignInServiceTest.refusal)
    Assert.equals(0, this.opened.length)
  }

  async testASignedInAdminSeesTheSignOut() {
    const page = await this.page(() => undefined, SignInServiceTest.session(true, true))
    Assert.equals(true, page.signedIn)
  }

  async testSigningOutGoesBackToTheStart() {
    const page = await this.page(() => undefined, SignInServiceTest.session(true, true))
    await page.signOut(null)
    Assert.equals('out > /', `${this.sent.join()} > ${this.opened.join()}`)
  }
}
