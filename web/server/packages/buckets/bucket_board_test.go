package buckets_test

import (
	"errors"
	"net/http"
	"net/http/httptest"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"testing"

	"wharf/buckets"
	"wharf/problem"
	"wharf/settings"
	"wharf/testkit"
)

type fakeAccount struct{}

func (fakeAccount) ServeHTTP(writer http.ResponseWriter, request *http.Request) {
	answers := map[string]func(){
		"GET /": func() {
			writer.Write([]byte("<ListAllMyBucketsResult><Buckets><Bucket><Name>photos</Name></Bucket><Bucket><Name>music</Name></Bucket></Buckets></ListAllMyBucketsResult>"))
		},
		"HEAD /ready":     func() { writer.WriteHeader(200) },
		"HEAD /new":       func() { writer.WriteHeader(404) },
		"PUT /new":        func() { writer.WriteHeader(200) },
		"HEAD /locked":    func() { writer.WriteHeader(403) },
		"GET /refused/":   func() { writer.WriteHeader(403) },
		"HEAD /refused/x": func() { writer.WriteHeader(403) },
	}
	answers[request.Method+" "+request.URL.Path]()
}

type boardSetup struct {
	board  buckets.BucketBoard
	file   string
	server *httptest.Server
}

func newBoard(t *testing.T, connected string) boardSetup {
	server := httptest.NewServer(fakeAccount{})
	t.Cleanup(server.Close)
	folder := t.TempDir()
	files := awsFolder(t, "[default]\naws_access_key_id = A\naws_secret_access_key = B\n[lab]\naws_access_key_id = C\naws_secret_access_key = D\n", "[default]\nendpoint_url = http://127.0.0.1:9\n[profile lab]\nendpoint_url = "+server.URL+"/\nregion = eu-west-1\n")
	file := filepath.Join(folder, "server.json")
	os.WriteFile(file, []byte(`{"shared_drives":[],"connected_buckets":`+strings.ReplaceAll(connected, "SERVER", server.URL)+`}`), 0o600)
	found, _ := settings.Load(file)
	return boardSetup{board: buckets.NewBucketBoard(found, files, testPorts(server)), file: file, server: server}
}

func testPorts(server *httptest.Server) []int {
	port, _ := strconv.Atoi(server.URL[strings.LastIndex(server.URL, ":")+1:])
	return []int{80, 443, port}
}

func (setup boardSetup) reloaded(t *testing.T) buckets.BucketBoard {
	found, err := settings.Load(setup.file)
	testkit.NewCheck(t).NoError(err)
	return buckets.NewBucketBoard(found, buckets.AwsFiles{}, testPorts(setup.server))
}

func hostsText(hosts []buckets.HostEntry) string {
	parts := []string{}
	for _, host := range hosts {
		parts = append(parts, host.Host)
	}
	return strings.Join(parts, " ")
}

func TestTheBoardListsConnectedAndAccountBuckets(t *testing.T) {
	setup := newBoard(t, `[{"id":"abc","name":"Photos","endpoint":"SERVER","region":"eu-west-1","bucket":"photos","profile":"lab","path_style":true}]`)
	hosts := setup.board.Refresh()
	testkit.NewCheck(t).Equal("127.0.0.1", hostsText(hosts))
	views := setup.board.Views()
	testkit.NewCheck(t).True(len(views) == 2)
	testkit.NewCheck(t).Equal("bucket-abc Photos false", views[0].Id+" "+views[0].Name+" "+boolText(views[0].Automatic))
	testkit.NewCheck(t).Equal("bucket-aws-6c6162-music music true", views[1].Id+" "+views[1].Bucket+" "+boolText(views[1].Automatic))
}

func boolText(value bool) string {
	return map[bool]string{true: "true", false: "false"}[value]
}

func TestTheSettingsNameProfilesAndProblems(t *testing.T) {
	setup := newBoard(t, `[]`)
	setup.board.Refresh()
	found := setup.board.Settings(true)
	testkit.NewCheck(t).True(found.Local)
	testkit.NewCheck(t).Equal("default lab", strings.Join(found.Profiles, " "))
	testkit.NewCheck(t).Equal("default", found.Problems[0].Profile)
	testkit.NewCheck(t).True(len(found.Problems) == 1)
}

func TestAddingABucketOnAKnownHostChecksItAndSavesIt(t *testing.T) {
	setup := newBoard(t, `[]`)
	view, err := setup.board.Add(buckets.BucketForm{Name: " New ", Endpoint: setup.server.URL + "/", Bucket: "new", Profile: "lab"})
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("New", view.Name)
	hosts := setup.reloaded(t).Hosts()
	testkit.NewCheck(t).Equal("127.0.0.1", hostsText(hosts))
	testkit.NewCheck(t).True(hosts[0].Local)
	saved := setup.reloaded(t).Views()
	testkit.NewCheck(t).Equal("New new "+setup.server.URL+" lab", saved[0].Name+" "+saved[0].Bucket+" "+saved[0].Endpoint+" "+saved[0].Profile)
}

func TestAddingABucketOnANewHostSavesItWithoutACheck(t *testing.T) {
	setup := newBoard(t, `[]`)
	_, err := setup.board.Add(buckets.BucketForm{Name: "Far", Endpoint: "http://127.0.0.1", Bucket: "far"})
	testkit.NewCheck(t).NoError(err)
	hosts := setup.reloaded(t).Hosts()
	testkit.NewCheck(t).True(len(hosts) == 1 && hosts[0].Port == 80)
}

func TestARefusedCheckIsABadGateway(t *testing.T) {
	setup := newBoard(t, `[]`)
	_, err := setup.board.Add(buckets.BucketForm{Name: "Locked", Endpoint: setup.server.URL, Bucket: "locked", Profile: "lab"})
	var gateway *problem.BadGateway
	testkit.NewCheck(t).True(errors.As(err, &gateway))
	testkit.NewCheck(t).True(strings.Contains(gateway.Message, "may not use this bucket"))
}

func TestABadFormIsRefused(t *testing.T) {
	setup := newBoard(t, `[]`)
	good := buckets.BucketForm{Name: "Name", Endpoint: "https://s3.us-east-1.amazonaws.com", Bucket: "name"}
	refusals := []buckets.BucketForm{
		{Name: "Name", Endpoint: good.Endpoint, Bucket: "name", Profile: "nobody"},
		{Name: " ", Endpoint: good.Endpoint, Bucket: "name"},
		{Name: strings.Repeat("a", 65), Endpoint: good.Endpoint, Bucket: "name"},
		{Name: "Name", Endpoint: "ftp://example.com", Bucket: "name"},
		{Name: "Name", Endpoint: good.Endpoint, Bucket: "NAME"},
		{Name: "Name", Endpoint: "https://example.com:7000", Bucket: "name"},
		{Name: "Name", Endpoint: "http://localhost", Bucket: "name"},
	}
	var bad *problem.BadRequest
	_, first := setup.board.Add(refusals[0])
	testkit.NewCheck(t).True(errors.As(first, &bad) && strings.Contains(bad.Message, `no AWS profile "nobody"`))
	_, second := setup.board.Add(refusals[1])
	_, third := setup.board.Add(refusals[2])
	_, fourth := setup.board.Add(refusals[3])
	_, fifth := setup.board.Add(refusals[4])
	_, sixth := setup.board.Add(refusals[5])
	_, seventh := setup.board.Add(refusals[6])
	testkit.NewCheck(t).Equal("Write 127.0.0.1 instead of localhost in the endpoint.", seventh.Error())
	testkit.NewCheck(t).Equal("Enter a name of 1 to 64 characters.", second.Error())
	testkit.NewCheck(t).Equal("Enter a name of 1 to 64 characters.", third.Error())
	testkit.NewCheck(t).Equal("The endpoint must start with https:// or http://.", fourth.Error())
	testkit.NewCheck(t).True(strings.Contains(fifth.Error(), "cannot be a bucket name"))
	testkit.NewCheck(t).Equal("Wharf can reach a bucket only on port 80, 443 or "+strconv.Itoa(testPorts(setup.server)[2])+". Use one of these ports.", sixth.Error())
}

func TestTooManyHostsAreRefused(t *testing.T) {
	connected := []string{}
	for index := range 64 {
		connected = append(connected, `{"id":"b`+string(rune('a'+index%26))+`","name":"n","endpoint":"http://10.0.`+string(rune('0'+index/10))+`.`+string(rune('0'+index%10))+`","region":"r","bucket":"bbb","profile":"default"}`)
	}
	setup := newBoard(t, "["+strings.Join(connected, ",")+"]")
	_, err := setup.board.Add(buckets.BucketForm{Name: "One more", Endpoint: "http://10.9.9.9", Bucket: "more"})
	var unopened *problem.Unopened
	testkit.NewCheck(t).True(errors.As(err, &unopened))
}

func TestRemovingAConnectedBucketSavesTheRest(t *testing.T) {
	setup := newBoard(t, `[{"id":"abc","name":"A","endpoint":"http://10.0.0.1","region":"r","bucket":"aaa","profile":"default"},{"id":"def","name":"B","endpoint":"http://10.0.0.2","region":"r","bucket":"bbb","profile":"default"}]`)
	testkit.NewCheck(t).NoError(setup.board.Remove("bucket-abc"))
	testkit.NewCheck(t).Equal("bucket-def", setup.reloaded(t).Views()[0].Id)
	testkit.NewCheck(t).Equal("10.0.0.2", hostsText(setup.reloaded(t).Hosts()))
}

func TestRemovingIsRefusedWhenItCannotBeDone(t *testing.T) {
	setup := newBoard(t, `[{"id":"abc","name":"A","endpoint":"http://10.0.0.1","region":"r","bucket":"aaa","profile":"default"}]`)
	setup.board.Refresh()
	os.MkdirAll(filepath.Join(filepath.Dir(setup.file), "server-mirrors"), 0o700)
	os.WriteFile(filepath.Join(filepath.Dir(setup.file), "server-mirrors", "pairs.json"), []byte(`{"pairs":[{"drive":"/d","endpoint":"http://10.0.0.1/","bucket":"aaa"}]}`), 0o600)
	var clash *problem.Conflict
	var missing *problem.NotFound
	var bad *problem.BadRequest
	mirrored := setup.board.Remove("bucket-abc")
	unknown := setup.board.Remove("bucket-zzz")
	automatic := setup.board.Remove("bucket-aws-6c6162-music")
	testkit.NewCheck(t).True(errors.As(mirrored, &clash))
	testkit.NewCheck(t).True(errors.As(unknown, &missing))
	testkit.NewCheck(t).True(errors.As(automatic, &bad))
	testkit.NewCheck(t).Equal(`"music" comes from the AWS profile "lab". It shows while that account has it, so it cannot be disconnected.`, bad.Message)
}

func TestOpeningTheBoardNeedsTheSettings(t *testing.T) {
	t.Setenv("WHARF_CONFIG", "")
	board, err := buckets.OpenBucketBoard()
	testkit.NewCheck(t).True(err != nil)
	testkit.NewCheck(t).True(len(board.Refresh()) == 0)
}

func TestARefreshThatCannotSaveStillAnswersTheHosts(t *testing.T) {
	setup := newBoard(t, `[]`)
	os.MkdirAll(filepath.Join(filepath.Dir(setup.file), "server-buckets", "account.json"), 0o700)
	testkit.NewCheck(t).Equal("127.0.0.1", hostsText(setup.board.Refresh()))
}

func TestTheBoardFindsABucketByPlaceOrAddress(t *testing.T) {
	setup := newBoard(t, `[{"id":"abc","name":"Photos","endpoint":"SERVER/","region":"eu-west-1","bucket":"photos","profile":"lab","path_style":true}]`)
	bucket, err := setup.board.Bucket("bucket-abc")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("photos", bucket.Bucket)
	view, found := setup.board.Matching(setup.server.URL, "photos")
	testkit.NewCheck(t).True(found && view.Id == "bucket-abc")
	_, found = setup.board.Matching(setup.server.URL, "films")
	testkit.NewCheck(t).True(!found && setup.board.HasProfile("lab") && !setup.board.HasProfile("none"))
}
