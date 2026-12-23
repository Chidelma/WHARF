package s3_test

import (
	"crypto/sha256"
	"encoding/hex"
	"io"
	"net/http"
	"strconv"
	"strings"
	"testing"

	"wharf/s3"
	"wharf/testkit"
)

func (set rig) chunked(target string, chunks []string, spoil string) answer {
	body := strings.Join(chunks, "")
	request := set.headed(http.MethodPut, target, body,
		"X-Amz-Content-Sha256", "STREAMING-AWS4-HMAC-SHA256-PAYLOAD",
		"X-Amz-Decoded-Content-Length", strconv.Itoa(len(body)))
	request.Header.Set("Content-Encoding", "aws-chunked")
	set.signAll(request, "AK", "SK")
	stamp := set.at.Format("20060102T150405Z")
	scope := s3.Scope{AccessKey: "AK", Date: stamp[:8], Region: "us-east-1"}
	previous := request.Header.Get("Authorization")[strings.Index(request.Header.Get("Authorization"), "Signature=")+len("Signature="):]
	key := s3.NewSigningKey("SK", scope)
	empty := sha256.Sum256(nil)
	framed := ""
	for _, chunk := range append(chunks, "") {
		digest := sha256.Sum256([]byte(chunk))
		text := "AWS4-HMAC-SHA256-PAYLOAD\n" + stamp + "\n" + scope.Text() + "\n" + previous + "\n" + hex.EncodeToString(empty[:]) + "\n" + hex.EncodeToString(digest[:])
		previous = hex.EncodeToString(key.Sign(text))
		framed += strconv.FormatInt(int64(len(chunk)), 16) + ";chunk-signature=" + previous + "\r\n" + chunk + "\r\n"
	}
	framed = strings.Replace(framed, spoil, strings.Repeat("X", len(spoil)), 1)
	return set.read(set.gateway.Put(request, set.bodyFile(framed)))
}

func TestASignedStreamIsStoredAndChecked(t *testing.T) {
	set := newRig(t)
	set.expect(set.chunked("/demo/s.txt", []string{strings.Repeat("a", 70000), "tail"}, "never-there"), http.StatusOK)
	testkit.NewCheck(t).Equal(strings.Repeat("a", 70000)+"tail", set.text("s.txt"))
	set.expect(set.chunked("/demo/t.txt", []string{"hello", "world"}, "world"), http.StatusForbidden, "SignatureDoesNotMatch")
	testkit.NewCheck(t).True(!set.exists("t.txt"))
}

func (set rig) unsigned(framed string, length int) answer {
	request := set.asked(http.MethodPut, "/demo/u.txt", framed,
		"X-Amz-Content-Sha256", "STREAMING-UNSIGNED-PAYLOAD-TRAILER",
		"X-Amz-Decoded-Content-Length", strconv.Itoa(length))
	return set.read(set.gateway.Put(request, set.bodyFile(framed)))
}

func TestAnUnsignedStreamWithATrailerIsStored(t *testing.T) {
	set := newRig(t)
	set.expect(set.unsigned("5\r\nhello\r\n6;x=y\r\n world\r\n0\r\nx-amz-checksum-crc32:abc\r\n\r\n", 11), http.StatusOK)
	testkit.NewCheck(t).Equal("hello world", set.text("u.txt"))
}

func TestABrokenStreamIsRefused(t *testing.T) {
	set := newRig(t)
	broken := []string{
		"", "zz\r\nhello\r\n0\r\n\r\n", "5\r\nhel", "5\r\nhello", "5\r\nhelloXX\r\n0\r\n\r\n",
		"5\r\nhello\r\n", "5\r\nhello\r\n0\r\n", "0\r\nleft open", strings.Repeat("1", 5000) + "\r\n",
	}
	for _, framed := range broken {
		set.expect(set.unsigned(framed, 5), http.StatusBadRequest, "IncompleteBody")
	}
	testkit.NewCheck(t).True(!set.exists("u.txt") && len(set.leftovers()) == 0)
}

func TestTheChunkSignerMatchesTheAmazonExample(t *testing.T) {
	scope := s3.Scope{AccessKey: "AK", Date: "20130524", Region: "us-east-1"}
	claim := s3.Claim{Scope: scope, Time: "20130524T000000Z", Signature: "4f232c4386841ef735655705268965c44a0e4690baa4adea153f7db9fa80a0a9"}
	signer := s3.NewChunkSigner(s3.NewSigningKey("wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY", scope), claim)
	chunks := []struct {
		data      string
		signature string
	}{
		{strings.Repeat("a", 65536), "ad80c730a21e5b8d04586a2213dd63b9a0e99e0e2307b0ade35a65485a288648"},
		{strings.Repeat("a", 1024), "0055627c9e194cb4542bae2aa5492e3c1575bbb81b612b7d234b86a503ef5497"},
		{"", "b6c6ea8a5354eaf15b3cb7646744f4275b71ea724fed81ceb9323e279d449df9"},
	}
	for _, chunk := range chunks {
		digest := sha256.Sum256([]byte(chunk.data))
		testkit.NewCheck(t).NoError(signer.Check(hex.EncodeToString(digest[:]), chunk.signature))
	}
}

func TestAStreamReaderPassesDataThroughInSmallPieces(t *testing.T) {
	reader := s3.NewChunkedReader(strings.NewReader("3\r\nabc\r\n2\r\nde\r\n0\r\n\r\n"), nil)
	found := []byte{}
	piece := make([]byte, 2)
	err := error(nil)
	for err == nil {
		count := 0
		count, err = reader.Read(piece)
		found = append(found, piece[:count]...)
	}
	testkit.NewCheck(t).True(err == io.EOF)
	testkit.NewCheck(t).Equal("abcde", string(found))
}
