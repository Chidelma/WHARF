export class UploadUtils {
  /**
   * @param {{ id: string, name: string, size: number, sha256: string }} file
   * @param {UploadTarget} target
   * @returns {UploadTask}
   */
  static taskOf(file, target) {
    return { id: file.id, name: file.name, size: file.size, sha256: file.sha256, drive: target.drive, path: target.path }
  }

  /**
   * @param {UploadTask} task
   * @param {string} name
   * @returns {UploadTask}
   */
  static named(task, name) {
    return { ...task, name: UploadUtils._nameOf(task, name) }
  }

  /**
   * @param {UploadTask} task
   * @param {string} name
   * @returns {string}
   */
  static _nameOf(task, name) {
    return name || task.name
  }

  /**
   * @param {string} zone
   * @returns {UploadTarget}
   */
  static targetOf(zone) {
    const parts = zone.split(UploadUtils._separator())
    return { drive: parts[0], path: parts.slice(1).join(UploadUtils._separator()) }
  }

  /**
   * @param {FolderWatch | null} place
   * @returns {UploadTarget}
   */
  static placeTarget(place) {
    const known = UploadUtils._knownPlace(place)
    return { drive: known.drive, path: known.path }
  }

  /**
   * @param {string} drive
   * @param {string} path
   * @returns {string}
   */
  static zoneOf(drive, path) {
    return `${drive}${UploadUtils._separator()}${path}`
  }

  /**
   * @param {UploadTask} task
   * @returns {UploadStart}
   */
  static startOf(task) {
    return { path: task.path, name: task.name, size: task.size, sha256: task.sha256 }
  }

  /**
   * @param {UploadTask} task
   * @param {string} rule
   * @returns {string}
   */
  static addressOf(task, rule) {
    const query = new URLSearchParams({ path: task.path, name: task.name, size: String(task.size), sha256: task.sha256, clash: rule })
    return `/api/drives/${encodeURIComponent(task.drive)}/uploads?${query}`
  }

  /**
   * @param {UploadTask[]} list
   * @returns {UploadTask | null}
   */
  static firstOf(list) {
    return UploadUtils._orNull(list[0])
  }

  /**
   * @param {UploadState | void} state
   * @param {string} remembered
   * @returns {UploadStep}
   */
  static stepOf(state, remembered) {
    const steps = [UploadUtils._failStep(), UploadUtils._clashStep(remembered), UploadUtils._sendStep(UploadUtils._ask())]
    return steps[UploadUtils._stepIndex(state)]
  }

  /**
   * @param {string} rule
   * @param {boolean} forAll
   * @returns {string}
   */
  static remembered(rule, forAll) {
    return ['', rule][Number(forAll)]
  }

  /**
   * @param {UploadFinished} finished
   * @param {number} tries
   * @param {number} most
   * @returns {'done' | 'retry' | 'failed'}
   */
  static outcomeOf(finished, tries, most) {
    const outcomes = /** @type {const} */ (['failed', 'retry', 'done'])
    return outcomes[UploadUtils._outcomeIndex(finished, tries < most)]
  }

  /**
   * @param {string} name
   * @param {UploadFinished} finished
   * @returns {string}
   */
  static problemOf(name, finished) {
    return `${name} was not uploaded: ${UploadUtils._reason(finished)}`
  }

  /**
   * @param {string} name
   * @param {string} refusal
   * @returns {string}
   */
  static uncheckedText(name, refusal) {
    return `${name} was not uploaded. ${refusal || 'Drop it on a folder of a drive you can change.'}`
  }

  /**
   * @param {BrowserCallFailed} failure
   * @param {string} notice
   * @returns {string}
   */
  static failureNotice(failure, notice) {
    return [notice, UploadUtils._filesProblem(failure)][Number(failure.api === 'files')]
  }

  /**
   * @param {number} count
   * @returns {string}
   */
  static waitingText(count) {
    const texts = ['', '1 file waiting to upload', `${count} files waiting to upload`]
    return texts[Math.min(count, texts.length - 1)]
  }

  /**
   * @param {UploadState | void} state
   * @returns {number}
   */
  static _stepIndex(state) {
    const sendIndex = 2
    return [0, sendIndex, 1][Number(Boolean(state)) + Number(Boolean(state?.clash))]
  }

  /**
   * @param {FolderWatch | null} place
   * @returns {UploadTarget}
   */
  static _knownPlace(place) {
    return place ?? { drive: '', path: '' }
  }

  /**
   * @param {UploadTask | undefined} task
   * @returns {UploadTask | null}
   */
  static _orNull(task) {
    return task ?? null
  }

  /** @returns {UploadStep} */
  static _failStep() {
    return { action: 'fail', rule: '' }
  }

  /**
   * @param {string} rule
   * @returns {UploadStep}
   */
  static _sendStep(rule) {
    return { action: 'send', rule }
  }

  /**
   * @param {string} remembered
   * @returns {UploadStep}
   */
  static _clashStep(remembered) {
    return [UploadUtils._sendStep(remembered), { action: 'ask', rule: '' }][Number(remembered === '')]
  }

  /**
   * @param {UploadFinished} finished
   * @param {boolean} triesLeft
   * @returns {number}
   */
  static _outcomeIndex(finished, triesLeft) {
    const retry = Number([UploadUtils._networkLost(finished), triesLeft].every(Boolean))
    const doneIndex = 2
    return [retry, doneIndex][Number(finished.status === UploadUtils._ok())]
  }

  /**
   * @param {UploadFinished} finished
   * @returns {boolean}
   */
  static _networkLost(finished) {
    return ['UPLOAD_NETWORK', 'DEADLINE'].includes(finished.error)
  }

  /**
   * @param {UploadFinished} finished
   * @returns {string | undefined}
   */
  static _reason(finished) {
    const message = UploadUtils._messageIn(finished.body)
    return [message, finished.error, `the server answered ${finished.status}`].find((text) => ![undefined, 'undefined', ''].includes(text))
  }

  /**
   * @param {string} body
   * @returns {string}
   */
  static _messageIn(body) {
    try {
      return String(JSON.parse(body).message)
    } catch {
      return ''
    }
  }

  /**
   * @param {BrowserCallFailed} failure
   * @returns {string}
   */
  static _filesProblem(failure) {
    return ['Files could not be read. Folders cannot be dropped yet: open the folder and drop the files in it.', failure.message][Number(failure.call !== 'drop')]
  }

  /** @returns {string} */
  static _separator() {
    return '/'
  }

  /** @returns {string} */
  static _ask() {
    return 'ask'
  }

  /** @returns {number} */
  static _ok() {
    return 200
  }
}
