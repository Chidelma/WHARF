export interface DriveRow {
  id: string
  name: string
  label: string
  kind: string
  path: string
  shared: boolean
  writable: boolean
  detailText: string
  spaceText: string
  usedBytes: number
  totalBytes: number
  home: boolean
  mirrored: boolean
  canMirror: boolean
  mirror: MirrorRow
}
