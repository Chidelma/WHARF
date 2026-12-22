package passes

type deleteGuard struct {
	allowed bool
}

func (deleteGuard) floor() int {
	return 20
}

func (deleteGuard) percent() int {
	return 50
}

func (guard deleteGuard) check(count int, total int) error {
	if !guard.allowed && count >= guard.floor() && count*100 >= total*guard.percent() {
		return &TooManyDeletes{Count: count, Total: total}
	}
	return nil
}
