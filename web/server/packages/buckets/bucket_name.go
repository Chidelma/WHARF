package buckets

import (
	"strings"

	"wharf/problem"
)

type BucketName struct{}

func (BucketName) shortest() int {
	return 3
}

func (BucketName) longest() int {
	return 63
}

func (BucketName) letters() string {
	return "abcdefghijklmnopqrstuvwxyz0123456789"
}

func (name BucketName) Check(text string) error {
	if !name.hasGoodLength(text) || !name.hasGoodLetters(text) || !name.hasGoodEnds(text) {
		return problem.Messages{}.BadBucketName(text)
	}
	return nil
}

func (name BucketName) hasGoodLength(text string) bool {
	return len(text) >= name.shortest() && len(text) <= name.longest()
}

func (name BucketName) hasGoodLetters(text string) bool {
	return strings.Trim(text, name.letters()+".-") == ""
}

func (name BucketName) hasGoodEnds(text string) bool {
	return strings.ContainsRune(name.letters(), rune(text[0])) && strings.ContainsRune(name.letters(), rune(text[len(text)-1]))
}
