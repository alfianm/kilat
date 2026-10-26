package review

import (
	"errors"
	"fmt"
)

// Review menyimpan data contoh.
type Review struct {
	ID   int
	Name string
}

var ErrNotFound = errors.New("review: not found")

func Find(items []Review, id int) (*Review, error) {
	for i := range items {
		if items[i].ID == id {
			return &items[i], nil
		}
	}
	return nil, fmt.Errorf("find %d: %w", id, ErrNotFound)
}
