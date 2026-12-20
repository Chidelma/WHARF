@HTTPClient
export default class PeopleClient {
  /** @returns {Promise<PeopleReport | void>} */
  @GetRequest("/api/settings")
  async getReport() {}

  /**
   * @param {string} drive
   * @param {PeopleDriveRequest} body
   * @returns {Promise<PeopleReport | void>}
   */
  @PostRequest("/api/settings/drives/{drive}")
  async setDrive(@PathVariable("drive") drive, @RequestBody body) {}

  /**
   * @param {PeopleLimits} body
   * @returns {Promise<PeopleReport | void>}
   */
  @PostRequest("/api/settings/limits")
  async setLimits(@RequestBody body) {}

  /**
   * @param {string} person
   * @param {AdminRequest} body
   * @returns {Promise<PeopleReport | void>}
   */
  @PostRequest("/api/settings/people/{person}/admin")
  async setAdmin(@PathVariable("person") person, @RequestBody body) {}

  /**
   * @param {string} person
   * @param {NewPasswordRequest} body
   * @returns {Promise<PeopleReport | void>}
   */
  @PostRequest("/api/settings/people/{person}/password")
  async setPassword(@PathVariable("person") person, @RequestBody body) {}

  /**
   * @param {string} person
   * @returns {Promise<PeopleReport | void>}
   */
  @DeleteRequest("/api/settings/people/{person}")
  async removePerson(@PathVariable("person") person) {}
}
