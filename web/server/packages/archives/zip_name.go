package archives

import (
	"archive/zip"
	"strings"
)

type ZipName struct{}

func (ZipName) utf8Flag() uint16 {
	return 0x800
}

func (ZipName) firstHigh() int {
	return 0x80
}

func (ZipName) highLetters() []rune {
	return []rune("ÇüéâäàåçêëèïîìÄÅÉæÆôöòûùÿÖÜ¢£¥₧ƒáíóúñÑªº¿⌐¬½¼¡«»░▒▓│┤╡╢╖╕╣║╗╝╜╛┐└┴┬├─┼╞╟╚╔╩╦╠═╬╧╨╤╥╙╘╒╓╫╪┘┌█▄▌▐▀αßΓπΣσµτΦΘΩδ∞φε∩≡±≥≤⌠⌡÷≈°∙·√ⁿ²■\u00a0")
}

func (names ZipName) Of(file *zip.File) string {
	return names.decoded(file.Flags, file.Name)
}

func (names ZipName) decoded(flags uint16, raw string) string {
	if flags&names.utf8Flag() != 0 {
		return strings.ToValidUTF8(raw, "\uFFFD")
	}
	return names.fromOldCodes(raw)
}

func (names ZipName) fromOldCodes(raw string) string {
	letters := names.highLetters()
	var text strings.Builder
	for index := 0; index < len(raw); index++ {
		text.WriteRune(names.letterOf(letters, int(raw[index])))
	}
	return text.String()
}

func (names ZipName) letterOf(letters []rune, code int) rune {
	if code < names.firstHigh() {
		return rune(code)
	}
	return letters[code-names.firstHigh()]
}
