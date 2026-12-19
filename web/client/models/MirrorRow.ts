export interface MirrorRow {
  id: string
  title: string
  driveId: string
  driveName: string
  bucketId: string
  bucketName: string
  stateText: string
  detailText: string
  tone: string
  paused: boolean
  canApprove: boolean
  canConfirm: boolean
  canRestore: boolean
}
