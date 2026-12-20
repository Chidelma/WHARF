export class AddressUtils {
  /**
   * @param {string} text
   * @returns {string[]}
   */
  static listOf(text) {
    return text.split(/[\s,;]+/).filter((address) => address !== '')
  }

  /**
   * @param {string[]} addresses
   * @returns {string[]}
   */
  static shownOf(addresses) {
    return addresses.map((address) => address.replace(/(\/32|(?<=:.*)\/128)$/, ''))
  }
}
