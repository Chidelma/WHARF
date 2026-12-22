import "wharf/release"

// @RequestRoute("/api/health")
// @Public
type HealthController struct {
}

// @GetRoute
func (controller *HealthController) GetHealth() HealthReport {
	found := release.Release{}
	return HealthReport{Status: found.Status(), Version: found.Version()}
}
