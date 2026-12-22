package buckets

import (
	"os"
	"path/filepath"
	"sort"
	"strings"

	"wharf/remote"
)

type AwsFiles struct {
	Credentials string
	Config      string
}

func (AwsFiles) defaultProfile() string {
	return "default"
}

func (AwsFiles) profileWord() string {
	return "profile "
}

func UsualAwsFiles() AwsFiles {
	folder := filepath.Join(AwsFiles{}.homeFolder(), ".aws")
	return AwsFiles{
		Credentials: AwsFiles{}.chosen("AWS_SHARED_CREDENTIALS_FILE", filepath.Join(folder, "credentials")),
		Config:      AwsFiles{}.chosen("AWS_CONFIG_FILE", filepath.Join(folder, "config")),
	}
}

func (AwsFiles) homeFolder() string {
	home, err := os.UserHomeDir()
	if err != nil {
		return ""
	}
	return home
}

func (AwsFiles) chosen(variable string, usual string) string {
	value := os.Getenv(variable)
	if value == "" {
		return usual
	}
	return value
}

func (files AwsFiles) ProfileNames() []string {
	names := map[string]bool{}
	files.addNames(names, readProfileText(files.Credentials, strings.TrimSpace).names)
	files.addNames(names, files.config().names)
	delete(names, "")
	return files.sorted(names)
}

func (AwsFiles) addNames(names map[string]bool, found map[string]bool) {
	for name := range found {
		names[name] = true
	}
}

func (AwsFiles) sorted(names map[string]bool) []string {
	sortedNames := []string{}
	for name := range names {
		sortedNames = append(sortedNames, name)
	}
	sort.Strings(sortedNames)
	return sortedNames
}

func (files AwsFiles) HasProfile(name string) bool {
	return files.hasName(files.ProfileNames(), name)
}

func (AwsFiles) hasName(names []string, name string) bool {
	index := sort.SearchStrings(names, name)
	return index < len(names) && names[index] == name
}

func (files AwsFiles) Setting(profile string, key string) string {
	return files.config().Value(profile, key)
}

func (files AwsFiles) KeyOf(profile string) remote.AccessKey {
	credentials := readProfileText(files.Credentials, strings.TrimSpace)
	config := files.config()
	return remote.AccessKey{
		Id:     files.firstOf(credentials.Value(profile, "aws_access_key_id"), config.Value(profile, "aws_access_key_id")),
		Secret: files.firstOf(credentials.Value(profile, "aws_secret_access_key"), config.Value(profile, "aws_secret_access_key")),
		Token:  files.firstOf(credentials.Value(profile, "aws_session_token"), config.Value(profile, "aws_session_token")),
	}
}

func (AwsFiles) firstOf(first string, second string) string {
	if first != "" {
		return first
	}
	return second
}

func (files AwsFiles) config() profileText {
	return readProfileText(files.Config, files.configProfile)
}

func (files AwsFiles) configProfile(section string) string {
	named, found := strings.CutPrefix(section, files.profileWord())
	if found || section == files.defaultProfile() {
		return strings.TrimSpace(named)
	}
	return ""
}
