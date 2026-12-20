export interface DriveRow {
  id: string
  name: string
  path: string
  drive: string
  driveName: string
  place: string
  open: boolean
  shared: boolean
  writable: boolean
  spaceText: string
  usedBytes: number
  totalBytes: number
  mirrored: boolean
  canMirror: boolean
  mirror: MirrorRow
}
