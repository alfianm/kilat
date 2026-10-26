package sprint

import (
	"errors"
	"fmt"
)

// Sprint menyimpan data contoh.
type Sprint struct {
	ID   int
	Name string
}

var ErrNotFound = errors.New("sprint: not found")

func Find(items []Sprint, id int) (*Sprint, error) {
	for i := range items {
		if items[i].ID == id {
			return &items[i], nil
		}
	}
	return nil, fmt.Errorf("find %d: %w", id, ErrNotFound)
}
