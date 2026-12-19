export class PageUtils {
  /** @param {string} address */
  static open(address) {
    globalThis.location?.assign(address)
  }
}
