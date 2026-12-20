export class TrashUtils {
  /**
   * @param {TrashRecord[]} records
   * @returns {TrashRow[]}
   */
  static rowsOf(records) {
    return records.map(TrashUtils._rowOf).reverse()
  }

  /**
   * @param {TrashRecord} record
   * @returns {TrashRow}
   */
  static _rowOf(record) {
    const parts = record.path.split('/')
    return {
      id: record.id,
      name: parts.pop() ?? record.path,
      fromText: TrashUtils._fromText(parts),
      deletedText: new Date(record.deleted_seconds * 1000).toLocaleString(),
    }
  }

  /**
   * @param {string[]} parts
   * @returns {string}
   */
  static _fromText(parts) {
    return parts.length === 0 ? 'Top folder' : parts.join(' › ')
  }
}
