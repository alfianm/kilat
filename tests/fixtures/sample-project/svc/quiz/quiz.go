package quiz

import (
	"errors"
	"fmt"
)

// Quiz menyimpan data contoh.
type Quiz struct {
	ID   int
	Name string
}

var ErrNotFound = errors.New("quiz: not found")

func Find(items []Quiz, id int) (*Quiz, error) {
	for i := range items {
		if items[i].ID == id {
			return &items[i], nil
		}
	}
	return nil, fmt.Errorf("find %d: %w", id, ErrNotFound)
}
