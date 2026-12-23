package s3

type Proof struct {
	BodyHash string
	Chunks   *ChunkSigner
}
