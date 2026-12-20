export interface AppView {
  name: string
  drive: string
  drive_name: string
  connected: boolean
  writable: boolean
  access_key: string
  groups: string[]
  refused?: AppRefusal | null
  file_bytes?: number | null
  space_bytes?: number | null
}
