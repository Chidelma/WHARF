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

// @PutRoute
// @Allow(S3Key)
func (controller *S3BucketController) PutBucket(
	// @FromPath
	bucket string, request *http.Request) *http.Response {
	return s3.OpenGateway().WriteBucket(request)
}

// @PostRoute
// @Allow(S3Key)
func (controller *S3BucketController) PostBucket(
	// @FromPath
	bucket string, request *http.Request) *http.Response {
	return s3.OpenGateway().WriteBucket(request)
}

// @DeleteRoute
// @Allow(S3Key)
func (controller *S3BucketController) DeleteBucket(
	// @FromPath
	bucket string, request *http.Request) *http.Response {
	return s3.OpenGateway().WriteBucket(request)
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

// @PutRoute("/{key...}")
// @Allow(S3Key)
func (controller *S3BucketController) PutObject(
	// @FromPath
	bucket string,
	// @FromPath
	key string,
	// @FromBodyFile
	body string, request *http.Request) *http.Response {
	return s3.OpenGateway().Put(request, body)
}

// @PostRoute("/{key...}")
// @Allow(S3Key)
func (controller *S3BucketController) PostObject(
	// @FromPath
	bucket string,
	// @FromPath
	key string,
	// @FromBodyFile
	body string, request *http.Request) *http.Response {
	return s3.OpenGateway().Post(request, body)
}

// @DeleteRoute("/{key...}")
// @Allow(S3Key)
func (controller *S3BucketController) DeleteObject(
	// @FromPath
	bucket string,
	// @FromPath
	key string, request *http.Request) *http.Response {
	return s3.OpenGateway().Delete(request)
}
