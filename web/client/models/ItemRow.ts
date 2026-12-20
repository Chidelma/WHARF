export interface ItemRow {
  name: string
  path: string
  selected: boolean
  folder: boolean
  opens: boolean
  kindText: string
  icon: string
  iconPath: string
  preview: 'image' | 'video' | 'audio' | 'pdf' | 'text' | 'none'
  thumbnail: boolean
  fileUrl: string
  downloadUrl: string
  dropZone: string
  sizeBytes: number
  modifiedSeconds: number
  sizeText: string
  modifiedText: string
  shareText: string
  canVersion: boolean
}
