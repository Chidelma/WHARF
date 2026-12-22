package archives

type ArchiveLibrary struct{}

func (ArchiveLibrary) mostEntries() int {
	return 500_000
}

func (library ArchiveLibrary) Opens(name string) bool {
	return ArchiveKind{}.Opens(name)
}

func (library ArchiveLibrary) List(file string, folder string) ([]TreeEntry, error) {
	index, err := library.index(file, ArchiveKind{}.Of(file))
	if err != nil {
		return nil, err
	}
	return index.List(folder)
}

func (library ArchiveLibrary) index(file string, kind string) (*ArchiveIndex, error) {
	if kind == (ArchiveKind{}).Zip() {
		return NewZipIndexer(library.mostEntries()).Index(file)
	}
	return NewTarIndexer(library.mostEntries()).Index(file, kind)
}
