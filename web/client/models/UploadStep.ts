export interface UploadStep {
  action: 'fail' | 'ask' | 'send'
  rule: string
}
