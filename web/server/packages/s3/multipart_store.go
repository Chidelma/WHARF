package s3

import (
	"cmp"
	"crypto/md5"
	"encoding/hex"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"io/fs"
	"os"
	"path/filepath"
	"slices"
	"strconv"
	"strings"
	"time"

	"wharf/changes"
)

type MultipartStore struct {
	root   string
	folder string
}

func (MultipartStore) mostParts() int {
	return 10000
}

func (MultipartStore) idLetters() int {
	return 32
}

func (MultipartStore) keptFor() time.Duration {
	return 7 * 24 * time.Hour
}

func (MultipartStore) infoName() string {
	return "upload.json"
}

func (MultipartStore) partEnding() string {
	return ".part"
}

func (MultipartStore) mode() fs.FileMode {
	return 0o755
}

func NewMultipartStore(root string) MultipartStore {
	return MultipartStore{root: root, folder: filepath.Join(root, ".wharf", "multipart")}
}

func (store MultipartStore) Create(info UploadInfo) (string, error) {
	id := ObjectWriter{}.freshName()
	folder := filepath.Join(store.folder, id)
	err := os.MkdirAll(folder, store.mode())
	if err != nil {
		return "", err
	}
	data, _ := json.Marshal(info)
	return id, changes.AtomicText{}.Write(filepath.Join(folder, store.infoName()), string(data))
}

func (store MultipartStore) Info(id string) (UploadInfo, error) {
	folder, err := store.uploadFolder(id)
	if err != nil {
		return UploadInfo{}, err
	}
	info := UploadInfo{}
	data, readErr := os.ReadFile(filepath.Join(folder, store.infoName()))
	broken := errors.Join(readErr, json.Unmarshal(data, &info))
	return info, Verdict{}.Refuse(broken != nil, Faults{}.NoSuchUpload())
}

func (store MultipartStore) Uploads() []ListedUpload {
	entries, _ := os.ReadDir(store.folder)
	uploads := []ListedUpload{}
	for _, entry := range entries {
		uploads = append(uploads, store.listed(entry.Name())...)
	}
	slices.SortFunc(uploads, store.compare)
	return uploads
}

func (store MultipartStore) DropOld(now time.Time) error {
	failures := []error{}
	for _, upload := range store.Uploads() {
		failures = append(failures, store.dropWhen(upload, now))
	}
	return errors.Join(failures...)
}

func (store MultipartStore) Parts(id string) ([]SavedPart, error) {
	folder, err := store.uploadFolder(id)
	if err != nil {
		return nil, err
	}
	entries, err := os.ReadDir(folder)
	parts := []SavedPart{}
	for _, entry := range entries {
		parts = append(parts, store.partAs(folder, entry.Name())...)
	}
	slices.SortFunc(parts, store.byNumber)
	return parts, err
}

func (store MultipartStore) SizeBeside(id string, number int) (int64, error) {
	parts, err := store.Parts(id)
	total := int64(0)
	for _, part := range parts {
		total += store.otherSize(part, number)
	}
	return total, err
}

func (store MultipartStore) SavePart(id string, number int, source io.Reader, details PutDetails) (string, error) {
	folder, err := store.uploadFolder(id)
	if err != nil {
		return "", err
	}
	writer := ObjectWriter{work: filepath.Join(folder, store.partName(number, ".work"))}
	_ = os.Remove(writer.work)
	defer os.Remove(writer.work)
	digest, err := writer.fill(source)
	if err != nil {
		return "", err
	}
	err = details.CheckDigest(digest)
	if err != nil {
		return "", err
	}
	return store.keep(folder, number, digest)
}

func (store MultipartStore) Complete(id string, parts []CompletePart) (NoteRecord, error) {
	info, err := store.Info(id)
	if err != nil {
		return NoteRecord{}, err
	}
	folder := filepath.Join(store.folder, id)
	digests, err := store.digests(folder, parts)
	if err != nil {
		return NoteRecord{}, err
	}
	return store.placed(folder, info, parts, digests)
}

func (store MultipartStore) Abort(id string) error {
	folder, err := store.uploadFolder(id)
	if err != nil {
		return err
	}
	return os.RemoveAll(folder)
}

func (store MultipartStore) PartNumber(text string) (int, error) {
	number, err := strconv.Atoi(text)
	outside := []bool{number < 1, number > store.mostParts()}
	return number, errors.Join(
		Verdict{}.Refuse(err != nil, Faults{}.PartNotNumber()),
		Verdict{}.Refuse(slices.Contains(outside, true), Faults{}.BadPartNumber()),
	)
}

func (store MultipartStore) listed(id string) []ListedUpload {
	info, err := store.Info(id)
	if err != nil {
		return nil
	}
	return []ListedUpload{{ID: id, Info: info}}
}

func (MultipartStore) compare(left ListedUpload, right ListedUpload) int {
	return cmp.Or(strings.Compare(left.Info.Key, right.Info.Key), cmp.Compare(left.Info.Started, right.Info.Started))
}

func (store MultipartStore) dropWhen(upload ListedUpload, now time.Time) error {
	if now.Sub(time.Unix(upload.Info.Started, 0)) <= store.keptFor() {
		return nil
	}
	return store.Abort(upload.ID)
}

func (MultipartStore) byNumber(left SavedPart, right SavedPart) int {
	return cmp.Compare(left.Number, right.Number)
}

func (store MultipartStore) partAs(folder string, name string) []SavedPart {
	if !strings.HasSuffix(name, store.partEnding()) {
		return nil
	}
	return store.savedPart(filepath.Join(folder, name))
}

func (store MultipartStore) savedPart(name string) []SavedPart {
	number, numberErr := strconv.Atoi(strings.TrimSuffix(filepath.Base(name), store.partEnding()))
	digest, digestErr := os.ReadFile(filepath.Join(filepath.Dir(name), store.partName(number, ".md5")))
	info, infoErr := os.Stat(name)
	if errors.Join(numberErr, digestErr, infoErr) != nil {
		return nil
	}
	return []SavedPart{{Number: number, ETag: store.quoted(digest), Size: info.Size(), Modified: info.ModTime()}}
}

func (MultipartStore) otherSize(part SavedPart, own int) int64 {
	if part.Number == own {
		return 0
	}
	return part.Size
}

func (store MultipartStore) uploadFolder(id string) (string, error) {
	folder := filepath.Join(store.folder, id)
	info, err := os.Stat(folder)
	return folder, Verdict{}.Refuse(!store.isUpload(id, info, err), Faults{}.NoSuchUpload())
}

func (store MultipartStore) isUpload(id string, info fs.FileInfo, missing error) bool {
	_, err := hex.DecodeString(id)
	return len(id) == store.idLetters() && err == nil && missing == nil && info.IsDir()
}

func (store MultipartStore) partName(number int, ending string) string {
	return fmt.Sprintf("%05d", number) + ending
}

func (MultipartStore) quoted(digest []byte) string {
	return `"` + hex.EncodeToString(digest) + `"`
}

func (store MultipartStore) keep(folder string, number int, digest []byte) (string, error) {
	part := filepath.Join(folder, store.partName(number, store.partEnding()))
	err := os.Rename(filepath.Join(folder, store.partName(number, ".work")), part)
	if err != nil {
		return "", err
	}
	note := filepath.Join(folder, store.partName(number, ".md5"))
	return store.quoted(digest), changes.AtomicText{}.Write(note, string(digest))
}

func (store MultipartStore) digests(folder string, parts []CompletePart) ([]byte, error) {
	err := Verdict{}.Refuse(!store.ascending(parts), Faults{}.InvalidPartOrder())
	if err != nil {
		return nil, err
	}
	all := []byte{}
	for _, part := range parts {
		all, err = store.addDigest(all, folder, part)
		if err != nil {
			return nil, err
		}
	}
	return all, nil
}

func (MultipartStore) ascending(parts []CompletePart) bool {
	ordered := slices.IsSortedFunc(parts, func(left CompletePart, right CompletePart) int {
		return cmp.Compare(left.Number, right.Number)
	})
	unique := len(slices.CompactFunc(slices.Clone(parts), func(left CompletePart, right CompletePart) bool {
		return left.Number == right.Number
	}))
	return len(parts) > 0 && ordered && unique == len(parts)
}

func (store MultipartStore) addDigest(all []byte, folder string, part CompletePart) ([]byte, error) {
	digest, err := os.ReadFile(filepath.Join(folder, store.partName(part.Number, ".md5")))
	bad := []bool{err != nil, hex.EncodeToString(digest) != strings.Trim(part.ETag, `"`)}
	return append(all, digest...), Verdict{}.Refuse(slices.Contains(bad, true), Faults{}.InvalidPart())
}

func (store MultipartStore) placed(folder string, info UploadInfo, parts []CompletePart, digests []byte) (NoteRecord, error) {
	joined, err := store.join(folder, parts)
	if err != nil {
		return NoteRecord{}, err
	}
	path, err := ParseKeyPath(info.Key)
	if err != nil {
		return NoteRecord{}, err
	}
	writer, err := OpenObjectWriter(store.root, path)
	if err != nil {
		return NoteRecord{}, err
	}
	writer.work = joined
	sum := md5.Sum(digests)
	record, err := writer.place(`"`+hex.EncodeToString(sum[:])+"-"+strconv.Itoa(len(parts))+`"`, info.Meta)
	if err != nil {
		return NoteRecord{}, err
	}
	return record, os.RemoveAll(folder)
}

func (store MultipartStore) join(folder string, parts []CompletePart) (string, error) {
	joined := filepath.Join(folder, "object")
	err := os.Rename(filepath.Join(folder, store.partName(parts[0].Number, store.partEnding())), joined)
	if err != nil {
		return "", err
	}
	out, err := os.OpenFile(joined, os.O_APPEND|os.O_WRONLY, 0)
	if err != nil {
		return "", err
	}
	return joined, errors.Join(store.appendAll(out, folder, parts[1:]), out.Sync(), out.Close())
}

func (store MultipartStore) appendAll(out io.Writer, folder string, parts []CompletePart) error {
	for _, part := range parts {
		err := store.appendOne(out, filepath.Join(folder, store.partName(part.Number, store.partEnding())))
		if err != nil {
			return err
		}
	}
	return nil
}

func (MultipartStore) appendOne(out io.Writer, name string) error {
	part, err := os.Open(name)
	if err != nil {
		return err
	}
	defer part.Close()
	_, err = io.Copy(out, part)
	return errors.Join(err, os.Remove(name))
}
