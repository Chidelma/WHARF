package changes

import (
	"bufio"
	"crypto/rand"
	"encoding/hex"
	"encoding/json"
	"os"
	"path/filepath"
	"slices"
	"strings"

	"wharf/browse"
	"wharf/problem"
)

type TrashBin struct {
	root   DriveRoot
	folder string
}

func OpenTrashBin(root DriveRoot) TrashBin {
	return TrashBin{root: root, folder: filepath.Join(root.Real(), TrashBin{}.folderName())}
}

func (TrashBin) folderName() string {
	return ".wharf-trash"
}

func (TrashBin) listName() string {
	return "items.jsonl"
}

func (TrashBin) secondsADay() uint64 {
	return 86_400
}

func (TrashBin) KeepDays() uint64 {
	return 30
}

func (TrashBin) idBytes() int {
	return 16
}

func (bin TrashBin) Put(item ItemPath, now uint64) (TrashRecord, error) {
	record := TrashRecord{}
	err := bin.locked(func() error {
		var err error
		record, err = bin.put(item, now)
		return err
	})
	return record, err
}

func (bin TrashBin) List() []TrashRecord {
	data, _ := os.ReadFile(filepath.Join(bin.folder, bin.listName()))
	return bin.parsed(string(data))
}

func (bin TrashBin) Restore(ids []string) ([]string, error) {
	restored := []string{}
	err := bin.locked(func() error {
		var err error
		restored, err = bin.restore(ids)
		return err
	})
	return restored, err
}

func (bin TrashBin) Purge(now uint64) error {
	return bin.locked(func() error {
		return bin.purge(now)
	})
}

func (bin TrashBin) Clear() error {
	return bin.locked(bin.clear)
}

func (bin TrashBin) locked(work func() error) error {
	err := os.MkdirAll(bin.folder, 0o755)
	if err != nil {
		return err
	}
	return LocalLock{}.For(bin.folder).Hold(work)
}

func (bin TrashBin) put(item ItemPath, now uint64) (TrashRecord, error) {
	info, err := os.Lstat(item.Full())
	if err != nil {
		return TrashRecord{}, err
	}
	record := TrashRecord{Id: bin.freshId(), Path: item.Relative, Folder: info.IsDir(), SizeBytes: uint64(info.Size()), DeletedSeconds: now}
	err = Relocation{}.Run(item.Full(), filepath.Join(bin.folder, record.Id))
	if err != nil {
		return TrashRecord{}, err
	}
	return record, bin.append(record)
}

func (bin TrashBin) freshId() string {
	random := make([]byte, bin.idBytes())
	rand.Read(random)
	return hex.EncodeToString(random)
}

func (bin TrashBin) parsed(text string) []TrashRecord {
	records := []TrashRecord{}
	scanner := bufio.NewScanner(strings.NewReader(text))
	for scanner.Scan() {
		records = append(records, bin.recordOf(scanner.Text())...)
	}
	return records
}

func (TrashBin) recordOf(line string) []TrashRecord {
	record := TrashRecord{}
	if json.Unmarshal([]byte(line), &record) != nil {
		return []TrashRecord{}
	}
	return []TrashRecord{record}
}

func (bin TrashBin) append(record TrashRecord) error {
	line, _ := json.Marshal(record)
	file, err := os.OpenFile(filepath.Join(bin.folder, bin.listName()), os.O_CREATE|os.O_APPEND|os.O_WRONLY, 0o644)
	if err != nil {
		return err
	}
	_, err = file.Write(append(line, '\n'))
	return bin.closed(file, err)
}

func (TrashBin) closed(file *os.File, err error) error {
	if err != nil {
		file.Close()
		return err
	}
	return file.Close()
}

func (bin TrashBin) restore(ids []string) ([]string, error) {
	chosen, kept := bin.split(bin.List(), func(record TrashRecord) bool {
		return slices.Contains(ids, record.Id)
	})
	restored, err := bin.bringBackAll(chosen)
	if err != nil {
		return nil, err
	}
	return restored, bin.write(kept)
}

func (bin TrashBin) bringBackAll(records []TrashRecord) ([]string, error) {
	restored := []string{}
	for _, record := range records {
		path, err := bin.bringBack(record)
		if err != nil {
			return nil, err
		}
		restored = append(restored, path)
	}
	return restored, nil
}

func (bin TrashBin) bringBack(record TrashRecord) (string, error) {
	folder, name := bin.root.split(record.Path)
	err := ItemName{}.Check(name)
	if err != nil {
		return "", err
	}
	err = bin.checkId(record.Id)
	if err != nil {
		return "", err
	}
	parent, err := bin.parentFor(folder)
	if err != nil {
		return "", err
	}
	free := bin.freeIn(parent, name)
	err = Relocation{}.Run(filepath.Join(bin.folder, record.Id), filepath.Join(parent, free))
	return bin.root.RelativeOf(filepath.Join(parent, free)), err
}

func (bin TrashBin) checkId(id string) error {
	_, err := hex.DecodeString(id)
	if err != nil || len(id) != 2*bin.idBytes() {
		return problem.Messages{}.BadPath()
	}
	return nil
}

func (bin TrashBin) parentFor(folder string) (string, error) {
	err := browse.RelativePath{}.Check(folder)
	if err != nil {
		return "", err
	}
	err = os.MkdirAll(filepath.Join(bin.root.Real(), folder), 0o755)
	if err != nil {
		return "", err
	}
	return bin.root.Folder(folder)
}

func (TrashBin) freeIn(parent string, name string) string {
	_, err := os.Lstat(filepath.Join(parent, name))
	if err != nil {
		return name
	}
	return FreeName{}.InFolder(parent, name)
}

func (bin TrashBin) purge(now uint64) error {
	limit := now - min(now, bin.KeepDays()*bin.secondsADay())
	old, kept := bin.split(bin.List(), func(record TrashRecord) bool {
		return record.DeletedSeconds < limit
	})
	return bin.removeAndKeep(old, kept)
}

func (bin TrashBin) clear() error {
	return bin.removeAndKeep(bin.List(), []TrashRecord{})
}

func (bin TrashBin) removeAndKeep(gone []TrashRecord, kept []TrashRecord) error {
	if len(gone) == 0 {
		return nil
	}
	err := bin.removeStored(gone)
	if err != nil {
		return err
	}
	return bin.write(kept)
}

func (bin TrashBin) removeStored(records []TrashRecord) error {
	for _, record := range records {
		err := bin.removeOne(record)
		if err != nil {
			return err
		}
	}
	return nil
}

func (bin TrashBin) removeOne(record TrashRecord) error {
	err := bin.checkId(record.Id)
	if err != nil {
		return err
	}
	return os.RemoveAll(filepath.Join(bin.folder, record.Id))
}

func (TrashBin) split(records []TrashRecord, chosen func(TrashRecord) bool) ([]TrashRecord, []TrashRecord) {
	picked, kept := []TrashRecord{}, []TrashRecord{}
	for _, record := range records {
		if chosen(record) {
			picked = append(picked, record)
			continue
		}
		kept = append(kept, record)
	}
	return picked, kept
}

func (bin TrashBin) write(records []TrashRecord) error {
	text := ""
	for _, record := range records {
		line, _ := json.Marshal(record)
		text += string(line) + "\n"
	}
	return AtomicText{}.Write(filepath.Join(bin.folder, bin.listName()), text)
}
