import (
	"net/http"

	"wharf/s3"
)

// @RequestRoute("/{bucket}")
// @Public
type S3BucketController struct{}

// @GetRoute
func (controller *S3BucketController) GetBucket(
	// @FromPath
	bucket string, request *http.Request) *http.Response {
	return s3.OpenGateway().Bucket(request)
}

// @HeadRoute
func (controller *S3BucketController) HeadBucket(
	// @FromPath
	bucket string, request *http.Request) *http.Response {
	return s3.OpenGateway().Bucket(request)
}

// @GetRoute("/{key...}")
func (controller *S3BucketController) GetObject(
	// @FromPath
	bucket string,
	// @FromPath
	key string, request *http.Request) *http.Response {
	return s3.OpenGateway().Object(request)
}

// @HeadRoute("/{key...}")
func (controller *S3BucketController) HeadObject(
	// @FromPath
	bucket string,
	// @FromPath
	key string, request *http.Request) *http.Response {
	return s3.OpenGateway().Object(request)
}
