package badge

import (
	"errors"
	"fmt"
)

// Badge menyimpan data contoh.
type Badge struct {
	ID   int
	Name string
}

var ErrNotFound = errors.New("badge: not found")

func Find(items []Badge, id int) (*Badge, error) {
	for i := range items {
		if items[i].ID == id {
			return &items[i], nil
		}
	}
	return nil, fmt.Errorf("find %d: %w", id, ErrNotFound)
}
