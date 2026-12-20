export class PlaceUtils {
  /**
   * @param {string} place
   * @returns {boolean}
   */
  static isBucket(place) {
    return place.startsWith('bucket-')
  }

  /**
   * @param {string} place
   * @returns {boolean}
   */
  static isMine(place) {
    return place.startsWith('mine-')
  }

  /**
   * @param {string} place
   * @returns {boolean}
   */
  static isShared(place) {
    return place.startsWith('shared-')
  }

  /**
   * @param {string} from
   * @param {string} to
   * @returns {number}
   */
  static bucketsIn(from, to) {
    return [from, to].filter(PlaceUtils.isBucket).length
  }

  /**
   * @param {string} endpoint
   * @returns {string}
   */
  static hostOf(endpoint) {
    return endpoint.replace(/^https?:\/\//, '')
  }
}
