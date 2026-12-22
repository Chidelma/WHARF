package preview

import (
	"mime"
	"path"
	"strings"
)

type ContentKind struct{}

func (ContentKind) unknown() string {
	return "application/octet-stream"
}

func (ContentKind) known() map[string]string {
	return map[string]string{
		".aac": "audio/aac", ".avif": "image/avif", ".bmp": "image/bmp", ".css": "text/css",
		".csv": "text/csv", ".flac": "audio/flac", ".gif": "image/gif", ".gz": "application/gzip",
		".heic": "image/heic", ".htm": "text/html", ".html": "text/html", ".ico": "image/x-icon",
		".jpeg": "image/jpeg", ".jpg": "image/jpeg", ".js": "text/javascript", ".json": "application/json",
		".log": "text/plain", ".m4a": "audio/m4a", ".m4v": "video/x-m4v", ".md": "text/markdown",
		".mjs": "text/javascript", ".mkv": "video/x-matroska", ".mov": "video/quicktime", ".mp3": "audio/mpeg",
		".mp4": "video/mp4", ".oga": "audio/ogg", ".ogg": "audio/ogg", ".ogv": "video/ogg",
		".opus": "audio/opus", ".pdf": "application/pdf", ".png": "image/png", ".svg": "image/svg+xml",
		".tar": "application/x-tar", ".tif": "image/tiff", ".tiff": "image/tiff", ".txt": "text/plain",
		".wav": "audio/wav", ".webm": "video/webm", ".webp": "image/webp", ".xml": "text/xml",
		".zip": "application/zip",
	}
}

func (kinds ContentKind) Of(name string) string {
	extension := strings.ToLower(path.Ext(name))
	essence, _, _ := strings.Cut(mime.TypeByExtension(extension), ";")
	return kinds.orElse(kinds.known()[extension], kinds.orElse(essence, kinds.unknown()))
}

func (ContentKind) orElse(kind string, other string) string {
	if kind == "" {
		return other
	}
	return kind
}
