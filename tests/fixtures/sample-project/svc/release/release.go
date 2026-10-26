package release

import (
	"errors"
	"fmt"
)

// Release menyimpan data contoh.
type Release struct {
	ID   int
	Name string
}

var ErrNotFound = errors.New("release: not found")

func Find(items []Release, id int) (*Release, error) {
	for i := range items {
		if items[i].ID == id {
			return &items[i], nil
		}
	}
	return nil, fmt.Errorf("find %d: %w", id, ErrNotFound)
}
