export interface JobRow {
  id: number
  title: string
  doneBytes: number
  totalBytes: number
  stateText: string
  running: boolean
}
