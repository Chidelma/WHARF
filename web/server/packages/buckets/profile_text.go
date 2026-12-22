package buckets

import (
	"os"
	"strings"
)

type profileText struct {
	header  func(string) string
	current string
	values  map[string]string
	names   map[string]bool
}

func readProfileText(path string, header func(string) string) profileText {
	text := profileText{header: header, values: map[string]string{}, names: map[string]bool{}}
	data, _ := os.ReadFile(path)
	text.takeAll(strings.Split(string(data), "\n"))
	return text
}

func (text *profileText) takeAll(lines []string) {
	for _, line := range lines {
		text.take(strings.TrimSpace(line))
	}
}

func (text *profileText) take(line string) {
	if strings.HasPrefix(line, "[") && strings.HasSuffix(line, "]") {
		text.enter(strings.TrimSpace(line[1 : len(line)-1]))
		return
	}
	text.keep(line)
}

func (text *profileText) enter(section string) {
	text.current = text.header(section)
	text.names[text.current] = true
}

func (text *profileText) keep(line string) {
	name, value, found := strings.Cut(line, "=")
	key := text.current + "\n" + strings.TrimSpace(name)
	value = strings.TrimSpace(value)
	if !found || value == "" || text.values[key] != "" {
		return
	}
	text.values[key] = value
}

func (text profileText) Value(profile string, key string) string {
	return text.values[profile+"\n"+key]
}
