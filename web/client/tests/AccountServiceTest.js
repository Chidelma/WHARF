@Test(AccountTestSetup, {"partition":"tests"})
export default class AccountServiceTest {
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
    globalThis.location = { assign: (address) => this.opened.push(address) }
    this.sessionClient = {
      getSession: async () => ({ name: 'Ada', admin: false, vaults_ready: true }),
      signOut: async () => answer(),
      changePassword: async (body) => {
        this.sent.push(body)
        return answer()
      },
    }
    this.documentTitle = { set: () => undefined }
    const page = this.construct(AccountService)
    await page.initialize()
    return page
  }

  async changed(again, answer) {
    const page = await this.page(answer)
    page.typeField({ target: { value: 'old word' } }, 'old')
    page.typeField({ target: { value: 'new word' } }, 'fresh')
    page.typeField({ target: { value: again } }, 'again')
    await page.changePassword(null)
    return page
  }

  async testShowsTheName() {
    Assert.equals('Ada', (await this.page(() => undefined)).name)
  }

  async testSendsTheOldAndTheNewPassword() {
    await this.changed('new word', () => undefined)
    Assert.equals('[{"old_password":"old word","new_password":"new word"}]', JSON.stringify(this.sent))
  }

  async testAChangedPasswordEmptiesTheForm() {
    const page = await this.changed('new word', () => undefined)
    Assert.equals('true {"old":"","fresh":"","again":""}', `${page.saved.startsWith('Your password is changed')} ${JSON.stringify(page.form)}`)
  }

  async testTwoDifferentNewPasswordsAreNotSent() {
    const page = await this.changed('other', () => undefined)
    Assert.equals('0 The two new passwords are not the same.', `${this.sent.length} ${page.notice}`)
  }

  async testAWrongOldPasswordShowsTheReason() {
    const page = await this.changed('new word', AccountServiceTest.refusal)
    Assert.equals('The name or the password is not right.', page.notice)
  }

  async testSigningOutOpensTheSignInPage() {
    const page = await this.page(() => undefined)
    await page.signOut(null)
    Assert.equals('/signin', this.opened.join())
  }

  async testAFailedSignOutStaysHere() {
    const page = await this.page(AccountServiceTest.refusal)
    await page.signOut(null)
    Assert.equals(0, this.opened.length)
  }

  async testAPersonFromTheNetworkHasNoPassword() {
    await this.page(() => undefined)
    this.sessionClient.getSession = async () => ({ name: 'ada', admin: false, vaults_ready: false, network: true, problem: '' })
    const page = this.construct(AccountService)
    await page.initialize()
    Assert.equals('ada true', `${page.name} ${page.network}`)
  }
}
