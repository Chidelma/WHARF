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

func (library ArchiveLibrary) Read(file string, inner string, limit uint64) ([]byte, uint64, error) {
	kind := ArchiveKind{}.Of(file)
	index, err := library.index(file, kind)
	if err != nil {
		return nil, 0, err
	}
	entry, position, err := index.FileAt(inner)
	if err != nil {
		return nil, 0, err
	}
	data, err := library.read(file, kind, position, min(entry.SizeBytes, limit))
	return data, entry.SizeBytes, err
}

func (library ArchiveLibrary) read(file string, kind string, position int, wanted uint64) ([]byte, error) {
	if kind == (ArchiveKind{}).Zip() {
		return NewZipTree(library.mostEntries()).Read(file, position, wanted)
	}
	return NewTarTree(library.mostEntries()).Read(file, kind, position, wanted)
}

func (library ArchiveLibrary) index(file string, kind string) (*ArchiveIndex, error) {
	if kind == (ArchiveKind{}).Zip() {
		return NewZipTree(library.mostEntries()).Index(file)
	}
	return NewTarTree(library.mostEntries()).Index(file, kind)
}
