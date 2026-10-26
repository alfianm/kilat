package invoice

import (
	"errors"
	"fmt"
)

// Invoice menyimpan data contoh.
type Invoice struct {
	ID   int
	Name string
}

var ErrNotFound = errors.New("invoice: not found")

func Find(items []Invoice, id int) (*Invoice, error) {
	for i := range items {
		if items[i].ID == id {
			return &items[i], nil
		}
	}
	return nil, fmt.Errorf("find %d: %w", id, ErrNotFound)
}
