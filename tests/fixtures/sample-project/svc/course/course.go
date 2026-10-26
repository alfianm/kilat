package course

import (
	"errors"
	"fmt"
)

// Course menyimpan data contoh.
type Course struct {
	ID   int
	Name string
}

var ErrNotFound = errors.New("course: not found")

func Find(items []Course, id int) (*Course, error) {
	for i := range items {
		if items[i].ID == id {
			return &items[i], nil
		}
	}
	return nil, fmt.Errorf("find %d: %w", id, ErrNotFound)
}
