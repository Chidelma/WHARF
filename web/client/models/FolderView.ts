export interface FolderView {
  path: string
  items: ItemView[]
  truncated: boolean
  read_only: boolean
  archive: boolean
  shares?: Record<string, ShareMark>
}
