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
