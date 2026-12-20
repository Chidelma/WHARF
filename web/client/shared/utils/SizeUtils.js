export class SizeUtils {
  /**
   * @param {number} bytes
   * @returns {string}
   */
  static of(bytes) {
    const power = SizeUtils._powerOf(bytes)
    const amount = bytes / SizeUtils._step() ** power
    return `${SizeUtils._round(amount, power)} ${SizeUtils._units()[power]}`
  }

  /**
   * @param {string} gigabytes
   * @returns {number | null}
   */
  static bytesOf(gigabytes) {
    return SizeUtils._limitOf(Math.round(Number(gigabytes) * SizeUtils._gigabyte()))
  }

  /**
   * @param {number | null | undefined} bytes
   * @returns {string}
   */
  static gigabytesOf(bytes) {
    return SizeUtils._amountOf(bytes)
  }

  /**
   * @param {number} bytes
   * @returns {number | null}
   */
  static _limitOf(bytes) {
    return bytes > 0 ? bytes : null
  }

  /**
   * @param {number | null | undefined} bytes
   * @returns {string}
   */
  static _amountOf(bytes) {
    return bytes ? String(bytes / SizeUtils._gigabyte()) : ''
  }

  /** @returns {number} */
  static _gigabyte() {
    return SizeUtils._step() ** 3
  }

  /** @returns {string[]} */
  static _units() {
    return ['bytes', 'KB', 'MB', 'GB', 'TB', 'PB']
  }

  /** @returns {number} */
  static _step() {
    return 1000
  }

  /** @returns {number} */
  static _smallAmount() {
    return 10
  }

  /**
   * @param {number} bytes
   * @returns {number}
   */
  static _powerOf(bytes) {
    const power = Math.floor(Math.log10(Math.max(bytes, 1)) / Math.log10(SizeUtils._step()))
    return Math.min(power, SizeUtils._units().length - 1)
  }

  /**
   * @param {number} amount
   * @param {number} power
   * @returns {string}
   */
  static _round(amount, power) {
    return power === 0 ? String(amount) : amount.toFixed(SizeUtils._digitsOf(amount))
  }

  /**
   * @param {number} amount
   * @returns {number}
   */
  static _digitsOf(amount) {
    return amount < SizeUtils._smallAmount() ? 1 : 0
  }
}
