package buckets_test

import (
	"os"
	"path/filepath"
	"strings"
	"testing"

	"wharf/buckets"
	"wharf/testkit"
)

func awsFolder(t *testing.T, credentials string, config string) buckets.AwsFiles {
	folder := t.TempDir()
	files := buckets.AwsFiles{Credentials: filepath.Join(folder, "credentials"), Config: filepath.Join(folder, "config")}
	os.WriteFile(files.Credentials, []byte(credentials), 0o600)
	os.WriteFile(files.Config, []byte(config), 0o600)
	return files
}

func TestProfilesComeFromBothFiles(t *testing.T) {
	files := awsFolder(t, "[default]\naws_access_key_id = A\n[work]\n", "[profile home]\nregion = eu-west-1\n[default]\n[sso-session x]\n")
	testkit.NewCheck(t).Equal("default home work", strings.Join(files.ProfileNames(), " "))
	testkit.NewCheck(t).True(files.HasProfile("home"))
	testkit.NewCheck(t).True(!files.HasProfile("x"))
	testkit.NewCheck(t).True(!files.HasProfile("zzz"))
}

func TestSettingsComeFromTheConfigFile(t *testing.T) {
	files := awsFolder(t, "", "[profile home]\nregion = eu-west-1\nregion = us-west-2\nempty =\nnot a setting\n")
	testkit.NewCheck(t).Equal("eu-west-1", files.Setting("home", "region"))
	testkit.NewCheck(t).Equal("", files.Setting("home", "empty"))
}

func TestKeysComeFromCredentialsFirst(t *testing.T) {
	files := awsFolder(t, "[home]\naws_access_key_id = FROMCREDENTIALS\n", "[profile home]\naws_access_key_id = FROMCONFIG\naws_secret_access_key = S\naws_session_token = T\n")
	key := files.KeyOf("home")
	testkit.NewCheck(t).Equal("FROMCREDENTIALS S T", key.Id+" "+key.Secret+" "+key.Token)
}

func TestTheUsualFilesFollowTheEnvironment(t *testing.T) {
	t.Setenv("AWS_SHARED_CREDENTIALS_FILE", "/x/credentials")
	t.Setenv("AWS_CONFIG_FILE", "")
	t.Setenv("HOME", "/home/wharf")
	files := buckets.UsualAwsFiles()
	testkit.NewCheck(t).Equal("/x/credentials", files.Credentials)
	testkit.NewCheck(t).Equal("/home/wharf/.aws/config", files.Config)
	t.Setenv("HOME", "")
	testkit.NewCheck(t).Equal(".aws/config", buckets.UsualAwsFiles().Config)
}
