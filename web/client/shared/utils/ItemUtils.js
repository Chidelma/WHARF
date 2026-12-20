import { KindUtils } from '/shared/utils/KindUtils.js'
import { PreviewUtils } from '/shared/utils/PreviewUtils.js'
import { SizeUtils } from '/shared/utils/SizeUtils.js'
import { UploadUtils } from '/shared/utils/UploadUtils.js'

export class ItemUtils {
  /**
   * @param {ItemRow[]} rows
   * @param {string[]} names
   * @returns {ItemRow[]}
   */
  static marked(rows, names) {
    return rows.map((row) => ({ ...row, selected: names.includes(row.name) }))
  }

  /**
   * @param {string[]} names
   * @param {string} name
   * @param {Event | null} event
   * @returns {string[]}
   */
  static chosenNames(names, name, event) {
    return ItemUtils._chooser(ItemUtils._adding(event))(names, name)
  }

  /**
   * @param {string[]} names
   * @param {string} name
   * @returns {string[]}
   */
  static menuNames(names, name) {
    return [[name], names][Number(names.includes(name))]
  }

  /**
   * @param {string[]} names
   * @param {ItemRow[]} rows
   * @returns {string[]}
   */
  static present(names, rows) {
    return names.filter((name) => rows.some((row) => row.name === name))
  }

  /**
   * @param {string} folder
   * @param {string[]} names
   * @returns {string[]}
   */
  static pathsOf(folder, names) {
    return names.map((name) => [folder, name].filter(Boolean).join(ItemUtils._separator()))
  }

  /**
   * @param {string} path
   * @returns {Crumb[]}
   */
  static crumbsOf(path) {
    const parts = path.split(ItemUtils._separator()).filter(Boolean)
    return parts.map((name, index) => ItemUtils._crumb(parts, name, index))
  }

  /**
   * @param {ItemRow[]} rows
   * @param {string} name
   * @returns {ItemRow | null}
   */
  static find(rows, name) {
    return ItemUtils._orNull(rows.find((row) => row.name === name))
  }

  /**
   * @param {Place | null} place
   * @param {string} name
   * @param {boolean} folder
   * @returns {Place | null}
   */
  static folderTarget(place, name, folder) {
    return ItemUtils._insideWhen(ItemUtils._opens(place, folder), place, name)
  }

  /**
   * @param {string} key
   * @param {Place | null} place
   * @param {string} name
   * @param {boolean} folder
   * @returns {Place | null}
   */
  static enterTarget(key, place, name, folder) {
    return ItemUtils._insideWhen(ItemUtils._opens(place, ItemUtils._enterOnFolder(key, folder)), place, name)
  }

  /**
   * @param {Place | null} place
   * @param {string} path
   * @returns {Place | null}
   */
  static at(place, path) {
    return ItemUtils._withPath(place, path)
  }

  /**
   * @param {Place[]} stack
   * @param {Place | null | undefined} place
   * @returns {Place[]}
   */
  static pushed(stack, place) {
    return stack.concat(ItemUtils._listOf(place))
  }

  /**
   * @param {Place | null} place
   * @param {string} path
   * @returns {boolean}
   */
  static isShowing(place, path) {
    return place?.path === path
  }

  /**
   * @param {number} count
   * @returns {string}
   */
  static countText(count) {
    return ItemUtils._countWords(count)
  }

  /** @returns {string} */
  static _separator() {
    return '/'
  }

  /**
   * @param {Event | null} event
   * @returns {boolean}
   */
  static _adding(event) {
    const keys = /** @type {MouseEvent | null} */ (event)
    return Boolean(keys?.metaKey || keys?.ctrlKey)
  }

  /**
   * @param {boolean} adding
   * @returns {(names: string[], name: string) => string[]}
   */
  static _chooser(adding) {
    return adding ? ItemUtils._toggled : ItemUtils._only
  }

  /**
   * @param {string[]} names
   * @param {string} name
   * @returns {string[]}
   */
  static _toggled(names, name) {
    return names.includes(name) ? names.filter((other) => other !== name) : [...names, name]
  }

  /**
   * @param {string[]} names
   * @param {string} name
   * @returns {string[]}
   */
  static _only(names, name) {
    return [name].filter(Boolean)
  }

  /**
   * @param {ItemView} item
   * @param {string} parent
   * @param {string} drive
   * @returns {ItemRow}
   */
  static rowOf(item, parent, drive) {
    const folder = item.kind === 'folder'
    const kind = KindUtils.of(item.name, folder)
    const path = [parent, item.name].filter(Boolean).join(ItemUtils._separator())
    const preview = PreviewUtils.kindOf(item.name, folder)
    return {
      name: item.name,
      path,
      preview,
      thumbnail: PreviewUtils.hasThumbnail(preview, item.size_bytes),
      fileUrl: PreviewUtils.fileUrl(drive, path),
      downloadUrl: PreviewUtils.downloadUrl(drive, path, folder),
      dropZone: UploadUtils.zoneOf(drive, [parent, path][Number(folder)]),
      selected: false,
      folder,
      opens: [folder, item.opens].some(Boolean),
      kindText: kind.text,
      icon: kind.icon,
      iconPath: KindUtils.pathOf(kind.icon),
      sizeBytes: item.size_bytes,
      modifiedSeconds: ItemUtils._secondsOf(item),
      sizeText: ItemUtils._sizeText(item, folder),
      modifiedText: ItemUtils._dateText(item.modified_seconds),
      shareText: '',
      canVersion: false,
    }
  }

  /**
   * @param {ItemView} item
   * @returns {number}
   */
  static _secondsOf(item) {
    return item.modified_seconds ?? 0
  }

  /**
   * @param {string[]} parts
   * @param {string} name
   * @param {number} index
   * @returns {Crumb}
   */
  static _crumb(parts, name, index) {
    return { name, path: parts.slice(0, index + 1).join(ItemUtils._separator()) }
  }

  /**
   * @param {ItemRow | undefined} row
   * @returns {ItemRow | null}
   */
  static _orNull(row) {
    return row ?? null
  }

  /**
   * @param {Place | null} place
   * @param {boolean} folder
   * @returns {boolean}
   */
  static _opens(place, folder) {
    return folder && place !== null
  }

  /**
   * @param {string} key
   * @param {boolean} folder
   * @returns {boolean}
   */
  static _enterOnFolder(key, folder) {
    return folder && key === 'Enter'
  }

  /**
   * @param {boolean} opens
   * @param {Place | null} place
   * @param {string} name
   * @returns {Place | null}
   */
  static _insideWhen(opens, place, name) {
    return opens ? ItemUtils._inside(/** @type {Place} */ (place), name) : null
  }

  /**
   * @param {Place} place
   * @param {string} name
   * @returns {Place}
   */
  static _inside(place, name) {
    const parts = [place.path, name].filter(Boolean)
    return { ...place, path: parts.join(ItemUtils._separator()) }
  }

  /**
   * @param {Place | null} place
   * @param {string} path
   * @returns {Place | null}
   */
  static _withPath(place, path) {
    return place ? { ...place, path } : null
  }

  /**
   * @param {Place | null | undefined} place
   * @returns {Place[]}
   */
  static _listOf(place) {
    return place ? [place] : []
  }

  /**
   * @param {number} count
   * @returns {string}
   */
  static _countWords(count) {
    return count === 1 ? '1 item' : `${count} items`
  }

  /**
   * @param {ItemView} item
   * @param {boolean} folder
   * @returns {string}
   */
  static _sizeText(item, folder) {
    return folder ? '' : SizeUtils.of(item.size_bytes)
  }

  /**
   * @param {number | null} seconds
   * @returns {string}
   */
  static _dateText(seconds) {
    return seconds === null ? '' : new Date(seconds * 1000).toLocaleString()
  }
}
