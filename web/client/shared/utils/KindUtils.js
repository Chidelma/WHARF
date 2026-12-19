export class KindUtils {
  /**
   * @param {string} name
   * @param {boolean} folder
   * @returns {ItemKind}
   */
  static of(name, folder) {
    return [KindUtils._fileKind(name), KindUtils._folderKind()][Number(KindUtils._isPlainFolder(name, folder))]
  }

  /**
   * @param {string} icon
   * @returns {string}
   */
  static pathOf(icon) {
    return KindUtils._paths()[icon]
  }

  /**
   * @param {string[]} icons
   * @returns {string}
   */
  static extensionsOf(icons) {
    return icons.flatMap(KindUtils._extensionsFor).join(',')
  }

  /**
   * @param {string} icon
   * @returns {string[]}
   */
  static _extensionsFor(icon) {
    const space = KindUtils._space()
    return Object.values(KindUtils._kindsByIcon()[icon]).join(space).split(space)
  }

  /** @returns {string} */
  static _space() {
    return ' '
  }

  /**
   * @param {string} name
   * @param {boolean} folder
   * @returns {boolean}
   */
  static _isPlainFolder(name, folder) {
    return folder && KindUtils.extensionOf(name) !== 'sparsebundle'
  }

  /** @returns {ItemKind} */
  static _folderKind() {
    return { text: 'Folder', icon: 'folder' }
  }

  /**
   * @param {string} name
   * @returns {ItemKind}
   */
  static _fileKind(name) {
    const extension = KindUtils.extensionOf(name)
    return KindUtils._known()[extension] ?? KindUtils._unknown(extension)
  }

  /**
   * @param {string} name
   * @returns {string}
   */
  static extensionOf(name) {
    const parts = `.${name}`.split('.').slice(2)
    return [''].concat(parts).at(-1).toLowerCase()
  }

  /**
   * @param {string} extension
   * @returns {ItemKind}
   */
  static _unknown(extension) {
    const texts = ['File', `${extension.toUpperCase()} file`]
    return { text: texts[Number(extension !== '')], icon: 'file' }
  }

  /** @returns {Record<string, ItemKind>} */
  static _known() {
    const groups = Object.entries(KindUtils._kindsByIcon())
    const pairs = groups.flatMap(([icon, kinds]) => KindUtils._pairsOf(icon, kinds))
    return Object.fromEntries(pairs)
  }

  /**
   * @param {string} icon
   * @param {Record<string, string>} kinds
   * @returns {[string, ItemKind][]}
   */
  static _pairsOf(icon, kinds) {
    return Object.entries(kinds).flatMap(([text, extensions]) => extensions.split(KindUtils._space()).map((extension) => [extension, { text, icon }]))
  }

  /** @returns {Record<string, Record<string, string>>} */
  static _kindsByIcon() {
    return {
      image: { 'JPEG image': 'jpg jpeg', 'PNG image': 'png', 'GIF image': 'gif', 'WebP image': 'webp', 'HEIC image': 'heic', 'SVG image': 'svg', 'BMP image': 'bmp', 'TIFF image': 'tif tiff' },
      video: { 'MPEG-4 video': 'mp4 m4v', 'QuickTime movie': 'mov', 'Matroska video': 'mkv', 'WebM video': 'webm', 'AVI video': 'avi' },
      audio: { 'MP3 audio': 'mp3', 'MPEG-4 audio': 'm4a', 'WAV audio': 'wav', 'FLAC audio': 'flac', 'AAC audio': 'aac', 'Ogg audio': 'ogg' },
      pdf: { 'PDF document': 'pdf' },
      text: { 'Plain text': 'txt', 'Markdown text': 'md', 'Log file': 'log', 'CSV file': 'csv', 'Rich text': 'rtf', 'Word document': 'doc docx', 'Excel workbook': 'xls xlsx', 'PowerPoint deck': 'ppt pptx' },
      code: { 'JSON file': 'json', 'HTML page': 'html htm', 'CSS file': 'css', 'JavaScript file': 'js mjs', 'TypeScript file': 'ts', 'Rust file': 'rs', 'Python file': 'py', 'Shell script': 'sh zsh', 'TOML file': 'toml', 'YAML file': 'yaml yml' },
      archive: { 'ZIP archive': 'zip', 'Gzip archive': 'gz tgz', 'Tar archive': 'tar', '7-Zip archive': '7z', 'RAR archive': 'rar', 'Compressed archive': 'bz2 tbz2 xz txz zst tzst', 'Disk image': 'dmg iso img raw cdr sparseimage sparsebundle qcow2 vmdk vdi vhd vhdx' },
    }
  }

  /** @returns {Record<string, string>} */
  static _paths() {
    const page = 'M6 2h8l6 6v12a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2zm7 1.5V9h5.5z'
    return {
      folder: 'M2 6a2 2 0 0 1 2-2h5.2l2 2H20a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2z',
      file: page,
      image: `${page}M7 18h10l-3.2-4.3-2.4 3-1.6-2z`,
      video: `${page}M9.5 12.5v5.5l4.5-2.75z`,
      audio: `${page}M10 18.2a1.6 1.6 0 1 1 0-3.2c.2 0 .4 0 .6.1V11l4.4-1v1.6l-3 .7v4.4a1.6 1.6 0 0 1-2 1.5z`,
      pdf: `${page}M7 13h10v1.5H7zm0 3h7v1.5H7z`,
      text: `${page}M7 12h10v1.4H7zm0 2.8h10v1.4H7zm0 2.8h6V19H7z`,
      code: `${page}M10 12.5l-2.5 2.5 2.5 2.5 1-1-1.5-1.5 1.5-1.5zm4 0-1 1 1.5 1.5-1.5 1.5 1 1 2.5-2.5z`,
      archive: `${page}M11 11h2v1.5h-2zm0 2.5h2V15h-2zM10.5 16h3v3h-3z`,
    }
  }
}
