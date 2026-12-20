export class RuleUtils {
  /**
   * @param {string} text
   * @returns {GroupRule[]}
   */
  static rulesOf(text) {
    return text.split(/[\s,;]+/).filter((from) => from !== '').map((from) => ({ from }))
  }

  /**
   * @param {GroupRule[]} rules
   * @returns {string[]}
   */
  static addressesOf(rules) {
    return rules.map((rule) => rule.from.replace(/(\/32|(?<=:.*)\/128)$/, ''))
  }
}
