export interface BucketRow {
  id: string
  name: string
  label: string
  detailText: string
  removable: boolean
  mirrored: boolean
  mirror: MirrorRow
}
