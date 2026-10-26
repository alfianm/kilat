package tag

import (
	"errors"
	"fmt"
)

// Tag menyimpan data contoh.
type Tag struct {
	ID   int
	Name string
}

var ErrNotFound = errors.New("tag: not found")

func Find(items []Tag, id int) (*Tag, error) {
	for i := range items {
		if items[i].ID == id {
			return &items[i], nil
		}
	}
	return nil, fmt.Errorf("find %d: %w", id, ErrNotFound)
}
