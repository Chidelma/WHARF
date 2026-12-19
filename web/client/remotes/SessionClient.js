@HTTPClient
export default class SessionClient {
  /** @returns {Promise<SessionView | void>} */
  @GetRequest("/api/session")
  async getSession() {}

  /**
   * @param {SignInRequest} body
   * @returns {Promise<void>}
   */
  @PostRequest("/api/session")
  async signIn(@RequestBody body) {}

  /** @returns {Promise<void>} */
  @DeleteRequest("/api/session")
  async signOut() {}

  /**
   * @param {SignInRequest} body
   * @returns {Promise<void>}
   */
  @PostRequest("/api/people")
  async join(@RequestBody body) {}

  /**
   * @param {PasswordRequest} body
   * @returns {Promise<void>}
   */
  @PostRequest("/api/session/password")
  async changePassword(@RequestBody body) {}
}
