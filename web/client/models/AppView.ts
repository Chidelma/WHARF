export interface AppView {
  name: string
  drive_name: string
  connected: boolean
  writable: boolean
  access_key: string
  file_bytes?: number | null
  space_bytes?: number | null
}
