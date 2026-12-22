package remote

type AccessKey struct {
	Id     string
	Secret string
	Token  string
}

func (key AccessKey) String() string {
	return "AccessKey{" + key.Id + ", <hidden>}"
}

func (key AccessKey) GoString() string {
	return key.String()
}
