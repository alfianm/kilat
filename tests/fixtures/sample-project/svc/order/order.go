package order

import (
	"errors"
	"fmt"
)

// Order menyimpan data contoh.
type Order struct {
	ID   int
	Name string
}

var ErrNotFound = errors.New("order: not found")

func Find(items []Order, id int) (*Order, error) {
	for i := range items {
		if items[i].ID == id {
			return &items[i], nil
		}
	}
	return nil, fmt.Errorf("find %d: %w", id, ErrNotFound)
}
