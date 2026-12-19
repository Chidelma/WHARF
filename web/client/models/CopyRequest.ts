export interface CopyRequest {
  from: string
  paths: string[]
  to: string
  folder: string
  clash: 'ask' | 'replace' | 'keep_both' | 'skip'
}
