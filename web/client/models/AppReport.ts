export interface AppReport {
  address: string
  port: number
  guarded: boolean
  drives: AppDrive[]
  apps: AppView[]
}
