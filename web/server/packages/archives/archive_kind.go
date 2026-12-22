package archives

import "strings"

type ArchiveKind struct{}

func (ArchiveKind) Zip() string {
	return "zip"
}

func (ArchiveKind) Tar() string {
	return "tar"
}

func (ArchiveKind) Gzip() string {
	return "gzip"
}

func (ArchiveKind) Bzip2() string {
	return "bzip2"
}

func (kinds ArchiveKind) endings() map[string]string {
	return map[string]string{
		".zip":     kinds.Zip(),
		".tar":     kinds.Tar(),
		".tar.gz":  kinds.Gzip(),
		".tgz":     kinds.Gzip(),
		".tar.bz2": kinds.Bzip2(),
		".tbz2":    kinds.Bzip2(),
	}
}

func (kinds ArchiveKind) Of(name string) string {
	return kinds.matching(strings.ToLower(name))
}

func (kinds ArchiveKind) matching(lower string) string {
	for ending, kind := range kinds.endings() {
		if strings.HasSuffix(lower, ending) {
			return kind
		}
	}
	return ""
}

func (kinds ArchiveKind) Opens(name string) bool {
	return kinds.Of(name) != ""
}
