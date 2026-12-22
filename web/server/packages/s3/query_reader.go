package s3

import "strings"

type QueryReader struct{}

func (reader QueryReader) Pairs(raw string) []QueryPair {
	return reader.pairsOf(strings.Split(raw, "&"))
}

func (reader QueryReader) Values(raw string) map[string]string {
	return reader.byName(reader.Pairs(raw))
}

func (reader QueryReader) pairsOf(parts []string) []QueryPair {
	pairs := []QueryPair{}
	for _, part := range parts {
		pairs = append(pairs, reader.pairOf(part)...)
	}
	return pairs
}

func (QueryReader) byName(pairs []QueryPair) map[string]string {
	values := map[string]string{}
	for _, pair := range pairs {
		values[pair.Name] = pair.Value
	}
	return values
}

func (reader QueryReader) pairOf(part string) []QueryPair {
	if part == "" {
		return nil
	}
	name, value, _ := strings.Cut(part, "=")
	return []QueryPair{{Name: reader.decoded(name), Value: reader.decoded(value)}}
}

func (QueryReader) decoded(text string) string {
	return PercentText{}.Decode(strings.ReplaceAll(text, "+", " "))
}
