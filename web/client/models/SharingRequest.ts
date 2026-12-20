export interface SharingRequest {
  path: string
  everyone: string | null
  people: Record<string, string>
}
