package student

import (
	"errors"
	"fmt"
)

// Student menyimpan data contoh.
type Student struct {
	ID   int
	Name string
}

var ErrNotFound = errors.New("student: not found")

func Find(items []Student, id int) (*Student, error) {
	for i := range items {
		if items[i].ID == id {
			return &items[i], nil
		}
	}
	return nil, fmt.Errorf("find %d: %w", id, ErrNotFound)
}
