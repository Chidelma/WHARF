@HTTPClient
export default class AppClient {
  /** @returns {Promise<AppReport | void>} */
  @GetRequest("/api/settings/apps")
  async getReport() {}

  /**
   * @param {AppRequest} body
   * @returns {Promise<AppKey | void>}
   */
  @PostRequest("/api/settings/apps")
  async add(@RequestBody body) {}

  /**
   * @param {string} app
   * @returns {Promise<AppKey | void>}
   */
  @PostRequest("/api/settings/apps/{app}/key")
  async renewKey(@PathVariable("app") app) {}

  /**
   * @param {string} app
   * @param {AppLimits} body
   * @returns {Promise<AppReport | void>}
   */
  @PostRequest("/api/settings/apps/{app}/limits")
  async setLimits(@PathVariable("app") app, @RequestBody body) {}

  /**
   * @param {string} app
   * @param {AppGroups} body
   * @returns {Promise<AppReport | void>}
   */
  @PostRequest("/api/settings/apps/{app}/groups")
  async setGroups(@PathVariable("app") app, @RequestBody body) {}

  /**
   * @param {string} group
   * @param {GroupRequest} body
   * @returns {Promise<AppReport | void>}
   */
  @PostRequest("/api/settings/groups/{group}")
  async saveGroup(@PathVariable("group") group, @RequestBody body) {}

  /**
   * @param {string} group
   * @returns {Promise<AppReport | void>}
   */
  @DeleteRequest("/api/settings/groups/{group}")
  async removeGroup(@PathVariable("group") group) {}

  /**
   * @param {string} app
   * @returns {Promise<AppReport | void>}
   */
  @DeleteRequest("/api/settings/apps/{app}")
  async remove(@PathVariable("app") app) {}
}
