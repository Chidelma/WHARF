@HTTPClient
export default class ServerClient {
  /** @returns {Promise<HealthReport | void>} */
  @GetRequest("/api/health")
  async getHealth() {}

  /** @returns {Promise<DriveView[] | void>} */
  @GetRequest("/api/drives")
  async getDrives() {}

  /**
   * @param {string} drive
   * @param {ShareRequest} body
   * @returns {Promise<void>}
   */
  @PostRequest("/api/drives/{drive}/share")
  async shareDrive(@PathVariable("drive") drive, @RequestBody body) {}

  /**
   * @param {string} drive
   * @returns {Promise<void>}
   */
  @DeleteRequest("/api/drives/{drive}/share")
  async stopSharing(@PathVariable("drive") drive) {}

  /**
   * @param {string} drive
   * @param {string} path
   * @returns {Promise<FolderView | void>}
   */
  @GetRequest("/api/drives/{drive}/items")
  async getItems(@PathVariable("drive") drive, @RequestParam("path") path) {}

  /**
   * @param {string} drive
   * @param {string} path
   * @returns {Promise<TextView | void>}
   */
  @GetRequest("/api/drives/{drive}/text")
  async getText(@PathVariable("drive") drive, @RequestParam("path") path) {}

  /**
   * @param {string} drive
   * @param {NameRequest} body
   * @returns {Promise<PathsAnswer | void>}
   */
  @PostRequest("/api/drives/{drive}/folders")
  async newFolder(@PathVariable("drive") drive, @RequestBody body) {}

  /**
   * @param {string} drive
   * @param {NameRequest} body
   * @returns {Promise<PathsAnswer | void>}
   */
  @PostRequest("/api/drives/{drive}/rename")
  async rename(@PathVariable("drive") drive, @RequestBody body) {}

  /**
   * @param {string} drive
   * @param {PathsRequest} body
   * @returns {Promise<PathsAnswer | void>}
   */
  @PostRequest("/api/drives/{drive}/trash")
  async trash(@PathVariable("drive") drive, @RequestBody body) {}

  /**
   * @param {string} drive
   * @returns {Promise<TrashRecord[] | void>}
   */
  @GetRequest("/api/drives/{drive}/trash")
  async getTrash(@PathVariable("drive") drive) {}

  /**
   * @param {string} drive
   * @param {RestoreRequest} body
   * @returns {Promise<PathsAnswer | void>}
   */
  @PostRequest("/api/drives/{drive}/restore")
  async restore(@PathVariable("drive") drive, @RequestBody body) {}

  /**
   * @param {string} drive
   * @param {UploadStart} body
   * @returns {Promise<UploadState | void>}
   */
  @PostRequest("/api/drives/{drive}/uploads/check")
  async checkUpload(@PathVariable("drive") drive, @RequestBody body) {}

  /**
   * @param {string} drive
   * @param {TransferRequest} body
   * @returns {Promise<JobView | void>}
   */
  @PostRequest("/api/drives/{drive}/transfer")
  async transfer(@PathVariable("drive") drive, @RequestBody body) {}

  /**
   * @param {string} drive
   * @returns {Promise<RecentFile[] | void>}
   */
  @GetRequest("/api/recent")
  async getRecent(@RequestParam("drive") drive) {}

  /**
   * @param {string} drive
   * @returns {Promise<void>}
   */
  @DeleteRequest("/api/drives/{drive}/trash")
  async emptyTrash(@PathVariable("drive") drive) {}

  /**
   * @param {string} drive
   * @returns {Promise<SpaceView | void>}
   */
  @GetRequest("/api/drives/{drive}/space")
  async getSpace(@PathVariable("drive") drive) {}

  /**
   * @param {string} drive
   * @param {string} path
   * @returns {Promise<SharingView | void>}
   */
  @GetRequest("/api/drives/{drive}/sharing")
  async getSharing(@PathVariable("drive") drive, @RequestParam("path") path) {}

  /**
   * @param {string} drive
   * @param {SharingRequest} body
   * @returns {Promise<SharingView | void>}
   */
  @PostRequest("/api/drives/{drive}/sharing")
  async saveSharing(@PathVariable("drive") drive, @RequestBody body) {}

  /** @returns {Promise<BucketView[] | void>} */
  @GetRequest("/api/buckets")
  async getBuckets() {}

  /** @returns {Promise<BucketSettings | void>} */
  @GetRequest("/api/buckets/settings")
  async getBucketSettings() {}

  /** @returns {Promise<BucketView[] | void>} */
  @PostRequest("/api/buckets/refresh")
  async refreshBuckets() {}

  /**
   * @param {BucketForm} body
   * @returns {Promise<BucketView | void>}
   */
  @PostRequest("/api/buckets")
  async addBucket(@RequestBody body) {}

  /**
   * @param {string} bucket
   * @returns {Promise<void>}
   */
  @DeleteRequest("/api/buckets/{bucket}")
  async removeBucket(@PathVariable("bucket") bucket) {}

  /**
   * @param {CopyRequest} body
   * @returns {Promise<JobView | void>}
   */
  @PostRequest("/api/copy")
  async copy(@RequestBody body) {}

  /**
   * @param {number} job
   * @returns {Promise<JobView | void>}
   */
  @DeleteRequest("/api/jobs/{job}")
  async cancelJob(@PathVariable("job") job) {}

  /** @returns {Promise<JobList | void>} */
  @PostRequest("/api/jobs/clear")
  async clearJobs() {}

  /** @returns {Promise<MirrorList | void>} */
  @GetRequest("/api/mirrors")
  async getMirrors() {}

  /**
   * @param {MirrorForm} body
   * @returns {Promise<MirrorList | void>}
   */
  @PostRequest("/api/mirrors")
  async addMirror(@RequestBody body) {}

  /**
   * @param {string} mirror
   * @returns {Promise<MirrorList | void>}
   */
  @DeleteRequest("/api/mirrors/{mirror}")
  async removeMirror(@PathVariable("mirror") mirror) {}

  /**
   * @param {string} mirror
   * @returns {Promise<MirrorList | void>}
   */
  @PostRequest("/api/mirrors/{mirror}/sync")
  async syncMirror(@PathVariable("mirror") mirror) {}

  /**
   * @param {string} mirror
   * @returns {Promise<MirrorList | void>}
   */
  @PostRequest("/api/mirrors/{mirror}/allow-deletes")
  async allowMirrorDeletes(@PathVariable("mirror") mirror) {}

  /**
   * @param {string} mirror
   * @returns {Promise<MirrorList | void>}
   */
  @PostRequest("/api/mirrors/{mirror}/use-drive")
  async useMirrorDrive(@PathVariable("mirror") mirror) {}

  /**
   * @param {string} mirror
   * @param {PauseRequest} body
   * @returns {Promise<MirrorList | void>}
   */
  @PostRequest("/api/mirrors/{mirror}/pause")
  async pauseMirror(@PathVariable("mirror") mirror, @RequestBody body) {}

  /**
   * @param {string} mirror
   * @param {MirrorRestore} body
   * @returns {Promise<MirrorList | void>}
   */
  @PostRequest("/api/mirrors/{mirror}/restore")
  async restoreMirror(@PathVariable("mirror") mirror, @RequestBody body) {}
}
