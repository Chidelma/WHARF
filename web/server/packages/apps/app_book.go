package apps

import (
	"slices"

	"wharf/problem"
)

type AppBook struct {
	Apps []App `json:"apps"`
}

func (book AppBook) Index(name string) (int, error) {
	index := slices.IndexFunc(book.Apps, func(app App) bool {
		return app.Name == name
	})
	return index, book.problemOf(index >= 0)
}

func (AppBook) problemOf(found bool) error {
	if !found {
		return problem.Messages{}.NoSuchApp()
	}
	return nil
}

func (book AppBook) Free(name string) error {
	_, err := book.Index(name)
	return book.takenWhen(err == nil)
}

func (AppBook) takenWhen(found bool) error {
	if found {
		return problem.Messages{}.NameTaken()
	}
	return nil
}

func (book AppBook) Pass(accessKey string) (Pass, bool) {
	passes := book.passes()
	index := slices.IndexFunc(passes, func(pass Pass) bool {
		return pass.AccessKey == accessKey
	})
	return book.passAt(passes, index)
}

func (book AppBook) passes() []Pass {
	passes := []Pass{}
	for _, app := range book.Apps {
		passes = append(passes, app.Passes()...)
	}
	return passes
}

func (AppBook) passAt(passes []Pass, index int) (Pass, bool) {
	if index < 0 {
		return Pass{}, false
	}
	return passes[index], true
}

func (book AppBook) complete() AppBook {
	for index := range book.Apps {
		book.Apps[index].Allow = append([]string{}, book.Apps[index].Allow...)
	}
	return book
}

func (book AppBook) GroupOn(drive string) string {
	index := slices.IndexFunc(book.Apps, func(app App) bool {
		return app.Drive == drive
	})
	if index < 0 {
		return ""
	}
	return book.Apps[index].Name
}
