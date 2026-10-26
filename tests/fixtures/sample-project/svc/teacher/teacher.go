package teacher

import (
	"errors"
	"fmt"
)

// Teacher menyimpan data contoh.
type Teacher struct {
	ID   int
	Name string
}

var ErrNotFound = errors.New("teacher: not found")

func Find(items []Teacher, id int) (*Teacher, error) {
	for i := range items {
		if items[i].ID == id {
			return &items[i], nil
		}
	}
	return nil, fmt.Errorf("find %d: %w", id, ErrNotFound)
}
