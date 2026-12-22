package passes

import "fmt"

type TooManyDeletes struct {
	Count int
	Total int
}

func (failure *TooManyDeletes) Error() string {
	return fmt.Sprintf("Wharf stopped because this pass would remove %d of %d synced files from the bucket. Check that the drive and the bucket are the right ones, then allow the deletes. Removed files stay in the deleted area for 30 days.", failure.Count, failure.Total)
}
