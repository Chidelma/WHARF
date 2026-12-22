package changes

import (
	"os"
	"path/filepath"
	"strconv"
	"strings"
)

type FreeName struct{}

func (FreeName) FirstNumber() int {
	return 2
}

func (names FreeName) InFolder(folder string, name string) string {
	return names.firstFree(folder, name, names.FirstNumber())
}

func (names FreeName) Candidate(name string, number int) string {
	stem, ending := names.parts(name)
	return stem + " " + strconv.Itoa(number) + ending
}

func (names FreeName) firstFree(folder string, name string, number int) string {
	for names.taken(folder, names.Candidate(name, number)) {
		number++
	}
	return names.Candidate(name, number)
}

func (FreeName) taken(folder string, name string) bool {
	_, err := os.Lstat(filepath.Join(folder, name))
	return err == nil
}

func (FreeName) parts(name string) (string, string) {
	index := strings.LastIndex(name, ".")
	if index <= 0 {
		return name, ""
	}
	return name[:index], name[index:]
}
