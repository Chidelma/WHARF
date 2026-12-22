import (
	"net/http"

	"wharf/s3"
)

// @RequestRoute("/")
// @Public
type S3RootController struct{}

// @GetRoute
func (controller *S3RootController) GetBuckets(request *http.Request) *http.Response {
	return s3.OpenGateway().Buckets(request)
}

// @HeadRoute
func (controller *S3RootController) HeadBuckets(request *http.Request) *http.Response {
	return s3.OpenGateway().Buckets(request)
}
