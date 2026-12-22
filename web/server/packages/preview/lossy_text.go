package preview

import (
	"slices"
	"strings"
	"unicode/utf8"
)

type LossyText struct{}

func (LossyText) lowest() byte {
	return 0x80
}

func (LossyText) highest() byte {
	return 0xBF
}

func (lossy LossyText) Of(data []byte) string {
	var text strings.Builder
	for len(data) > 0 {
		data = lossy.next(&text, data)
	}
	return text.String()
}

func (lossy LossyText) next(text *strings.Builder, data []byte) []byte {
	letter, size := utf8.DecodeRune(data)
	if letter == utf8.RuneError && size == 1 {
		text.WriteRune(utf8.RuneError)
		return data[lossy.badLength(data):]
	}
	text.Write(data[:size])
	return data[size:]
}

func (LossyText) rows() []LeadRow {
	return []LeadRow{
		{First: 0xC2, Last: 0xDF, Need: 1, Low: 0x80, High: 0xBF},
		{First: 0xE0, Last: 0xE0, Need: 2, Low: 0xA0, High: 0xBF},
		{First: 0xE1, Last: 0xEC, Need: 2, Low: 0x80, High: 0xBF},
		{First: 0xED, Last: 0xED, Need: 2, Low: 0x80, High: 0x9F},
		{First: 0xEE, Last: 0xEF, Need: 2, Low: 0x80, High: 0xBF},
		{First: 0xF0, Last: 0xF0, Need: 3, Low: 0x90, High: 0xBF},
		{First: 0xF1, Last: 0xF3, Need: 3, Low: 0x80, High: 0xBF},
		{First: 0xF4, Last: 0xF4, Need: 3, Low: 0x80, High: 0x8F},
	}
}

func (lossy LossyText) badLength(data []byte) int {
	row := lossy.rowOf(data[0])
	return lossy.fitting(data, row.Need, row.Low, row.High)
}

func (lossy LossyText) rowOf(lead byte) LeadRow {
	rows := lossy.rows()
	index := slices.IndexFunc(rows, func(row LeadRow) bool { return row.Holds(lead) })
	if index < 0 {
		return LeadRow{}
	}
	return rows[index]
}

func (lossy LossyText) fitting(data []byte, need int, low byte, high byte) int {
	count := 1
	for count <= need && count < len(data) && data[count] >= low && data[count] <= high {
		count++
		low, high = lossy.lowest(), lossy.highest()
	}
	return count
}
