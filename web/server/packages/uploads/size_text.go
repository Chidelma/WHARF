package uploads

import (
	"strconv"
	"strings"
)

type SizeText struct{}

func (SizeText) step() float64 {
	return 1000
}

func (SizeText) units() []string {
	return []string{"bytes", "KB", "MB", "GB", "TB"}
}

func (sizes SizeText) Of(bytes uint64) string {
	value, unit := sizes.scaled(float64(bytes), sizes.units())
	return strings.TrimSuffix(strconv.FormatFloat(value, 'f', 1, 64), ".0") + " " + unit
}

func (sizes SizeText) scaled(value float64, units []string) (float64, string) {
	for value >= sizes.step() && len(units) > 1 {
		value, units = value/sizes.step(), units[1:]
	}
	return value, units[0]
}
