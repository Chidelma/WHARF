package search

import (
	"slices"
	"strings"

	"wharf/browse"
)

type Filter struct {
	words      []string
	kind       string
	extensions []string
	after      uint64
	smallest   uint64
	largest    uint64
}

func (Filter) folderKind() string {
	return "folder"
}

func (Filter) fileKind() string {
	return "file"
}

func (Filter) mostLetters() int {
	return 255
}

func NewFilter(query Query) Filter {
	made := Filter{after: query.After, smallest: query.Smallest, largest: query.Largest}
	made.words = made.wordsOf(query.Text)
	made.kind = made.kindOf(query.Kind)
	made.extensions = made.extensionsOf(query.Extensions)
	return made
}

func (filter Filter) Empty() bool {
	return len(filter.words) == 0
}

func (filter Filter) Matches(item browse.ItemView) bool {
	return filter.fitsAll(item)
}

func (filter Filter) fitsAll(item browse.ItemView) bool {
	return filter.nameFits(item.Name) && filter.kindFits(item.Kind) && filter.extensionFits(item) &&
		filter.dateFits(item.ModifiedSeconds) && filter.smallestFits(item) && filter.largestFits(item)
}

func (filter Filter) wordsOf(text string) []string {
	letters := []rune(text)
	return strings.Fields(strings.ToLower(string(letters[:min(len(letters), filter.mostLetters())])))
}

func (filter Filter) kindOf(written string) string {
	if slices.Contains([]string{filter.folderKind(), filter.fileKind()}, written) {
		return written
	}
	return ""
}

func (Filter) extensionsOf(list string) []string {
	trimmed := []string{}
	for _, extension := range strings.Split(list, ",") {
		trimmed = append(trimmed, strings.ToLower(strings.TrimSpace(extension)))
	}
	return slices.DeleteFunc(trimmed, func(extension string) bool { return extension == "" })
}

func (filter Filter) nameFits(name string) bool {
	lower := strings.ToLower(name)
	return !slices.ContainsFunc(filter.words, func(word string) bool { return !strings.Contains(lower, word) })
}

func (filter Filter) kindFits(kind string) bool {
	return filter.kind == "" || filter.kind == kind
}

func (filter Filter) extensionFits(item browse.ItemView) bool {
	return len(filter.extensions) == 0 || filter.fileWith(item)
}

func (filter Filter) fileWith(item browse.ItemView) bool {
	return item.Kind == filter.fileKind() && slices.Contains(filter.extensions, filter.extensionOf(item.Name))
}

func (Filter) extensionOf(name string) string {
	dot := strings.LastIndex(name, ".")
	if dot <= 0 {
		return ""
	}
	return strings.ToLower(name[dot+1:])
}

func (filter Filter) dateFits(modified *int64) bool {
	return filter.after == 0 || (modified != nil && uint64(max(*modified, 0)) >= filter.after)
}

func (filter Filter) smallestFits(item browse.ItemView) bool {
	return filter.smallest == 0 || (item.Kind == filter.fileKind() && item.SizeBytes >= filter.smallest)
}

func (filter Filter) largestFits(item browse.ItemView) bool {
	return filter.largest == 0 || (item.Kind == filter.fileKind() && item.SizeBytes <= filter.largest)
}
