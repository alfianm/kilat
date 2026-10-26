package category

import (
	"errors"
	"fmt"
)

// Category menyimpan data contoh.
type Category struct {
	ID   int
	Name string
}

var ErrNotFound = errors.New("category: not found")

func Find(items []Category, id int) (*Category, error) {
	for i := range items {
		if items[i].ID == id {
			return &items[i], nil
		}
	}
	return nil, fmt.Errorf("find %d: %w", id, ErrNotFound)
}
