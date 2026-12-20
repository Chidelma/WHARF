@HTTPClient
export default class KeyClient {
  /** @returns {Promise<KeyView[] | void>} */
  @GetRequest("/api/settings/keys")
  async list() {}

  /**
   * @param {KeyRequest} body
   * @returns {Promise<NewKey | void>}
   */
  @PostRequest("/api/settings/keys")
  async add(@RequestBody body) {}

  /**
   * @param {string} key
   * @returns {Promise<KeyView[] | void>}
   */
  @DeleteRequest("/api/settings/keys/{key}")
  async remove(@PathVariable("key") key) {}
}
