export interface TransferRequest {
  action: 'move' | 'copy'
  from?: string
  paths: string[]
  to: string
  clash: 'ask' | 'replace' | 'keep_both' | 'skip'
}
