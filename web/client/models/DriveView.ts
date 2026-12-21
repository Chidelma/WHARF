export interface DriveView {
  id: string
  name: string
  path: string
  drive: string
  drive_name: string
  open?: boolean
  total_bytes: number | null
  free_bytes: number | null
  shared: boolean
  writable: boolean
  vault?: boolean
  place?: 'mine' | 'shared'
  machine?: boolean
}
