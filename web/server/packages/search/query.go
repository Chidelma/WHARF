package search

type Query struct {
	Path       string
	Text       string
	Kind       string
	Extensions string
	After      uint64
	Smallest   uint64
	Largest    uint64
}
