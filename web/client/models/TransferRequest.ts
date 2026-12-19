export interface TransferRequest {
  action: 'move' | 'copy'
  paths: string[]
  to: string
  clash: 'ask' | 'replace' | 'keep_both' | 'skip'
}
