export interface ItemView {
  name: string
  kind: 'folder' | 'file'
  size_bytes: number
  modified_seconds: number | null
  hidden: boolean
  opens: boolean
}
