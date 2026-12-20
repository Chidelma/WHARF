export interface FolderView {
  path: string
  items: ItemView[]
  truncated: boolean
  read_only: boolean
  shares?: Record<string, ShareMark>
}
