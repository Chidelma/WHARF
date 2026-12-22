export interface SharingManyRequest {
  paths: string[]
  everyone: string | null
  people: Record<string, string>
}
