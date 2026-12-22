package preview

import (
	"io"
	"os"

	"wharf/problem"
)

type TextReader struct{}

func (TextReader) Limit() uint64 {
	return 256 * 1024
}

func (reader TextReader) Read(path string) (TextView, error) {
	info, err := os.Stat(path)
	if err != nil {
		return TextView{}, reader.unreadable(err)
	}
	file, err := os.Open(path)
	if err != nil {
		return TextView{}, reader.unreadable(err)
	}
	defer file.Close()
	data, err := io.ReadAll(io.LimitReader(file, int64(reader.Limit())))
	return reader.FromBytes(data, uint64(info.Size())), reader.unreadable(err)
}

func (reader TextReader) FromBytes(data []byte, size uint64) TextView {
	return TextView{Text: LossyText{}.Of(data), Truncated: size > reader.Limit(), SizeBytes: size}
}

func (TextReader) unreadable(err error) error {
	if err != nil {
		return problem.Messages{}.Unreadable(problem.OsError{}.Text(err))
	}
	return nil
}
