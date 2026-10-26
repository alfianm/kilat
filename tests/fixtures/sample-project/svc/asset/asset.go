package asset

import (
	"errors"
	"fmt"
)

// Asset menyimpan data contoh.
type Asset struct {
	ID   int
	Name string
}

var ErrNotFound = errors.New("asset: not found")

func Find(items []Asset, id int) (*Asset, error) {
	for i := range items {
		if items[i].ID == id {
			return &items[i], nil
		}
	}
	return nil, fmt.Errorf("find %d: %w", id, ErrNotFound)
}
