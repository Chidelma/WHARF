export interface SearchRequest {
  drive: string
  path: string
  query: string
  kind: string
  extensions: string
  after: number
  min_bytes: number
  max_bytes: number
}
