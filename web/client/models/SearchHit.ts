export interface SearchHit {
  query: string
  folder: string
  item: ItemView | null
  scanned: number
  done: boolean
  truncated: boolean
}
