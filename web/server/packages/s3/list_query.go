package s3

import "strconv"

type ListQuery struct {
	VersionTwo bool
	Prefix     string
	Delimiter  string
	Most       int
	After      string
	StartAfter string
	Marker     string
	Token      string
	URLEncoded bool
}

func (ListQuery) mostKeys() uint64 {
	return 1000
}

func (ListQuery) separator() string {
	return "/"
}

func NewListQuery(values map[string]string) (ListQuery, error) {
	query := ListQuery{
		VersionTwo: values["list-type"] == "2",
		Prefix:     values["prefix"],
		Delimiter:  values["delimiter"],
		StartAfter: values["start-after"],
		Marker:     values["marker"],
		Token:      values["continuation-token"],
		URLEncoded: values["encoding-type"] == "url",
	}
	err := query.checkDelimiter()
	if err != nil {
		return ListQuery{}, err
	}
	query.After, err = query.afterKey()
	if err != nil {
		return ListQuery{}, err
	}
	query.Most, err = query.mostFrom(values)
	return query, err
}

func (query ListQuery) Rolled() bool {
	return query.Delimiter == query.separator()
}

func (query ListQuery) checkDelimiter() error {
	if query.Delimiter != "" && !query.Rolled() {
		return Faults{}.NotImplemented()
	}
	return nil
}

func (query ListQuery) afterKey() (string, error) {
	switch {
	case query.VersionTwo && query.Token != "":
		return KeyCode{}.KeyOfToken(query.Token)
	case query.VersionTwo:
		return query.StartAfter, nil
	}
	return query.Marker, nil
}

func (query ListQuery) mostFrom(values map[string]string) (int, error) {
	return query.parsedMost(query.mostText(values))
}

func (query ListQuery) mostText(values map[string]string) string {
	text, present := values["max-keys"]
	if !present {
		return strconv.FormatUint(query.mostKeys(), 10)
	}
	return text
}

func (query ListQuery) parsedMost(text string) (int, error) {
	number, err := strconv.ParseUint(text, 10, 64)
	if err != nil {
		return 0, Faults{}.BadMaxKeys()
	}
	return int(min(number, query.mostKeys())), nil
}
