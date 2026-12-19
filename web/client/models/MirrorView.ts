export interface MirrorView {
  id: string
  drive_id: string
  drive_path: string
  drive_name: string
  bucket_id: string
  bucket_name: string
  bucket_text: string
  state: string
  detail: string
  done: number
  total: number
  paused: boolean
  last_synced_seconds: number | null
  uploaded: number
  deleted: number
  matched: number
  failed: number
  problems: string[]
  clashes: string[]
}
