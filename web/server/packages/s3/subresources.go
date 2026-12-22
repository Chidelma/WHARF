package s3

import "slices"

type Subresources struct{}

func (resources Subresources) Check(values map[string]string, unsupported []string) error {
	return resources.refused(values, unsupported)
}

func (Subresources) refused(values map[string]string, unsupported []string) error {
	asked := slices.ContainsFunc(unsupported, func(name string) bool {
		_, found := values[name]
		return found
	})
	if asked {
		return Faults{}.NotImplemented()
	}
	return nil
}
