export class ReplyUtils {
  /**
   * @param {() => Promise<unknown>} work
   * @returns {Promise<ServerReply>}
   */
  static of(work) {
    return ReplyUtils._attempt(work)
  }

  /**
   * @param {any} error
   * @param {string} otherwise
   * @returns {string}
   */
  static refusalOf(error, otherwise) {
    const refused = [403, 422].includes(ReplyUtils._statusOf(error))
    return [otherwise, ReplyUtils._failed(error).message][Number(refused)]
  }

  /**
   * @param {() => Promise<unknown>} work
   * @returns {Promise<ServerReply>}
   */
  static async _attempt(work) {
    try {
      await work()
      return { ok: true, status: 200, message: '', clashes: [] }
    } catch (error) {
      return ReplyUtils._failed(error)
    }
  }

  /**
   * @param {any} error
   * @returns {ServerReply}
   */
  static _failed(error) {
    const body = ReplyUtils._bodyOf(error)
    return {
      ok: false,
      status: ReplyUtils._statusOf(error),
      message: ReplyUtils._sentence(ReplyUtils._messageOf(body)),
      clashes: ReplyUtils._clashesOf(body),
    }
  }

  /**
   * @param {any} error
   * @returns {any}
   */
  static _bodyOf(error) {
    return error?.body ?? {}
  }

  /**
   * @param {any} error
   * @returns {number}
   */
  static _statusOf(error) {
    return error?.status ?? 0
  }

  /**
   * @param {any} body
   * @returns {string}
   */
  static _messageOf(body) {
    return body.message ?? 'the server did not answer'
  }

  /**
   * @param {any} body
   * @returns {string[]}
   */
  static _clashesOf(body) {
    return body.clashes ?? []
  }

  /**
   * @param {string} text
   * @returns {string}
   */
  static _sentence(text) {
    return `${text.charAt(0).toUpperCase()}${text.slice(1)}.`
  }
}
