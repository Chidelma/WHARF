package remote

import "io"

type partPlan struct {
	smallest int64
}

func (partPlan) mostParts() int64 {
	return 10000
}

func (plan partPlan) partSize(size int64) int64 {
	return max(plan.smallest, (size+plan.mostParts()-1)/plan.mostParts(), 1)
}

func (plan partPlan) parts(source io.ReaderAt, size int64) []filePart {
	length := plan.partSize(size)
	parts := []filePart{}
	for offset := int64(0); offset < size; offset += length {
		parts = append(parts, filePart{source: source, offset: offset, length: min(length, size-offset)})
	}
	return parts
}
