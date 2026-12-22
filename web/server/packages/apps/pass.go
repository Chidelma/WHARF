package apps

type Pass struct {
	App       App
	AccessKey string
	SecretKey string
	Limit     KeyLimit
}
