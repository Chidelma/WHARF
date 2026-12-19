export interface JobView {
  id: number
  title: string
  state: 'running' | 'done' | 'failed' | 'cancelled'
  done_bytes: number
  total_bytes: number
  message: string
}
