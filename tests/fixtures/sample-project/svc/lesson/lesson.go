package lesson

import (
	"errors"
	"fmt"
)

// Lesson menyimpan data contoh.
type Lesson struct {
	ID   int
	Name string
}

var ErrNotFound = errors.New("lesson: not found")

func Find(items []Lesson, id int) (*Lesson, error) {
	for i := range items {
		if items[i].ID == id {
			return &items[i], nil
		}
	}
	return nil, fmt.Errorf("find %d: %w", id, ErrNotFound)
}
