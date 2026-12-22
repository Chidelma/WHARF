export interface SharingView {
  everyone: 'view' | 'edit' | null
  people: Record<string, 'view' | 'edit'>
  names: string[]
  mixed: boolean
}
