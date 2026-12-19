class SignedInCalls {
  static _SERVER = '/api/'
  static _send = globalThis.fetch.bind(globalThis)

  static start() {
    globalThis.fetch = (address, options) => SignedInCalls._send(address, SignedInCalls._withCookie(address, options))
  }

  /**
   * @param {RequestInfo | URL} address
   * @param {RequestInit | undefined} options
   * @returns {RequestInit | undefined}
   */
  static _withCookie(address, options) {
    return SignedInCalls._isOurs(address) ? { ...options, credentials: 'same-origin' } : options
  }

  /**
   * @param {RequestInfo | URL} address
   * @returns {boolean}
   */
  static _isOurs(address) {
    const asked = new URL(SignedInCalls._textOf(address), location.href)
    return asked.origin === location.origin && asked.pathname.startsWith(SignedInCalls._SERVER)
  }

  /**
   * @param {RequestInfo | URL} address
   * @returns {string}
   */
  static _textOf(address) {
    return address instanceof Request ? address.url : String(address)
  }
}

SignedInCalls.start()
