import { PlaceUtils } from '/shared/utils/PlaceUtils.js'

export class ShareUtils {
  /**
   * @param {ItemRow[]} rows
   * @param {FolderView | void} folder
   * @returns {ItemRow[]}
   */
  static marked(rows, folder) {
    const marks = ShareUtils._marksOf(folder)
    return rows.map((row) => ({ ...row, ...ShareUtils._textsOf(row, marks[row.name]) }))
  }

  /**
   * @param {Place} place
   * @param {boolean} writable
   * @returns {string}
   */
  static rightText(place, writable) {
    const inside = [PlaceUtils.isShared(place.drive), place.path !== ''].every(Boolean)
    return ['', ShareUtils._levelText(writable)][Number(inside)]
  }

  /**
   * @param {SharingView} view
   * @returns {SharingRow[]}
   */
  static rowsOf(view) {
    return view.names.map((name) => ShareUtils._rowOf(view, name))
  }

  /**
   * @param {SharingRow[]} rows
   * @returns {Record<string, string>}
   */
  static peopleOf(rows) {
    return Object.fromEntries(rows.filter((row) => row.level !== '').map((row) => [row.name, row.level]))
  }

  /**
   * @param {FolderView | void} folder
   * @returns {Record<string, ShareMark>}
   */
  static _marksOf(folder) {
    return folder?.shares ?? {}
  }

  /**
   * @param {SharingView} view
   * @param {string} name
   * @returns {SharingRow}
   */
  static _rowOf(view, name) {
    return { name, level: view.people[name] ?? '' }
  }

  /**
   * @param {ItemRow} row
   * @param {ShareMark | undefined} mark
   * @returns {{ shareText: string, canVersion: boolean }}
   */
  static _textsOf(row, mark) {
    return mark ? ShareUtils._markTexts(row, mark) : { shareText: '', canVersion: false }
  }

  /**
   * @param {ItemRow} row
   * @param {ShareMark} mark
   * @returns {{ shareText: string, canVersion: boolean }}
   */
  static _markTexts(row, mark) {
    const canEdit = mark.level === 'edit'
    const own = ['Shared', 'Shared with everyone'][Number(mark.everyone)]
    const shareText = [`${ShareUtils._levelText(canEdit)} · ${mark.owner}`, own][Number(mark.owner === '')]
    return { shareText, canVersion: [mark.owner !== '', canEdit, !row.folder].every(Boolean) }
  }

  /**
   * @param {boolean} canEdit
   * @returns {string}
   */
  static _levelText(canEdit) {
    return ['Can view', 'Can edit'][Number(canEdit)]
  }
}
