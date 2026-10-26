package task

import (
	"errors"
	"fmt"
)

// Task menyimpan data contoh.
type Task struct {
	ID   int
	Name string
}

var ErrNotFound = errors.New("task: not found")

func Find(items []Task, id int) (*Task, error) {
	for i := range items {
		if items[i].ID == id {
			return &items[i], nil
		}
	}
	return nil, fmt.Errorf("find %d: %w", id, ErrNotFound)
}
